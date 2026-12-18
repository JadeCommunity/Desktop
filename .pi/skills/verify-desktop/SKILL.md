---
name: verify-desktop
description: Drive the real Jade desktop window (jade-desktop and the jade host it starts) to prove a change works the way a person sees it. Launches an isolated instance with its own host and state directory, drives it through rune inspect, and saves screenshots, element trees and jade status output as evidence. Use after changing the shell, the host connection, the views or the jade command, or when asked to verify, demo or reproduce something in the Desktop application.
---

# Verify the Jade desktop application

The application is one window (`jade-desktop`) with a sidebar and a main area. When it opens it connects to a local host (`jade serve`) and starts one beside its own executable if none answers. The window listens on a rune inspect socket, which lets you read its element tree, inject input and take screenshots.

`scripts/verify.sh` wraps all of this. Every command below runs from the root of a Desktop checkout or worktree, and the paths are relative to it:

```sh
S=.pi/skills/verify-desktop/scripts/verify.sh
```

The checkout's `target/debug` build is the one that gets launched, so a worktree verifies its own code.

## Isolation

Each run gets `/tmp/jade-verify-<run>/` with its own `XDG_STATE_HOME` (the host's state directory, socket and logs), its own `XDG_CONFIG_HOME` (no `config.toml`), and its own inspect socket. Several runs can exist side by side, across worktrees too.

- Never drive the person's own instance. It uses `~/.local/state/jade` and the socket `/tmp/jade-desktop-inspect-<checkout>.sock` that `desktop:run` sets. The `rune` MCP server in `.pi/mcp.json` is bound to that socket, so do not use the MCP tools for verification runs. Use `$S inspect <run> ...`.
- `HOME` stays the real one. The host's plugins can read the person's agent installs (`~/.claude`, `~/.pi`) to tell whether an agent is ready. They only read.

## Launch

Build once per checkout, and again after changing code. It takes minutes the first time:

```sh
$S build
```

It runs `devenv tasks run desktop:rune-cli`, `devenv tasks run desktop:plugins` and `devenv shell -- cargo gc build -p jade -p jade-desktop`.

Then start a window:

```sh
RUN=$($S launch)
```

`launch` prints the run name on its last line and returns once the window is usable: the inspect socket answers and the connection status in the sidebar reads `Connected`, which means the host it started is serving. It fails with a reason after 60 seconds. A window opens on the screen. A display is required, so this cannot run in CI.

`$S launch --failing-host` launches a copy of the application next to a fake `jade` that prints `verification: this host refuses to start` and exits with code 3. It returns once the window shows `Host did not start`. Use it only for the host failure journey.

## Doctor

Run it first, and again whenever something looks wrong:

```sh
$S doctor $RUN
```

It only reads, and checks that the window process runs, the inspect socket answers, the window was built at the Rune revision that `Cargo.toml` pins, no `.rs` file under `crates/` is newer than the build, and exactly one host runs for the run's state directory and answers `jade status`. Any `FAIL` line makes it exit 1. A stale build means `$S build`, then a new run.

## Drive

`$S inspect $RUN <subcommand>` is `rune inspect --socket <the run's socket> <subcommand>`. `$S inspect $RUN --help` lists the subcommands. The ones you need:

- `tree --compact`: the element tree as JSON. `.tree.accessibility` is what a screen reader gets: each node has `key`, `role`, `name` and `actions`.
- `wait --key <key> --timeout 10` or `wait --text <words> --timeout 10`: block until an element or text shows. Prefer this to `sleep`.
- `input '<events JSON>' --compact`: inject events the way a person would.
- `snap <file.png>`: screenshot. Use `$S capture` instead for evidence.

Target elements by their `key`, not by coordinates. The stable keys of the shell:

| Key | What it is |
| --- | --- |
| `profile` | The profile name at the top of the sidebar (`Default`) |
| `input` | The text input of the sidebar search field (accessible name `Search`) |
| `new-session` | The `New session` button beside the search |
| `no-session`, `no-match` | The sidebar lines `No session yet` and `No session matches` |
| `connection` | The connection status at the bottom of the sidebar; its `name` is the state |
| `main/connecting`, `main/reconnecting`, `main/no-project`, `main/no-session-open`, `main/host-did-not-start`, `main/version-not-supported` | The message in the main area for each state |
| `add-folder` | The `Add a folder` button under `No project yet` |
| `main/log-file` | The `Log file: ...` line under `The host did not start` |

Input events that work in this application:

```sh
$S inspect $RUN input '[{"type":"click","key":"input"},{"type":"type","text":"zzz"}]' --compact  # click a field, type
$S inspect $RUN input '[{"type":"key","name":"a","cmd":true},{"type":"key","name":"Backspace"}]' --compact  # select all, delete
$S inspect $RUN input '[{"type":"key","name":"Escape"}]' --compact  # leave the field
```

A click names the element with `"key"`. A key press names the key with `"name"`, using DOM names (`Backspace`, `Escape`, `Enter`, `ArrowDown`). `"type"` sends text to whatever has focus, so click the field first. Its characters go out 35 ms apart while a `"key"` event fires at once, so send a key that must follow the text in a separate `input` command. Do not use `"focus_key"`: it moves focus without a click, which no person can do.

For the host side:

```sh
$S status $RUN       # jade status for the run's host
$S stop-host $RUN    # end the host, as a crash would
$S start-host $RUN   # start jade serve again on the run's state directory
```

The feature map in [features/README.md](features/README.md) has a recipe for each feature. Read it before you drive, and cover every entry point it lists for the feature you are proving.

## Evidence

```sh
$S capture $RUN <name>
```

This writes three files to `target/verification/<run>/`, numbered in order: `NN-<name>.png` (the window at 2x), `NN-<name>.tree.json` (the full element tree) and `NN-<name>.status.txt` (`jade status` and its exit code). `cleanup` adds `logs/` with the window's output and the host log. `target/` is ignored by git, so evidence stays local. Name the folder in your report.

What counts as proof:

- Drive the path a person takes: clicks and typing on keyed elements, a host that ends or never starts. Do not change `ShellState` from code or call internal functions.
- Capture before and after the action, not just the final screen.
- Check side effects outside the window too. `status.txt` shows whether a host serves the run's state directory, and `$S inspect $RUN tree` shows what a screen reader hears.
- The fake `jade` of `--failing-host` is the only stand-in. It sits where a broken install would, and the application runs unchanged.

## Cleanup

```sh
$S cleanup $RUN
```

It copies the logs into the evidence folder, closes the window through the inspect socket (`quit` with `confirm`), kills the window's recorded pid if it is still up, kills the host whose command line is `serve --state-directory /tmp/jade-verify-<run>/state/jade`, and removes `/tmp/jade-verify-<run>/`. It never kills by process name, and it never touches the person's host. Run it after every run, failed ones included. `target/verification/<run>/` stays.

If a run directory is gone but a window remains, find it by its environment, not its name: `ps eww -o pid=,command= -p <pid>` shows `RUNE_INSPECT_SOCKET=/tmp/jade-verify-...` for windows this skill started.

## Helpers

- `scripts/verify.sh`: the commands above. `$S` with no argument prints them.
