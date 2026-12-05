#!/usr/bin/env bash
# Pushes the committed game to the Ryzome Arcade, which builds it and serves it at
# https://arcade.ryzome.ai/@<your-username>/coral_clash (unlisted: playable by link only).
#
#   scripts/arcade-push.sh <ryzome-user-id> [repository-name]
#
# The Arcade receives the whole history on every push and refuses packs over 4 MiB, so this
# pushes one commit holding the current files, with no parents, over the Arcade's main branch.
#
# Sign in first with `ARCADE_API_URL=https://arcade-api.ryzome.ai arcade auth login`;
# `ARCADE_API_URL=https://arcade-api.ryzome.ai arcade auth status` shows your user ID.
# Set ARCADE_API_URL to push to another Arcade (for example a local one).
set -euo pipefail
cd "$(dirname "$0")/.."

user=${1:?usage: scripts/arcade-push.sh <ryzome-user-id> [repository-name]}
repo=${2:-coral_clash}
api=${ARCADE_API_URL:-https://arcade-api.ryzome.ai}
api=${api%/}
remote_url="$api/v1/git/$user/$repo"

if ! command -v git-credential-ryzome >/dev/null; then
    echo "git-credential-ryzome is not on PATH: install the Arcade CLI from the Ryzome repo" >&2
    echo "  cargo install --path packages/arcade/arcade-cli" >&2
    exit 1
fi
if [[ -n "$(git status --porcelain)" ]]; then
    echo "Commit or stash your changes first: only committed code is pushed." >&2
    git status --short >&2
    exit 1
fi
# The Arcade builds with `cargo build --locked`, so Cargo.lock must match Cargo.toml.
cargo metadata --locked --format-version 1 >/dev/null

# Only this repository uses the Ryzome helper, and only for the Arcade's address.
git config "credential.$api.helper" ryzome
if git remote get-url arcade >/dev/null 2>&1; then
    git remote set-url arcade "$remote_url"
else
    git remote add arcade "$remote_url"
fi

snapshot=$(git commit-tree "HEAD^{tree}" -m "Coral Clash $(git rev-parse --short HEAD)")
echo "Pushing the files of $(git rev-parse --short HEAD) to $remote_url"
git push --force arcade "$snapshot:refs/heads/main"

echo
echo "Pushed. The Arcade is building it now (the first build can take over 10 minutes)."
echo "Follow it with: ARCADE_API_URL=$api arcade list"
echo "Then play: ${api/arcade-api/arcade}/@<your-username>/$repo"
