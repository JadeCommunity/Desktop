# Session search

The search field at the top of the sidebar filters the session rows by title or project. Until the host sends sessions (T-0018) the list is empty, so in the application the visible result of a search is the `No session matches` line.

## Sub-features

- `search-type`: clicking the field focuses it, and typing shows the text in it.
- `search-no-match`: a query that matches no session adds `No session matches` to the list.
- `search-clear`: deleting the query removes `No session matches`.
- `search-leave`: `Escape` takes focus out of the field and keeps the query.

## How to get to it (user POV)

- Click the `Search` field at the top of the sidebar and type.
- The `⌘K` keycap in the field names the shortcut that will focus it.

## Driving it with verify.sh

Preconditions:

- A connected run: `RUN=$($S launch)` and a clean `$S doctor $RUN`.

- **Type.** Click the field and type a query. Run `$S inspect $RUN input '[{"type":"click","key":"input"},{"type":"type","text":"zzz"}]' --compact`. In `$S inspect $RUN tree --compact`, the `text-input` named `Search` has `"value":"zzz"` and `"states":["focused"]`.
- **No match.** Run `$S inspect $RUN wait --key no-match --timeout 5`. A label named `No session matches` sits under `No session yet`. Capture it with `$S capture $RUN search-no-match`.
- **Clear.** Select all and delete. Run `$S inspect $RUN input '[{"type":"key","name":"a","cmd":true},{"type":"key","name":"Backspace"}]' --compact`. The field's `value` is empty and no node has the key `no-match`. Capture it with `$S capture $RUN search-cleared`.
- **Leave.** Type again, then press Escape in a second command. Run `$S inspect $RUN input '[{"type":"click","key":"input"},{"type":"type","text":"abc"}]' --compact`, then `$S inspect $RUN input '[{"type":"key","name":"Escape"}]' --compact`. The field keeps `"value":"abc"` and loses the `focused` state.

## Gotchas

- `⌘K` does not focus the field yet. The keycap is drawn, but `{"type":"key","name":"k","cmd":true}` leaves focus where it was. Report the shortcut as unreachable, not as broken by your change.
- With no sessions, the list shows `No session yet` and `No session matches` together during a search. That is how the shell behaves today, not a driving error.
- Matching on titles and projects cannot be proven in the application while it has no sessions. The unit tests in `crates/jade-desktop/src/shell/tests.rs` and the Playground stories cover it.
- `"type"` spreads its characters over time (35 ms apart), while a `"key"` event in the same array fires at once. `[{"type":"type","text":"abc"},{"type":"key","name":"Escape"}]` types only `a` before Escape. Send a key that must come after the text in its own `input` command.
- `"type"` goes to the focused element. Without the click first, the text goes nowhere and the command still reports success.
