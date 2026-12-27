#!/usr/bin/env bash
# Puts the whole server on the Kubernetes that kubectl points at, with made-up secrets and test tuners, and plays the two devices of
# end_to_end.py against it. For a throwaway cluster: the Server image workflow makes one. Usage: ./try.sh <image>
set -euo pipefail
cd "$(dirname "$0")"
image=$1 dev=$PWD/../.dev work=$(mktemp -d) at=http://localhost:8000
k() { kubectl -n opentuner "$@"; }
secret() { openssl rand -hex 24; }
made() { kubectl create secret generic "$@" -n opentuner --dry-run=client -o yaml | kubectl apply -f -; }

kubectl create namespace opentuner --dry-run=client -o yaml | kubectl apply -f -
kubectl label namespace opentuner pod-security.kubernetes.io/enforce=restricted --overwrite

database() { echo "postgres://$1:$(secret)@opentuner-postgres-rw:5432/$2?sslmode=verify-full&sslrootcert=/run/opentuner/database-ca/ca.crt"; }
made opentuner-database --from-literal=url="$(database opentuner_runtime opentuner)" --from-literal=worker-url="$(database opentuner_worker opentuner)"
made opentuner-database-owner --from-literal=url="$(database opentuner_owner opentuner)"
made opentuner-database-relay --from-literal=url="$(database opentuner_relay opentuner)"
made opentuner-database-spicedb --from-literal=url="$(database spicedb spicedb)"
made opentuner-spicedb --from-literal=preshared-key="$(secret)"
made opentuner-query-cursor --from-literal=key="$(secret)"
made opentuner-accounts --from-literal=key.pem="$(openssl genpkey -algorithm RSA -pkeyopt rsa_keygen_bits:2048 2>/dev/null)"
made opentuner-sign-in --from-literal=SIGN_IN_CLIENT_ID=unused --from-literal=SIGN_IN_CLIENT_SECRET=unused

# In place of a real sign-in provider, two tuners with passwords.
mkdir -p "$dev"
printf 'ANNA=%s\nBEN=%s\n' "$(secret)" "$(secret)" >"$dev/secrets.env"
. "$dev/secrets.env"
tuner() { echo "  - { email: $1@opentuner.example, username: $1, userID: $1, hash: \"$(printf %s "$2" | htpasswd -niBC 10 x | cut -d: -f2)\" }"; }
sed -e "s#https://opentuner.example.com#$at#" -e '/^connectors:/,$d' example/dex.yaml >"$work/dex.yaml"
{ echo 'enablePasswordDB: true'; echo 'staticPasswords:'; tuner anna "$ANNA"; tuner ben "$BEN"; } >>"$work/dex.yaml"
cat >"$work/kustomization.yaml" <<EOF
apiVersion: kustomize.config.k8s.io/v1beta1
kind: Kustomization
namespace: opentuner
resources: [$(realpath --relative-to="$work" base)]
configMapGenerator:
  - { name: opentuner-address, literals: ["issuer=$at/dex"] }
  - { name: opentuner-dex, files: [dex.yaml] }
images: [{ name: ghcr.io/elsell/openpianotuner-server, newName: "${image%:*}", newTag: "${image##*:}" }]
EOF
kubectl kustomize "$work" >"$work/all.yaml"
kubectl apply -f "$work/all.yaml"

if ! k wait --for=condition=Available deployment --all --timeout=4m; then
  k get pods,cluster,certificate
  k get events --sort-by=.lastTimestamp | tail -30
  for pod in $(k get pods -o name); do echo "== $pod"; k logs "$pod" --all-containers --tail=15 || true; done
  exit 1
fi
k get pods
k port-forward service/opentuner-front 8000:80 >/dev/null &
trap 'kill %1; rm -rf "$work"' EXIT
for _ in $(seq 30); do curl -fsS $at/accounts/healthz && break; sleep 1; done
SERVER=$at python3 ../end_to_end.py
SERVER=$at BACK=$at/ python3 ../end_to_end.py | tail -1 # the web app's way back
