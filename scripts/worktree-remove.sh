# WorktreeRemove hook: removes a git twig worktree only when nothing would be lost.
# Refuses (exit 1, directory kept) on uncommitted, untracked or ignored files, or commits
# not pushed. Devenv caches and devenv-generated files are ignored by this check. Branches are kept.

base_branch="main"

input="$(cat)"
worktree_path="$(jq -er '.worktree_path' <<<"$input")"

if [[ ! -d "$worktree_path" ]]; then
  exit 0
fi

fail() {
  echo "worktree-remove: $1" >&2
  exit 1
}

common_directory="$(git -C "$worktree_path" rev-parse --path-format=absolute --git-common-dir)"
repository_path="$(dirname "$common_directory")"

unexpected_entries="$(git -C "$worktree_path" status --porcelain --ignored=matching \
  | grep -v -E '^!! (\.devenv/|\.devenv\.flake\.nix|\.direnv/|\.editorconfig|\.rustfmt\.toml|\.mcp\.json|\.claude/settings\.json|\.claude/skills/)$' || true)"
if [[ -n "$unexpected_entries" ]]; then
  fail "$worktree_path has uncommitted, untracked or ignored files:
$unexpected_entries"
fi

# Without an upstream, compare with the base branch: unpushed work is every commit not on it.
if upstream="$(git -C "$worktree_path" rev-parse --abbrev-ref --symbolic-full-name '@{u}' 2>/dev/null)"; then
  unpushed_count="$(git -C "$worktree_path" rev-list --count "$upstream..HEAD")"
else
  unpushed_count="$(git -C "$worktree_path" rev-list --count HEAD --not "$base_branch")"
fi
if [[ "$unpushed_count" -ne 0 ]]; then
  fail "$worktree_path has $unpushed_count commit(s) not pushed"
fi

if ! (cd "$worktree_path" && devenv revoke >&2); then
  echo "worktree-remove: devenv revoke failed for $worktree_path; continuing" >&2
fi

git -C "$repository_path" twig remove "$worktree_path" >&2
