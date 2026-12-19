# Desktop

The Jade desktop application, written in Rust. It is one of the repositories of the Jade workspace. The workspace rules are in `../AGENTS.md`.

## Language

- Write code, identifiers, comments, commit messages, file names and documentation in English.

## Markdown

- Load the humanizer skill (`.agents/skills/humanizer`, from https://github.com/blader/humanizer) before writing or editing Markdown: documentation, decisions, pull request descriptions and comments in files.

## Naming

- Never abbreviate words in names of things the project defines: variables, functions, types, modules, files and directories.
- Use full words: `configuration` not `conf`, `application` not `app`, `response` not `res`, `request` not `req`, `error` not `err`, `context` not `ctx`, `repository` not `repo`, `database` not `db`, `identifier` not `id`, `message` not `msg`, `temporary` not `tmp`, `index` not `idx`, `count` not `cnt`, `buffer` not `buf`, `information` not `info`, `utilities` not `utils`.
- Names required by a language, tool or protocol keep their spelling, such as `impl`, `fmt`, `HTTP` and `URL`.

## Code

- Write idiomatic code for the language in use: its naming conventions, layout, error handling and standard tooling.
- Prefer composition over inheritance. Build behaviour from small units and shared interfaces.
- Borrow instead of copying. Avoid unnecessary allocations. Reserve capacity when the size is known.
- Ask before adding complex or unusual code for small performance gains.
- Do not silence warnings. Fix them. If a suppression is unavoidable, keep its scope narrow and explain it in a comment.
- Add comments only where they explain a non-obvious decision, invariant or workaround. Do not restate the code.
- Separate logical groups within a function with blank lines.

## Rust

- Run Cargo through cargo gc: `cargo gc build`, `cargo gc test`, `cargo gc clippy`, and so on. It removes the build artefacts that no recent build used, and `.cargo/config.toml` caps each profile directory at 20G. Do not run `cargo clean` to free space.
- Load the rust-best-practices skill (`.agents/skills/rust-best-practices`, from https://github.com/apollographql/skills) before writing or reviewing Rust.
- Use idiomatic Rust: `Result` and the `?` operator for errors, `thiserror` for library error types, iterators instead of index loops, and explicit lifetimes only where elision does not apply.
- The toolchain is stable, with a nightly rustfmt for the unstable options in `.rustfmt.toml`, such as `imports_granularity`. Format with `cargo fmt`; clippy runs as a git hook.
- Configure lints in the root `Cargo.toml` of every workspace, and keep them exactly like this:

  ```toml
  [workspace.lints.clippy]
  needless_return = "allow"

  nursery = { level = "warn", priority = -1 }
  pedantic = { level = "warn", priority = -1 }

  [workspace.lints.rust]
  unsafe_code = "forbid"
  ```

- Every member crate opts in with `[lints] workspace = true` in its own `Cargo.toml`. Without it the workspace lints do not apply, and Cargo warns `missing [lints] to inherit [workspace.lints]`. Check for that warning and fix it.
- Do not write `unsafe` code. `unsafe_code` is forbidden, so the build fails on any `unsafe` block. Ask before adding a dependency or a change that needs `unsafe`.
- Fix `pedantic` and `nursery` warnings instead of allowing them. The clippy git hook denies warnings, so these lints block commits. If one must be allowed, put a narrow `#[allow(clippy::...)]` on the item, with a comment that says why. Do not allow a lint for a whole crate without asking.

## Layout

- Group code into folders whose names say what they contain. Keep one concern per module.
- Example: `configuration/mod.rs` re-exports the module's public items, `configuration/error.rs` defines its errors, `configuration/database.rs` holds database configuration.

## Tooling

- Run project tools through devenv: `devenv shell -- <command>`, or `devenv tasks run <task>` for reusable commands.
- Reusable commands are devenv tasks (decision D-0008 in the Jade planning database). Do not add another task runner or package manager.
- Generated files (`.editorconfig`, `.rustfmt.toml`, `.pi/mcp.json`, `.pi/extensions/`, `.agents/skills/`) come from the profile that `devenv.yaml` imports from the Nix repository (`github:JadeCommunity/Nix`). Change the profile there, not the generated files. They are ignored by git.
- Skills are installed by devenv tasks with `bunx skills add`, outside CI only (T-0090). Their versions are pinned in `skills-lock.json`, which is committed. Besides humanizer and rust-best-practices, Desktop installs the unslop design skill (`.agents/skills/unslop`). Load it before designing or changing a view.
- The `rune` command comes from the `desktop:rune-cli` task, which builds it from the Rune revision of `Cargo.toml` into `.devenv/state/rune-cli`. A shell does not build it, because that takes about 45 seconds. Run `devenv tasks run desktop:rune-cli` once in a checkout, and again after each bump of the pin. The `rune` command and the MCP server below need it, and the MCP server fails to start until it has run. `rune --version` names that revision. `devenv.nix` adds a `rune` MCP server to `.pi/mcp.json` next to the generated ones.

## Tasks

Run these from the Desktop repository or from one of its worktrees. Each one exits with an error when its check fails.

A task script lives inside `devenv.nix`, not in a separate file. A task takes its arguments with `--input name=value`, which arrive as JSON in `$DEVENV_TASK_INPUT`.

- `devenv tasks run desktop:format`: checks formatting with `cargo fmt --check`, for the workspace and for each folder of `test-plugins`.
- `devenv tasks run desktop:lint`: runs `cargo gc clippy` with warnings denied: for the workspace without features, so that a normal build has no warning, for the workspace with all features, so that the code behind a feature is linted, and for each folder of `test-plugins`.
- `devenv tasks run desktop:test`: runs the full suite for the workspace with all features, so that the tests of the code behind a feature run. cargo-nextest runs each test in its own process and the test binaries side by side, then `cargo gc test --doc` runs the doc-tests, which nextest does not run (T-0086). The plugin host tests use `test-plugins/behavior`, `test-plugins/driver` and `test-plugins/scripted`, built for `wasm32-wasip2` into `target/test-plugins`, and the tests of the driver runtime use the scripted agent of `test-plugins/scripted-agent`, built for the host. Under nextest, a setup script in `.config/nextest.toml` builds them once before the tests start. Under `cargo test`, the first test that needs one builds it. Either way they need that target and a few minutes on the first run. `cargo gc test --package jade --test real_agent -- --ignored` sends prompts to the real Claude Code through the host, and needs it installed and signed in. Two of its tests list the models of Claude Code and Pi and start Pi on a model with no prompt, so they need Pi installed too.
- `devenv tasks run desktop:commit`: the checks to run before each commit (D-0106). It runs the checks of `desktop:format` and `desktop:lint`, then, through cargo-nextest, the tests of the crates that changed since its last passing run in this checkout and of the crates that depend on them (nextest's `rdeps()`), and the doc-tests. Every test runs when there is no record of a passing run, as in a new worktree, and when a change reaches outside `crates/`, other than Markdown files at the root and `.github`, or into a plugin crate, whose files other crates read. The record is the Git tree of the checkout, in `target/desktop-commit/passed`. Delete that folder to run every test again.
- `devenv tasks run desktop:headless`: compares the shell, the session view, a permission request, the session view with the sidebar hidden, the settings window on its Appearance page, on its list of plugins and on the page of Pi, and a new session with its list of models and with its effort at the most the model can do, with the PNG and element tree snapshots in `crates/jade-desktop/tests/snapshots`, with no display and no GPU (T-0020). Each screen renders under a dark system, in Jade Dark, and under a light one, in Jade Light (T-0093). The light PNG is `<screen>-light.png`, and both renderings share one tree, since a theme changes colours only. The test draws the shipped application from fixtures with Rune's CPU renderer, Windfoil font smoothing and only the fonts that Jade bundles, so the same snapshots fit macOS and Linux. A failure names the screen, prints the change in the element tree, and leaves the rendering and an image of the changed pixels in `target/tmp/headless`, which CI uploads. After a change made on purpose, `--input accept=true` writes the new snapshots of the screens that changed. `desktop:test` and `desktop:rune-bump` run the same checks.
- `devenv tasks run desktop:playground`: opens Rune's Playground on the stories of the theme, with the window on the inspect socket of the `rune` MCP server (see Screenshots). The stories are behind the `playground` feature of `jade-desktop`, which is off by default, and this task turns it on. `--input playground="Controls/Switch"` opens one story, and `--input snap=target/switch.png --input size=800x400` renders it to a PNG without a window. The stories draw in Jade Dark or Jade Light after the appearance of the stage, which the Playground's switch sets, and `--input theme=light` renders them in Jade Light.
- `devenv tasks run desktop:plugins`: builds, for `wasm32-wasip2`, the components of the default plugins that `crates/jade/default-plugins.toml` lists. The build of `jade` embeds them in the binary and stops with a message that names this task when one is missing. `desktop:lint`, `desktop:test`, `desktop:commit`, `desktop:run` and `desktop:rune-bump` run it first. `--input profile=release` builds them for a release build of `jade`. To add a default plugin, add an entry to that file.
- `devenv tasks run desktop:schema`: writes the JSON Schema of the host protocol, generated from the types of `jade-protocol`, to `crates/jade-protocol/schema/host-protocol.schema.json`. A test of `jade-protocol` fails while the file differs from the types, so run it after changing a type and commit the file.
- `devenv tasks run desktop:icons`: writes the icons that Jade draws (D-0090). `crates/jade-desktop/icons.toml` lists them as `set:name` and pins the version of each `@iconify-json/<set>` package. The task fetches the packages into `target/icon-sets` once, writes `crates/jade-desktop/src/icons/generated.rs`, and writes the `icon.svg` of the Claude Code and Pi plugins from their `[[agents]]` entries. No build reads the network or npm. A test of `jade-desktop` fails while the generated files differ from the list, so run the task after changing the list and commit the files. `src/icons/swap.rs` pairs each glyph of rune-kit with its Reicon icon, or keeps it with a reason.
- `devenv tasks run desktop:run`: builds `jade-desktop` and `jade` into `target/debug`, then runs `jade-desktop`. `--input inspect=true` starts it on the inspect socket of the `rune` MCP server (see Screenshots). While a debug build listens on that socket, Rune shows no file dialog: it keeps the dialog for `rune inspect` to answer with a `file-dialog` event, so "Add a folder" opens no panel (T-0073). Without the input, the window opens the panels of the system.
- `devenv tasks run desktop:rune-bump --input revision=<commit>`: moves the Rune pin in `Cargo.toml` to a commit of Rune's `dev` branch (the head of `dev` without the input), updates `Cargo.lock`, builds, and runs the headless checks, which fail on each screen that the new revision draws differently. It refuses a revision that needs a newer Rust than the toolchain.

## Screenshots

- To see a view in a given state, use the Playground. A story builds its state from fixtures and renders it, and `desktop:playground --input snap=<file.png>` does that headless, without a window, so it also runs in CI. Add a story when a view needs a state that is hard to reach in the application.
- The snapshots of `desktop:headless` cover nine screens, each in Jade Dark and in Jade Light. To guard another one, add a test to `crates/jade-desktop/tests/headless.rs` and accept its snapshots.
- To see the running application as it is, start the window with `desktop:run --input inspect=true`, or a story with `desktop:playground --input playground=<story>`. Both set `RUNE_INSPECT_SOCKET` to the socket that the `rune` MCP server uses, so once the window is up you take screenshots, read the tree and drive it with the MCP tools (`rune_snap`, `rune_tree`, `rune_wait`, `rune_input`, `rune_a11y_audit`). Run both in the background of your shell, because they do not return until the window closes, and close the window when you are done. The first start builds the application, which takes minutes. A window needs a display, so this does not run in CI.

## Worktrees

- Each task runs in its own agent session and its own worktree.
- Create worktrees with the `worktree_create` tool or `/worktree create <name>`, never with `git worktree add`. It runs `git twig new -b <name> <path> HEAD` and prepares the worktree's devenv shell.
- Remove worktrees with the `worktree_remove` tool or `/worktree remove <path>`, never by hand. It removes a worktree only when nothing would be lost.
- git twig copies only committed files. Commit `devenv.nix` and `devenv.lock` before creating worktrees that depend on them.

## Validation

- Before each commit, run `devenv tasks run desktop:commit`. Before opening or updating a pull request, run the full suite once: `desktop:format`, `desktop:lint` and `desktop:test`, which includes the headless checks (D-0106). CI runs the full suite on every pull request and on `main`. Checks must pass without warnings.
- Do not commit or push unless the person asks. A subagent that carries out a task commits in its worktree, pushes its branch and opens a pull request without asking, and never merges it (D-0072).

## Commits

- Write commit messages as Conventional Commits: `<type>(<scope>): <summary>`, with a type such as `feat`, `fix`, `docs` or `chore`. Start the summary with a capital letter.
- When a commit carries out a record of the planning database (`Database/` in the Jade workspace), put the record's identifier in the scope: `feat(T-0012): Sign in with a passkey`, `chore(D-0005): Install the humanizer skill`. Use the task when there is one, and otherwise the decision, refinement or epic that the change carries out. Leave the scope out when no record applies.
