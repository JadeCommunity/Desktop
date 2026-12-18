{ config, pkgs, ... }:
let
  # The rune command lives in the state directory of each checkout, built from the revision of Cargo.toml.
  runeRoot = "${config.devenv.state}/rune-cli";
  # A Unix socket path holds at most 103 bytes on macOS, which a worktree path exceeds, so the socket of a live
  # window lives in /tmp under the name of the checkout.
  inspectSocket = "/tmp/jade-desktop-inspect-${baseNameOf (toString ./.)}.sock";
in
{
  # The default plugins are WebAssembly components, and they build for this target (D-0032).
  languages.rust.targets = [ "wasm32-wasip2" ];

  # toString keeps the path of this checkout, so the tasks also run when the Jade workspace imports this file.
  tasks."desktop:format".exec = ''
    cargo fmt --check \
      && cargo fmt --check --manifest-path test-plugins/behavior/Cargo.toml \
      && cargo fmt --check --manifest-path test-plugins/driver/Cargo.toml \
      && cargo fmt --check --manifest-path test-plugins/scripted/Cargo.toml \
      && cargo fmt --check --manifest-path test-plugins/scripted-agent/Cargo.toml
  '';
  tasks."desktop:format".cwd = toString ./.;

  # Without features, so that a normal build has no warning. With all of them, so that the code behind a feature is linted.
  # Each folder of test-plugins is its own workspace, so the first two commands skip them.
  tasks."desktop:lint".exec = ''
    cargo gc clippy --workspace --all-targets -- -D warnings
    cargo gc clippy --workspace --all-targets --all-features -- -D warnings
    cargo gc clippy --manifest-path test-plugins/behavior/Cargo.toml --target wasm32-wasip2 -- -D warnings
    cargo gc clippy --manifest-path test-plugins/driver/Cargo.toml --target wasm32-wasip2 -- -D warnings
    cargo gc clippy --manifest-path test-plugins/scripted/Cargo.toml --target wasm32-wasip2 -- -D warnings
    cargo gc clippy --manifest-path test-plugins/scripted-agent/Cargo.toml -- -D warnings
  '';
  tasks."desktop:lint".cwd = toString ./.;
  # Clippy runs the build script of jade, which embeds the components (D-0084).
  tasks."desktop:lint".after = [ "desktop:plugins" ];

  # All features, so that the tests of the code behind a feature run. They include the tests that run without it.
  tasks."desktop:test".exec = "cargo gc test --workspace --all-features";
  tasks."desktop:test".cwd = toString ./.;
  tasks."desktop:test".after = [ "desktop:plugins" ];

  # Writes the JSON Schema of the host protocol, generated from the types of jade-protocol (D-0071).
  # A test of jade-protocol fails while the file in the repository differs from the types.
  tasks."desktop:schema".exec = "cargo gc run --quiet --package jade-protocol --example schema";
  tasks."desktop:schema".cwd = toString ./.;

  # Builds the components of the default plugins, which crates/jade/default-plugins.toml lists. The build of jade
  # embeds them (D-0084), and stops with a message that names this task when one is missing.
  # --input profile=release builds them for a release build of jade.
  # The build strips the debug information and remaps the paths of this machine, because the components end up in the binary.
  tasks."desktop:plugins".package = pkgs.bun;
  tasks."desktop:plugins".cwd = toString ./.;
  tasks."desktop:plugins".exec = ''
    const defaults = Bun.TOML.parse(await Bun.file("crates/jade/default-plugins.toml").text()) as { plugin: { package: string }[] };

    const { profile } = JSON.parse(process.env.DEVENV_TASK_INPUT ?? "{}");
    const packages = defaults.plugin.flatMap((entry) => ["--package", entry.package]);
    const options = profile === "release" ? ["--release"] : [];

    const sysroot = Bun.spawnSync(["rustc", "--print", "sysroot"]).stdout.toString().trim();
    const cargoHome = process.env.CARGO_HOME ?? process.env.HOME + "/.cargo";
    const flags = [
      process.env.RUSTFLAGS ?? "",
      "-C strip=debuginfo",
      "--remap-path-prefix=" + process.cwd() + "=/desktop",
      "--remap-path-prefix=" + cargoHome + "=/cargo",
      "--remap-path-prefix=" + sysroot + "=/sysroot",
    ].join(" ");

    const command = ["cargo", "gc", "build", "--target", "wasm32-wasip2", ...options, ...packages];
    const result = Bun.spawnSync(command, { env: { ...process.env, RUSTFLAGS: flags }, stdin: "inherit", stdout: "inherit", stderr: "inherit" });
    process.exit(result.exitCode ?? 1);
  '';

  # Both binaries land in target/debug, the directory where jade-desktop looks for jade (T-0017).
  tasks."desktop:run".exec = "cargo gc build -p jade -p jade-desktop && target/debug/jade-desktop";
  tasks."desktop:run".cwd = toString ./.;
  tasks."desktop:run".after = [ "desktop:plugins" ];

  # Moves the Rune pin to a revision of its dev branch, then builds and runs the headless checks.
  # The revision is a task input: devenv tasks run desktop:rune-bump --input revision=<commit>.
  # Without it, the task uses the head of dev.
  tasks."desktop:rune-bump".package = pkgs.bun;
  tasks."desktop:rune-bump".cwd = toString ./.;
  tasks."desktop:rune-bump".after = [ "desktop:plugins" ];
  tasks."desktop:rune-bump".exec = ''
    import { Glob } from "bun";

    const repositoryUrl = "https://github.com/anomalyco/rune";

    function fail(message: string): never {
      console.error("rune-bump: " + message);
      process.exit(1);
    }

    function run(command: string[], failure: string): void {
      const result = Bun.spawnSync(command, { stdin: "inherit", stdout: "inherit", stderr: "inherit" });
      if (result.exitCode !== 0) fail(failure);
    }

    // Compares dotted version numbers, so that 1.9 is older than 1.10.
    function isOlder(left: string, right: string): boolean {
      const leftParts = left.split(".").map(Number);
      const rightParts = right.split(".").map(Number);
      for (let index = 0; index < Math.max(leftParts.length, rightParts.length); index++) {
        const difference = (leftParts[index] ?? 0) - (rightParts[index] ?? 0);
        if (difference !== 0) return difference < 0;
      }
      return false;
    }

    const input = JSON.parse(process.env.DEVENV_TASK_INPUT ?? "{}");
    let revision: string = input.revision === undefined ? "" : String(input.revision);

    if (revision === "") {
      const result = Bun.spawnSync(["git", "ls-remote", repositoryUrl, "refs/heads/dev"]);
      revision = result.stdout.toString().split("\t")[0].trim();
      if (result.exitCode !== 0 || revision === "") fail("could not read the head of the dev branch");
      console.log("rune-bump: no revision input, using the head of dev: " + revision);
    }

    // The raw file URL and the Cargo pin both need the full commit hash.
    if (!/^[0-9a-f]{40}$/.test(revision)) {
      fail("the revision input must be a full 40-character commit hash, got '" + revision + "'");
    }

    const toolchainResponse = await fetch(repositoryUrl.replace("github.com", "raw.githubusercontent.com") + "/" + revision + "/rust-toolchain.toml");
    if (!toolchainResponse.ok) fail("could not read rust-toolchain.toml at revision " + revision);

    const required = (await toolchainResponse.text()).match(/^channel\s*=\s*"([0-9][0-9.]*)"/m)?.[1];
    if (required === undefined) fail("revision " + revision + " does not pin a numbered Rust version");

    const available = Bun.spawnSync(["rustc", "--version"]).stdout.toString().split(" ")[1];
    if (isOlder(available, required)) {
      fail("revision " + revision + " needs Rust " + required + ", and the toolchain is " + available + ". Nothing was changed.");
    }

    // Both dependencies carry the same revision, on their own line.
    const manifest = Bun.file("Cargo.toml");
    let replacements = 0;
    const updated = (await manifest.text()).replace(/^(rune(?:-kit)? = \{ git = .*?rev = ")[0-9a-f]+(")/gm, (_match, before, after) => {
      replacements++;
      return before + revision + after;
    });
    if (replacements !== 2) fail("could not set the revision in Cargo.toml");
    await Bun.write(manifest, updated);

    run(["cargo", "update", "--package", "rune", "--package", "rune-kit"], "cargo update failed");
    run(["cargo", "gc", "build", "--workspace"], "build failed at revision " + revision);

    if (new Glob("crates/*/tests/headless{.rs,}").scanSync(".").next().done === false) {
      run(["cargo", "gc", "test", "--workspace", "--test", "headless"], "headless checks failed at revision " + revision);
    }

    console.log("rune-bump: Rune is pinned at " + revision + " (Rust " + required + ")");
  '';

  # Opens Rune's Playground on the stories of the theme: the tokens and the main rune-kit components (T-0031).
  # The stories are behind the playground feature of jade-desktop, which this task turns on.
  # Each task input becomes an option of the program. --input playground="Controls/Switch" opens that story,
  # and --input snap=target/switch.png --input size=800x400 renders it to a PNG without a window.
  # Without the playground input, the Playground opens on its list of stories.
  tasks."desktop:playground".package = pkgs.bun;
  tasks."desktop:playground".cwd = toString ./.;
  tasks."desktop:playground".exec = ''
    const { playground, ...rest } = JSON.parse(process.env.DEVENV_TASK_INPUT ?? "{}");
    const options = Object.entries(rest).flatMap(([name, value]) => ["--" + name, String(value)]);
    const story = playground === undefined ? [] : [String(playground)];

    const command = ["cargo", "gc", "run", "-p", "jade-desktop", "--features", "playground", "--bin", "jade-playground", "--", ...options, "--playground", ...story];
    const result = Bun.spawnSync(command, { stdin: "inherit", stdout: "inherit", stderr: "inherit" });
    process.exit(result.exitCode ?? 1);
  '';

  # Builds rune, Rune's command line, from the revision that Cargo.toml pins, so that it and the application speak the
  # same inspect protocol (T-0054). The task is done when rune --version names that revision, so a bump of the pin
  # builds it again. It is not part of the shell start, because the build takes about 45 seconds. Run it once in a
  # checkout with devenv tasks run desktop:rune-cli, and desktop:snap runs it first.
  # It needs the pin on one line, as desktop:rune-bump keeps it.
  tasks."desktop:rune-cli".cwd = toString ./.;
  tasks."desktop:rune-cli".status = ''
    revision=$(sed -n 's/^rune = .*rev = "\([0-9a-f]*\)".*/\1/p' Cargo.toml)
    test -x "${runeRoot}/bin/rune" && "${runeRoot}/bin/rune" --version | grep -q "($(printf %.12s "$revision"))"
  '';
  tasks."desktop:rune-cli".exec = ''
    revision=$(sed -n 's/^rune = .*rev = "\([0-9a-f]*\)".*/\1/p' Cargo.toml)
    cargo install --git https://github.com/anomalyco/rune --rev "$revision" rune-cli --locked --force --root "${runeRoot}"
  '';

  # The unslop design skill (CC-BY-4.0). Like the skills of the Nix profile, it is fetched when a shell starts and only
  # when it is missing, and skills-lock.json pins it.
  tasks."skills:unslop".exec = "bunx skills add https://github.com/heydamir/unslop --skill unslop -a pi";
  tasks."skills:unslop".status = "test -d .agents/skills/unslop";
  tasks."skills:unslop".before = [ "devenv:enterShell" ];

  enterShell = ''
    export PATH="${runeRoot}/bin:$PATH"
  '';

  # The Pi MCP server of rune inspect. Its tools read and drive a window that runs with RUNE_INSPECT_SOCKET set to
  # the socket above: RUNE_INSPECT_SOCKET=/tmp/jade-desktop-inspect-<checkout>.sock target/debug/jade-desktop.
  pi.mcpServers.rune.command = "${runeRoot}/bin/rune";
  pi.mcpServers.rune.args = [ "inspect" "--socket" inspectSocket "mcp" ];

  # Starts jade-desktop, or a story of the Playground, with the inspect socket, waits until the window is idle, saves
  # a PNG, and ends the window. --input path=<file.png> is required. --input playground=<story> opens that story of
  # the Playground (Controls/Switch, for example) instead of the application.
  tasks."desktop:snap".package = pkgs.bun;
  tasks."desktop:snap".cwd = toString ./.;
  tasks."desktop:snap".after = [ "desktop:plugins" "desktop:rune-cli" ];
  tasks."desktop:snap".exec = ''
    import { existsSync, rmSync } from "node:fs";
    import { resolve } from "node:path";

    function fail(message: string): never {
      console.error("snap: " + message);
      process.exit(1);
    }

    function run(command: string[], quiet = false): { exitCode: number } {
      const output = quiet ? "ignore" : "inherit";
      const result = Bun.spawnSync(command, { stdin: "ignore", stdout: output, stderr: output });
      return { exitCode: result.exitCode ?? 1 };
    }

    const { path, playground } = JSON.parse(process.env.DEVENV_TASK_INPUT ?? "{}");
    if (path === undefined) fail("the path input is required: --input path=/tmp/jade-snap.png");

    const output = resolve(String(path));
    const rune = "${runeRoot}/bin/rune";
    const socket = "/tmp/jade-desktop-snap-" + process.pid + ".sock";
    const inspect = (...parts: string[]) => run([rune, "inspect", "--socket", socket, ...parts]);
    const listening = () => run([rune, "inspect", "--socket", socket, "hello"], true).exitCode === 0;

    const [build, binary, options] = playground === undefined
      ? [["cargo", "gc", "build", "-p", "jade", "-p", "jade-desktop"], "target/debug/jade-desktop", []]
      : [["cargo", "gc", "build", "-p", "jade-desktop", "--features", "playground", "--bin", "jade-playground"], "target/debug/jade-playground", ["--playground", String(playground)]];

    if (run(build).exitCode !== 0) fail("the build failed");

    rmSync(socket, { force: true });
    const window = Bun.spawn([binary, ...options], {
      env: { ...process.env, RUNE_INSPECT_SOCKET: socket },
      stdin: "ignore",
      stdout: "inherit",
      stderr: "inherit",
    });

    try {
      const deadline = Date.now() + 60_000;
      while (!listening()) {
        if (window.exitCode !== null) fail("the window ended before it listened on the socket");
        if (Date.now() > deadline) fail("the window did not listen on the socket within 60 seconds");
        await Bun.sleep(250);
      }

      if (inspect("wait", "--idle", "--timeout", "30").exitCode !== 0) fail("the window did not become idle within 30 seconds");
      if (inspect("snap", output).exitCode !== 0 || !existsSync(output)) fail("the screenshot was not saved");

      console.log("snap: saved " + output);
    } finally {
      window.kill();
      await window.exited;
      rmSync(socket, { force: true });
    }
  '';
}
