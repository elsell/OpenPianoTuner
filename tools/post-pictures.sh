#!/usr/bin/env bash
# Keeps a run's pictures for a few days, as a page to scroll through. usage: post-pictures.sh <name> <folder>
# They are no branch, so that nobody's clone brings them along: tools/pictures.sh fetches them. Each branch that is looked at has one
# set for each name, which the next run replaces.
set -euo pipefail
name=$1 from=$(cd "$2" && pwd) commit=$(git rev-parse --short HEAD) url=$(git remote get-url origin) days=3
at=refs/pictures/${GITHUB_REF_NAME:-$(git branch --show-current)}/$name
page=$(mktemp -d); cd "$page"
git init -q
{ echo "# $name, at $commit"; echo; echo "Made-up data. Taken by a build machine for looking at, not compared with anything."; } > README.md
(cd "$from" && find . -name '*.png' | sort) | while read -r picture; do
  small=${picture#./}; small=${small//\//-}; small=${small%.png}.jpg
  if command -v sips > /dev/null; then sips -Z 1600 -s format jpeg -s formatOptions 80 "$from/$picture" --out "$small" > /dev/null
  else convert "$from/$picture" -background white -flatten -resize '1600x1600>' -quality 82 "$small"; fi
  printf '\n## %s\n\n![%s](%s)\n' "${small%.jpg}" "${small%.jpg}" "$small" >> README.md
done
git add .
git -c user.name='github-actions[bot]' -c user.email='41898282+github-actions[bot]@users.noreply.github.com' commit -qm "Pictures of $commit"
git config http.https://github.com/.extraheader "AUTHORIZATION: basic $(printf 'x-access-token:%s' "$GH_TOKEN" | base64 | tr -d '\n')"
git push -qf "$url" "HEAD:$at"
echo "tools/pictures.sh ${at#refs/pictures/}"
# Whatever nobody replaced for a few days goes. Another run may have been quicker, which is fine.
git ls-remote "$url" 'refs/pictures/*' | while read -r made ref; do
  git fetch -q --depth=1 --filter=tree:0 "$url" "$ref" < /dev/null || continue
  [ $(($(date +%s) - $(git log -1 --format=%ct FETCH_HEAD))) -lt $((days * 86400)) ] || git push -q "--force-with-lease=$ref:$made" "$url" ":$ref" < /dev/null || true
done
