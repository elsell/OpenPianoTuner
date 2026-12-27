#!/usr/bin/env bash
# Adds a pack of the newest screens and words to a branch, unless the one there says the same. usage: screens.sh <branch>
# Takes SCREENS_SIGNING_KEY, VERSION and OPENPIANOTUNER_NEWS from the environment, as design/src/pack.ts says.
set -euo pipefail
cd "$(dirname "$0")/../.."
branch=$1 room=$(mktemp -d)
if git fetch -q --depth 1 origin "$branch" 2> /dev/null; then git worktree add -q "$room" FETCH_HEAD; else git worktree add -q --orphan -b "new-$branch" "$room"; fi
(cd design && npm run --silent pack -- "$room") | tee -a "${GITHUB_STEP_SUMMARY:-/dev/null}"
cd "$room"
git add .
git diff --cached --quiet && exit
git -c user.name='github-actions[bot]' -c user.email='41898282+github-actions[bot]@users.noreply.github.com' commit -qm "Screens and words for ${VERSION}"
git push -q origin "HEAD:refs/heads/$branch"
