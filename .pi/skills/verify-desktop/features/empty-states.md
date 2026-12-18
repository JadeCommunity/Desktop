# Empty states

The first open of a profile has no project and no session. The sidebar shows the profile name and `No session yet`, and once the host answers the main area shows `No project yet` with an `Add a folder` button. The `Add a folder` and `New session` buttons are drawn but do nothing yet.

## Sub-features

- `empty-sidebar`: the sidebar shows `Default`, the search field, the `New session` button and `No session yet`.
- `empty-main`: the main area shows `No project yet`, `Add a folder as a project to start a session in it.` and the `Add a folder` button.
- `empty-buttons`: clicking `Add a folder` or `New session` changes nothing and does not crash the window.

## How to get to it (user POV)

- Open the application on a state directory that has never been used.
- Click `Add a folder` in the main area, or the pencil button named `New session` beside the search.

## Driving it with verify.sh

Preconditions:

- A connected run on an empty state directory: `RUN=$($S launch)` and a clean `$S doctor $RUN`.

- **Sidebar.** Read the tree. Run `$S inspect $RUN tree --compact`. The accessibility tree has a label keyed `profile` named `Default`, a `text-input` named `Search`, a button keyed `new-session` named `New session`, and a label keyed `no-session` named `No session yet`.
- **Main area.** In the same tree, the group keyed `main/no-project` holds labels named `No project yet` and `Add a folder as a project to start a session in it.`, and a button keyed `add-folder` named `Add a folder`. Capture it with `$S capture $RUN empty`.
- **Buttons.** Click both. Run `$S inspect $RUN input '[{"type":"click","key":"add-folder"},{"type":"click","key":"new-session"}]' --compact`. The command reports the events as dispatched, `main/no-project` is still in the tree, and `$S doctor $RUN` still prints only `ok` lines. Capture it with `$S capture $RUN after-buttons`.

## Gotchas

- The buttons have no behavior yet (T-0010, T-0018). "Nothing happened" is the expected result today. Once they do something, update this file.
- `No project yet` shows only while the connection is `Connected`. Before that, the main area holds the connection message instead.
- The profile is always `Default` until profiles arrive from the host.
