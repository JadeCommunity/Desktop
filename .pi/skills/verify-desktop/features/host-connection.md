# Host connection

When the window opens it looks for the host of its state directory and starts `jade serve` beside its own executable if none answers. The status at the bottom of the sidebar and the main area say where that stands: connecting, connected, reconnecting after the host went away, or why the host did not start.

## Sub-features

- `connection-start`: the window starts a host and reaches `Connected`.
- `connection-lost`: the host ends and the window shows `Reconnecting`, without starting another host.
- `connection-back`: a host starts again and the window returns to `Connected` by itself.
- `connection-host-failed`: the host exits at once, and the window shows `Host did not start` with its message and log file.
- `connection-cli`: `jade status` reports the host that the window started.

## How to get to it (user POV)

- Open the application. The status line at the bottom of the sidebar shows the state.
- Quit or lose the host while the window is open (a crash, or `kill` on `jade serve`).
- Start the host again with `jade serve`.
- Run `jade status` in a terminal.

## Driving it with verify.sh

Preconditions:

- A build of this checkout, and no other run using the same run name.

- **Start.** Launch a window. Run `RUN=$($S launch)`, then `$S doctor $RUN`. `launch` returns only when the `connection` node is named `Connected`. `$S capture $RUN connected` shows `Connected` with a green mark and `No project yet` in the main area.
- **CLI.** Ask the host. Run `$S status $RUN`. Exit code 0, with `State directory: /tmp/jade-verify-<run>/state/jade` and the default plugins `claude-code` and `pi` under `Plugins loaded`.
- **Lose the host.** Run `$S stop-host $RUN`, then `$S inspect $RUN wait --key main/reconnecting --timeout 15`. The `connection` node is named `Reconnecting`, the main area reads `Reconnecting to the host`, and `$S capture $RUN reconnecting` has `exit 1` with `no host runs` in its `.status.txt`. `$S doctor $RUN` now fails on the host lines, which is expected: the window does not start a second host.
- **Host back.** Run `$S start-host $RUN`, then `$S inspect $RUN wait --key main/no-project --timeout 30`. The `connection` node is named `Connected` again. Capture it with `$S capture $RUN reconnected`.
- **Host fails to start.** Clean up the run, then `RUN=$($S launch --failing-host)`. `launch` returns when the `connection` node is named `Host did not start`. The main area reads `The host did not start` and `verification: this host refuses to start`, and the `main/log-file` node reads `Log file: /tmp/jade-verify-<run>/state/jade/logs/host.log`. Capture it with `$S capture $RUN host-did-not-start`.
- **Cleanup.** Run `$S cleanup $RUN` after each run.

## Gotchas

- `Connecting` lasts well under a second on a local build, so `launch` cannot hold the window there. Do not report it as captured unless a capture shows it.
- `Version not supported` needs a host that speaks another protocol version. No build in this checkout does, so report it unreachable.
- Once a window has been connected, it never starts a host again. `Reconnecting` stays until a host appears on the same state directory.
- The host keeps running after the window closes, because it leads its own process group. Only `$S cleanup` ends it. A run that skips cleanup leaves a `jade serve --state-directory /tmp/jade-verify-...` process.
- `--failing-host` copies the 260 MB debug binary into the run directory. Cleanup removes the copy.
- `host.log` is empty for a healthy debug host. An empty log is not a failure.
