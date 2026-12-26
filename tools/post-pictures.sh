#!/usr/bin/env bash
# Puts a run's pictures on their own branch, as a page to scroll through on GitHub. usage: post-pictures.sh <iphone|ipad|android|web> <folder>
# The branch holds one commit, replaced each time, so the repository doesn't grow.
set -euo pipefail
name=$1 from=$(cd "$2" && pwd) commit=$(git rev-parse --short HEAD) url=$(git remote get-url origin)
page=$(mktemp -d); cd "$page"
git init -q -b "pictures-$name"
{ echo "# $name, at $commit"; echo; echo "Made-up data. Taken by a build machine for looking at, not compared with anything."; } > README.md
(cd "$from" && find . -name '*.png' | sort) | while read -r picture; do
  small=${picture#./}; small=${small//\//-}; small=${small%.png}.jpg
  if command -v sips > /dev/null; then sips -Z 1600 -s format jpeg -s formatOptions 80 "$from/$picture" --out "$small" > /dev/null
  else convert "$from/$picture" -background white -flatten -resize '1600x1600>' -quality 82 "$small"; fi
  printf '\n## %s\n\n![%s](%s)\n' "${small%.jpg}" "${small%.jpg}" "$small" >> README.md
done
git add .
git -c user.name='github-actions[bot]' -c user.email='41898282+github-actions[bot]@users.noreply.github.com' commit -qm "Pictures of $commit"
git -c "http.https://github.com/.extraheader=AUTHORIZATION: basic $(printf 'x-access-token:%s' "$GH_TOKEN" | base64 | tr -d '\n')" push -qf "$url" "pictures-$name"
