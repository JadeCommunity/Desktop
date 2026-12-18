# Recordings of Claude Code

Each file is a session of Claude Code 2.1.332 in stream-json (`claude -p --output-format stream-json --input-format stream-json`), recorded on 2026-12-17 with `--model haiku`, the cheapest model that Claude Code offers, and short prompts. `cancelled-while-asking.jsonl` and `cancelled-while-running.jsonl` are sessions of Claude Code 2.1.339, recorded the same way on 2026-12-18. The tests in `src/tests/` replay them through the driver and compare the actions it returns with the `actions` member of each line. The test in `crates/jade/src/default_plugins/claude_code.rs` replays them again through the built component and the plugin host.

| File | What it holds |
|---|---|
| `reply-with-tool.jsonl` | Streamed text, a `Bash` call that needs no permission and its result, usage, and the end of the turn. |
| `permission-allowed.jsonl` | A command that needs permission, and the person allowing it. |
| `permission-refused.jsonl` | The same command, with the person refusing it. |
| `question.jsonl` | `AskUserQuestion` with two options, and the person picking one. |
| `edits-and-plan.jsonl` | `TaskCreate` and `TaskUpdate`, a `Write` and an `Edit`, which become a plan and two diffs. |
| `cancelled.jsonl` | A turn that the person cancels while the text streams. |
| `cancelled-while-asking.jsonl` | A turn that the person cancels while a command waits for permission. Claude Code withdraws the request with `control_cancel_request`, ends the turn, and answers the next prompt. |
| `cancelled-while-running.jsonl` | A turn that the person cancels while an allowed command runs. Claude Code stops the command, reports it with `task_notification`, ends the turn, and answers the next prompt. |
| `not-signed-in.jsonl` | A configuration folder that is empty. Claude Code answers every prompt with `Not logged in`. |
| `settings-and-title.jsonl` | A change of the permission mode, a change of the model, and a session renamed with `/rename`. |
| `resumed.jsonl` | A session started with `--resume`. |

## Format

One event for each line. `start` starts the session, or resumes it when it holds the identifier of Claude Code's session, and `arguments` are the ones that the driver asks the host to start `claude` with. `line` is a line that Claude Code printed. `command` is what the person asked of the session, and `sent` is the frame that a working client wrote to Claude Code for it, as the recording harness wrote it. A test checks that the driver still writes exactly that. `actions` is what the driver returns for the event.

## How they were made

A script started `claude` with the arguments that the driver returns, plus `--model haiku` and `--permission-mode default`, in an empty folder. It wrote the user messages and the control requests, answered each permission request as a person would, and logged both sides in order. `edits-and-plan.jsonl` also passes `--tools`, because this version of Claude Code has no `TodoWrite` and no `TaskCreate` in `-p` mode unless it is named. `not-signed-in.jsonl` runs with `CLAUDE_CONFIG_DIR` pointing at an empty folder.

## What was replaced

- Paths of the machine became `/work/project`, `/home/user`, `/home/user/.claude` and `/tmp/claude`.
- Identifiers of sessions, messages, tool calls, requests and events became numbered values, the same one wherever the original repeats. Timestamps became `2026-12-17T00:00:00.000Z`.
- The `signature` members, which hold encrypted reasoning, became `signature`.
- Costs above zero became `0.01`.
- The `init` frame lost the lists of plugins, skills and agents, the list of MCP servers and the path of its socket. Its lists of slash commands hold only the built-in ones.
- The answer to `initialize` lost `account`, `pid`, `agents`, the folder of output styles and the custom model of the owner's provider. It keeps three built-in commands, the models of Claude Code, and the permission mode.
- In `cancelled-while-asking.jsonl` and `cancelled-while-running.jsonl`, the `init` frames also lost `served_by_anthropic`, which says who served the session, `memory_paths` and `written_at`. Their answers to `initialize` lost four custom models of the owner's provider.
- In `cancelled-while-running.jsonl`, the `task_id` and `run_id` of the task that runs the command became `task_01` and `run_01`.

## Recording again

Run `claude` in a folder of its own, never in a repository, with the arguments that the driver returns. Write the lines of both sides, replace what the list above names, mark the commands of the person, and run the tests with `JADE_BLESS_RECORDINGS=1` to write the `actions` members. Read them before you commit, because a driver that is wrong blesses its own mistakes. When you record an older version of Claude Code, lower `OLDEST_SUPPORTED_VERSION` in `src/detection.rs`.
