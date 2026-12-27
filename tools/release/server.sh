#!/usr/bin/env bash
# Puts the files for Kubernetes on the branch deploy/server, with one image in them: server.sh <image:tag@digest>
# The branch holds nothing else, so its history is the list of what servers ran. Taking a version back is a revert there.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
branch=deploy/server work=$(mktemp -d) from=$(git rev-parse --short HEAD)
if git fetch -q --depth 1 origin "$branch" 2>/dev/null; then git worktree add -q --detach "$work" FETCH_HEAD; else
  git worktree add -q --detach "$work" HEAD && git -C "$work" checkout -q --orphan "$branch"
fi
git -C "$work" rm -rqf . 2>/dev/null || true
mkdir -p "$work/backend/cluster"
cp -R backend/cluster/base "$work/backend/cluster/"
cp -R backend/deploy "$work/backend/"
tagged=${1%@*}
sed -i "s|^    newTag: latest$|    newTag: \"${tagged##*:}\"\n    digest: ${1##*@}|" "$work/backend/cluster/base/kustomization.yaml"
${KUSTOMIZE:-kubectl kustomize} "$work/backend/cluster/base" | grep "image: $1$" >/dev/null
git -C "$work" add -A
git -C "$work" -c user.name="github-actions[bot]" -c user.email="41898282+github-actions[bot]@users.noreply.github.com" \
  commit -qm "chore(server): Run $tagged, built from $from"
git -C "$work" push -q origin "HEAD:refs/heads/$branch"
git worktree remove --force "$work"
