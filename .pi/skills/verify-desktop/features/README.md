# Jade desktop verification map

The features of the Jade desktop window that a person can reach today, and how to prove each one with `scripts/verify.sh`. Read this index before driving the window, then follow the matching feature file.

## Baseline preconditions

- A build of this checkout: `$S build`, where `S=.pi/skills/verify-desktop/scripts/verify.sh`.
- A run started with `RUN=$($S launch)`, with its own state and configuration directories under `/tmp/jade-verify-$RUN/`.
- `$S doctor $RUN` prints only `ok` lines.
- Never drive a window that this run did not start.

## Driving conventions

- Start each recipe from a fresh launch unless it says otherwise. A launch is cheap once the build exists.
- Target elements by `key` (`"key":"input"`) and assert on accessible `name` and `role` from `$S inspect $RUN tree --compact`.
- Wait with `$S inspect $RUN wait --key <key>`, not `sleep`.
- Capture with `$S capture $RUN <name>` before and after each action you prove.
- Run `$S cleanup $RUN` at the end, even after a failure.

## Proof and skip reporting

- Give the feature file, the sub-feature identifiers covered and the evidence folder `target/verification/<run>/`.
- A feature that the window cannot reach yet is reported as unreachable, with the reason from its Gotchas. Do not prove it through a Playground story and call it verified in the application.

## What the window cannot show yet

The host does not send projects or sessions to the window yet (T-0018). Session rows, the groups of the sidebar (folding, counts) and the `No session open` message only appear with fixtures, in the Playground (`devenv tasks run desktop:playground`). This map covers the application only.

## Features

- [Host connection](./host-connection.md): the window starts a host, shows its state, survives losing it, and explains a host that does not start.
- [Session search](./session-search.md): the search field of the sidebar and its empty result.
- [Empty states](./empty-states.md): what the first open of a profile shows, and the buttons that do nothing yet.
