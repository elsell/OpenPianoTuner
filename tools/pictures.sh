#!/usr/bin/env bash
# The pictures that the Review workflows took: tools/pictures.sh lists them, tools/pictures.sh <branch>/<name> <folder> fetches a set.
# They are kept for three days (tools/post-pictures.sh).
set -euo pipefail
if [ $# = 0 ]; then git ls-remote origin 'refs/pictures/*' | sed 's|.*refs/pictures/||'; exit; fi
folder=${2:?Say which folder they go to}
git fetch -q --depth=1 --no-tags origin "refs/pictures/$1"
mkdir -p "$folder"; git archive FETCH_HEAD | tar -xC "$folder"
git log -1 --format='%s, %cr' FETCH_HEAD; ls "$folder"
