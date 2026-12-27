#!/usr/bin/env bash
# publish.sh good|torn|undrawable <branch>
set -euo pipefail
if [ "$1" = good ]; then
  git push -q origin --delete "$2" 2> /dev/null || true
  tools/change-screens.sh .
  OPENTUNER_NEWS=$'0.1.0\tDec 27\tA trial of newer screens' tools/release/screens.sh "$2"
else
  room=$(mktemp -d); git fetch -q --depth 1 origin "$2"; git worktree add -q --detach "$room" FETCH_HEAD
  node tools/trial/pack.mjs "$1" "$room"
  cd "$room"; git add .; git -c user.name=bot -c user.email=bot@users.noreply.github.com commit -qm "$1"; git push -q origin "HEAD:refs/heads/$2"
fi
