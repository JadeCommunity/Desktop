#!/usr/bin/env bash
# Moves the Rune pin to a revision of its dev branch, then builds and runs the headless checks.
# The revision comes from RUNE_REVISION. Without it, the script uses the head of dev.
set -euo pipefail

repository_url="https://github.com/anomalyco/rune"

fail() {
  echo "rune-bump: $1" >&2
  exit 1
}

revision="${RUNE_REVISION:-}"
if [ -z "$revision" ]; then
  revision="$(git ls-remote "$repository_url" refs/heads/dev | cut -f1)"
  [ -n "$revision" ] || fail "could not read the head of the dev branch"
  echo "rune-bump: RUNE_REVISION is not set, using the head of dev: $revision"
fi

# The raw file URL and the Cargo pin both need the full commit hash.
[[ "$revision" =~ ^[0-9a-f]{40}$ ]] || fail "RUNE_REVISION must be a full 40-character commit hash, got '$revision'"

toolchain_file="$(curl --fail --silent --show-error --location \
  "https://raw.githubusercontent.com/anomalyco/rune/$revision/rust-toolchain.toml")" \
  || fail "could not read rust-toolchain.toml at revision $revision"

required="$(sed -n 's/^channel *= *"\([0-9][0-9.]*\)".*/\1/p' <<<"$toolchain_file" | head -n1)"
[ -n "$required" ] || fail "revision $revision does not pin a numbered Rust version"

available="$(rustc --version | cut -d' ' -f2)"
if [ "$(printf '%s\n%s\n' "$required" "$available" | sort -V | head -n1)" != "$required" ]; then
  fail "revision $revision needs Rust $required, and the toolchain is $available. Nothing was changed."
fi

# Both dependencies carry the same revision, on their own line.
sed -i.backup -E "/^rune(-kit)? = \{ git = /s/rev = \"[0-9a-f]+\"/rev = \"$revision\"/" Cargo.toml
rm -f Cargo.toml.backup
[ "$(grep -c "rev = \"$revision\"" Cargo.toml)" = 2 ] || fail "could not set the revision in Cargo.toml"

cargo update --package rune --package rune-kit || fail "cargo update failed"

cargo gc build --workspace || fail "build failed at revision $revision"

checks=(crates/*/tests/headless.rs crates/*/tests/headless)
for check in "${checks[@]}"; do
  if [ -e "$check" ]; then
    cargo gc test --workspace --test headless || fail "headless checks failed at revision $revision"
    break
  fi
done

echo "rune-bump: Rune is pinned at $revision (Rust $required)"
