#!/usr/bin/env bash
# Puts the files for Kubernetes on the branch deploy/server, with one image in them: server.sh <image:tag@digest>
# The server and the web app are built apart, so each brings its own files and leaves the other's as they are.
# The branch holds nothing else, so its history is the list of what servers ran. Taking a version back is a revert there.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
branch=deploy/server from=$(git rev-parse --short HEAD) tagged=${1%@*} base=backend/cluster/base
case $tagged in
  *-web:*) what=web own=(apps/web/cluster) ;;
  *) what=server own=($base backend/deploy) ;;
esac
for try in 1 2 3 4 5; do
  work=$(mktemp -d)
  if git fetch -q --depth 1 origin "$branch" 2>/dev/null; then git worktree add -q --detach "$work" FETCH_HEAD; else
    git worktree add -q --detach "$work" HEAD && git -C "$work" checkout -q --orphan "$branch" && git -C "$work" rm -rqf .
  fi
  for part in "${own[@]}"; do
    rm -rf "${work:?}/$part"
    mkdir -p "$(dirname "$work/$part")"
    cp -R "$part" "$work/$part"
  done
  sed -i -e '/^    digest: /d' -e "s|^    newTag: .*|    newTag: \"${tagged##*:}\"\n    digest: ${1##*@}|" "$work/${own[0]}/kustomization.yaml"
  # What a cluster will read. Before the server was ever published there are only the web app's own files.
  [ -d "$work/$base" ] && all=$base || all=${own[0]}
  ${KUSTOMIZE:-kubectl kustomize} "$work/$all" >"$work.yaml"
  if [ "$what" = server ]; then
    # Stego names the Job before the image and cluster patches are applied.
    # Hash the final pod template so Argo can compare immutable Jobs safely.
    suffix=$(ruby -ryaml -rjson -rdigest -e '
      jobs = YAML.load_stream(STDIN.read).select { |doc|
        doc["kind"] == "Job" && doc.dig("metadata", "labels", "app.kubernetes.io/component") == "migration"
      }
      abort "Expected one migration Job" unless jobs.size == 1
      template = jobs.first.fetch("spec").fetch("template")
      puts Digest::SHA256.hexdigest(JSON.generate(template))[0, 16]
    ' <"$work.yaml")
    cat >>"$work/$base/kustomization.yaml" <<PATCH
  - target: { kind: Job, labelSelector: app.kubernetes.io/component=migration }
    patch: |
      - { op: replace, path: /metadata/name, value: opentuner-migrate-$suffix }
PATCH
    ${KUSTOMIZE:-kubectl kustomize} "$work/$all" >"$work.yaml"
    grep -qx "  name: opentuner-migrate-$suffix" "$work.yaml"
  fi
  if [ $all = "${own[0]}" ] || grep -q apps/web/cluster "$work/$base/kustomization.yaml"; then grep -q "image: $1$" "$work.yaml"; fi
  git -C "$work" add -A
  git -C "$work" -c user.name="github-actions[bot]" -c user.email="41898282+github-actions[bot]@users.noreply.github.com" \
    commit -qm "chore($what): Run $tagged, built from $from"
  if git -C "$work" push -q origin "HEAD:refs/heads/$branch"; then pushed=yes; else pushed=; fi
  git worktree remove --force "$work"
  [ -z "$pushed" ] || exit 0
  sleep $((try * 3)) # the other one put its own there in the meantime
done
echo "The branch $branch didn't take it." >&2
exit 1
