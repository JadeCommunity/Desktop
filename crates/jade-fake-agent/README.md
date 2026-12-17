# jade-fake-agent

An ACP v1 agent for tests, and the tool that checks the real agents against the same scripts (D-0047).

- `jade-fake-agent --script <file>` speaks ACP over standard input and output and does what the script says. It needs no network, no account and no model.
- `jade-real-agents check` sends the prompts of the recorded scripts to the real agents installed on this machine.
- `jade-real-agents record <agent>` runs prompts on one real agent and writes what happened as a script.

The crate is also a library. `jade_fake_agent::client` is a small ACP client that records what an agent sends. The tests of the host and the client library can use it with any transport.

## Script format

A script is a JSON file. Its keys are camelCase, like ACP. The ACP parts are the ACP v1 messages, and the file is rejected when one of them is not valid.

| Key | Meaning |
| --- | --- |
| `agent` | The real agent the script was recorded from: `claude-code`, `codex`, `opencode` or `pi`. Leave it out in a script written by hand. |
| `initialize` | What the agent answers to `initialize`: `agentCapabilities`, `authenticationMethods`, `agentInformation`. |
| `newSession` | What the agent answers to `session/new`: `modes`, `configurationOptions`, and `updates` it sends right after the response, such as the available commands. |
| `mode` | The mode a client selects after `session/new`. `jade-real-agents` selects it too. |
| `storedSessions` | Sessions that exist before the first prompt. `session/list` returns them and `session/load` replays their `history`. |
| `turns` | One entry for each prompt. The n-th prompt of a session plays the n-th turn. |

A turn has the `prompt` that was recorded and the `steps` the agent runs in order. The last step of a turn ends it.

| Step | What the agent does |
| --- | --- |
| `{"type": "update", "update": {...}}` | Sends a `session/update` notification. |
| `{"type": "permission", "toolCall": {...}, "options": [...], "allowed": [...], "rejected": [...]}` | Asks for permission and waits. It runs `allowed` when the client selects an option of kind `allow_once` or `allow_always`, and `rejected` otherwise. The steps after it run next, unless the branch ended the turn. |
| `{"type": "endTurn", "stopReason": "end_turn"}` | Answers the prompt. Later steps do not run. |
| `{"type": "exit", "code": 3}` | Ends the process without answering the prompt. |

The fake agent also answers `authenticate` for the announced methods, `session/set_mode` for the announced modes, `session/list` and `session/load`. It ignores `session/cancel`, because a script has no step that waits.

`jade-fake-agent` waits 200 ms before it exits on an `exit` step, so the connection can write the updates that come before it.

## Tests

```
cargo gc test --package jade-fake-agent
```

Every test that starts a process has a time limit and kills the process when it ends. Run the command itself under a limit too, for example `timeout 300 cargo gc test --package jade-fake-agent`.

## Real agents

```
devenv tasks run desktop:real-agents --show-output
```

Without `--show-output`, devenv prints nothing when the task passes. To check some agents only, pass them as task inputs, for example `--input agent=pi`. Each input becomes the option of the same name.

For each agent of D-0047 the check does one of these:

- The agent is not on the `PATH`: it reports "not installed".
- The agent is installed and the folder `scripts` has no script for it: it says so.
- Otherwise it sends the prompts of the script in a new folder, then starts the agent again and asks for the session with `session/list` and `session/load`. It reports the stop reason and the kinds of updates of each prompt, whether the session is listed, and which updates the replay returns. An agent that does not behave as D-0041 expects gets a `D-0041 DEVIATION` line.

The check exits with an error when an agent fails to start or to answer. A deviation from D-0041 is reported and does not fail the check.

The adapters run through `bunx` with the versions of the ACP Registry, set in `src/real_agents/catalog.rs`. Nothing is installed.

The check uses the owner's accounts, and each run leaves a session in the agent's own history. It deletes its folder.

## Recording a script

```
cargo gc run --package jade-fake-agent --bin jade-real-agents -- record claude-code \
  --output crates/jade-fake-agent/scripts/claude-code.json \
  --mode default \
  --prompt "Reply with the single word: ready." \
  --prompt "Create a file named hello.txt that contains the word hello."
```

The recorder replaces the run folder with `/work/fixture` and the home directory with `/home/user`, and takes out the Claude Code commands that come from the person's own skills and plugins. Read the script before you commit it. It can still hold names of models and extensions from the machine it was recorded on.

The permission step of a recording has no `allowed` steps, because the steps after it are the allowed path. Its `rejected` branch ends the turn. The recorder only saw the allowed path, so the recorder generates that branch.

`scripts/pi.json` was edited by hand after the recording. The banner Pi prints on the first prompt listed the person's skills and extensions, so its text is now empty lists. The commands `background`, `llama` and `mcp` come from the person's extensions, and they are removed.
