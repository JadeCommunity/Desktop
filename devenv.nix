{ config, lib, pkgs, ... }:
let
  isRepositoryRoot = config.devenv.root == toString ./.;

  worktreeCreate = pkgs.writeShellApplication {
    name = "worktree-create";
    runtimeInputs = [ pkgs.jq pkgs.git ];
    text = builtins.readFile ./scripts/worktree-create.sh;
  };

  worktreeRemove = pkgs.writeShellApplication {
    name = "worktree-remove";
    runtimeInputs = [ pkgs.jq pkgs.git ];
    text = builtins.readFile ./scripts/worktree-remove.sh;
  };
in
{
  # Files, hooks and Claude Code configuration belong to the repository whose devenv.nix is the
  # root, so an importing parent does not generate them into its own directory.
  packages = lib.mkIf isRepositoryRoot [ pkgs.bun ];

  claude.code.enable = lib.mkIf isRepositoryRoot true;
  claude.code.mcpServers = lib.mkIf isRepositoryRoot {
    devenv = {
      type = "stdio";
      command = "devenv";
      args = [ "mcp" ];
    };
  };
  claude.code.hooks = lib.mkIf isRepositoryRoot {
    worktree-create = {
      enable = true;
      name = "worktree-create";
      hookType = "WorktreeCreate";
      command = "${worktreeCreate}/bin/worktree-create";
    };
    worktree-remove = {
      enable = true;
      name = "worktree-remove";
      hookType = "WorktreeRemove";
      command = "${worktreeRemove}/bin/worktree-remove";
    };
  };

  # Skills are fetched from their source when a shell starts, and only when they are missing.
  tasks."skills:humanizer" = lib.mkIf isRepositoryRoot {
    exec = "bunx skills add https://github.com/blader/humanizer -a claude-code";
    status = "test -d .claude/skills/humanizer";
    before = [ "devenv:enterShell" ];
  };
  tasks."skills:rust-best-practices" = lib.mkIf isRepositoryRoot {
    exec = "bunx skills add https://github.com/apollographql/rust-best-practices -a claude-code";
    status = "test -d .claude/skills/rust-code-review";
    before = [ "devenv:enterShell" ];
  };
  files = lib.mkIf isRepositoryRoot {
    ".editorconfig".text = ''
      [*]
      indent_size = unset
      indent_style = tab
      tab_width = 2
      insert_final_newline = true

      [*.{yml,yaml}]
      indent_size = 2
      indent_style = space
    '';
    ".rustfmt.toml".text = ''
      chain_width = 80
      hard_tabs = true
      imports_granularity = "Item"
      max_width = 120
      unstable_features = true
      use_small_heuristics = "Max"
    '';
  };
}
