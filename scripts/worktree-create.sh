# WorktreeCreate hook: creates a git twig worktree at <Jade>/Worktrees/<repository>/<name>.
# Claude Code reads the last stdout line as the worktree path, so every other output goes to stderr.

input="$(cat)"
name="$(jq -er '.name' <<<"$input")"
session_directory="$(jq -er '.cwd' <<<"$input")"

common_directory="$(git -C "$session_directory" rev-parse --path-format=absolute --git-common-dir)"
repository_path="$(dirname "$common_directory")"
jade_root="$(dirname "$repository_path")"
repository_name="$(basename "$repository_path")"

if [[ ! -f "$jade_root/devenv.nix" ]]; then
  echo "worktree-create: $repository_path is not inside the Jade workspace" >&2
  exit 1
fi

worktree_path="$jade_root/Worktrees/$repository_name/$name"
mkdir -p "$(dirname "$worktree_path")"

git -C "$repository_path" twig new -b "$name" "$worktree_path" HEAD >&2

if ! (cd "$worktree_path" && devenv allow >&2); then
  echo "worktree-create: created $worktree_path, but devenv allow failed" >&2
  exit 1
fi

# git twig copies only tracked files, so entering the shell once generates the worktree's
# devenv files (.claude/settings.json, .mcp.json, skills) and runs its setup tasks.
if ! (cd "$worktree_path" && devenv shell -- true >&2); then
  echo "worktree-create: created $worktree_path, but devenv shell failed" >&2
  exit 1
fi

printf '%s\n' "$worktree_path"
