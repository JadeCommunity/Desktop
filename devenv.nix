{ pkgs, ... }: {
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
}
