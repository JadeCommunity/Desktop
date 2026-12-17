{ ... }: {
  # The first crate with a WebAssembly component, jade-plugin-acp, builds for this target (D-0032).
  languages.rust.targets = [ "wasm32-wasip2" ];

  # toString keeps the path of this checkout, so the tasks also run when the Jade workspace imports this file.
  tasks."desktop:format".exec = "cargo fmt --check";
  tasks."desktop:format".cwd = toString ./.;

  tasks."desktop:lint".exec = "cargo gc clippy --workspace --all-targets -- -D warnings";
  tasks."desktop:lint".cwd = toString ./.;

  tasks."desktop:test".exec = "cargo gc test --workspace";
  tasks."desktop:test".cwd = toString ./.;

  tasks."desktop:plugins".exec = "cargo gc build --target wasm32-wasip2 -p jade-plugin-acp";
  tasks."desktop:plugins".cwd = toString ./.;

  # Both binaries land in target/debug, the directory where jade-desktop looks for jade (T-0017).
  tasks."desktop:run".exec = "cargo gc build -p jade -p jade-desktop && target/debug/jade-desktop";
  tasks."desktop:run".cwd = toString ./.;

  # A devenv task takes no arguments, so the revision comes from the RUNE_REVISION environment variable (D-0008).
  tasks."desktop:rune-bump".exec = "bash scripts/rune-bump.sh";
  tasks."desktop:rune-bump".cwd = toString ./.;

  # Runs the prompts of the recorded scripts on the agents installed on this machine, and checks session/list and session/load.
  # It uses the owner's accounts. Pass options with the environment variable, for example: JADE_REAL_AGENTS_ARGUMENTS="--agent pi".
  tasks."desktop:real-agents".exec = "cargo gc run -p jade-fake-agent --bin jade-real-agents -- check $JADE_REAL_AGENTS_ARGUMENTS";
  tasks."desktop:real-agents".cwd = toString ./.;
}
