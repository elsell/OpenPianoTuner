#!/usr/bin/env bash
# Puts the whole server on the Kubernetes that kubectl points at, with made-up secrets and test tuners, and plays the two devices of
# end_to_end.py against it. People sign in at a Kanidm of its own, with the client of example/kanidm.json. For a throwaway cluster: the
# Server image workflow makes one. This computer has to know kanidm.sign-in.svc as 127.0.0.1. Usage: ./try.sh <image>
set -euo pipefail
cd "$(dirname "$0")"
image=$1 dev=$PWD/../.dev work=$(mktemp -d) at=http://localhost:8000 idm=https://kanidm.sign-in.svc:8443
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

# Kanidm, with two tuners, and Eve, who has an account but isn't one of them.
mkdir -p "$dev"
printf 'ANNA=%s\nBEN=%s\nEVE=%s\n' "$(secret)" "$(secret)" "$(secret)" >"$dev/secrets.env"
. "$dev/secrets.env"
openssl req -x509 -newkey ec -pkeyopt ec_paramgen_curve:P-256 -nodes -days 2 -subj /CN=kanidm -addext subjectAltName=DNS:kanidm.sign-in.svc \
  -keyout "$work/key.pem" -out "$work/chain.pem" 2>/dev/null
s() { kubectl -n sign-in "$@"; }
kubectl create namespace sign-in --dry-run=client -o yaml | kubectl apply -f -
s create configmap kanidm --from-file=trial/server.toml --from-file="$work/chain.pem" --from-file="$work/key.pem" --dry-run=client -o yaml | s apply -f -
s create configmap kanidm-people --from-file=trial/50-people.json --from-file=60-opentuner.json=example/kanidm.json --dry-run=client -o yaml | s apply -f -
s apply -f trial/kanidm.yaml
made sign-in-certificate --from-file="$work/chain.pem"
cat >"$work/kustomization.yaml" <<EOF
apiVersion: kustomize.config.k8s.io/v1beta1
kind: Kustomization
namespace: opentuner
resources: [$(realpath --relative-to="$work" base)]
configMapGenerator:
  - { name: opentuner-sign-in, literals: ["issuer=$idm/oauth2/openid/open-piano-tuner", client=open-piano-tuner] }
patches:
  # Only because this Kanidm's certificate is made here. A real one has one that everybody knows.
  - target: { kind: Deployment, name: opentuner-accounts }
    patch: |
      - { op: add, path: /spec/template/spec/volumes/-, value: { name: sign-in, secret: { secretName: sign-in-certificate, defaultMode: 0440 } } }
      - { op: add, path: /spec/template/spec/containers/0/volumeMounts/-, value: { name: sign-in, mountPath: /run/opentuner/sign-in } }
      - { op: add, path: /spec/template/spec/containers/0/env/-, value: { name: SSL_CERT_FILE, value: /run/opentuner/sign-in/chain.pem } }
images: [{ name: ghcr.io/elsell/openpianotuner-server, newName: "${image%:*}", newTag: "${image##*:}" }]
EOF
kubectl kustomize "$work" >"$work/all.yaml"
kubectl apply -f "$work/all.yaml"

s wait --for=condition=Available deployment/kanidm --timeout=3m || { s get pods; s logs deployment/kanidm --tail=40; exit 1; }
s port-forward service/kanidm 8443:8443 >/dev/null &
export SSL_CERT_FILE=$work/chain.pem
for _ in $(seq 30); do curl -fsS $idm/status && break; sleep 1; done
admin=$(s exec deployment/kanidm -- /sbin/kanidmd scripting recover-account idm_admin | grep -o '"output":"[^"]*"' | cut -d'"' -f4)
python3 trial/passwords.py "$idm" "$admin" "anna=$ANNA" "ben=$BEN" "eve=$EVE"

if ! k wait --for=condition=Available deployment --all --timeout=4m; then
  k get pods,cluster,certificate
  k get events --sort-by=.lastTimestamp | tail -30
  for pod in $(k get pods -o name); do echo "== $pod"; k logs "$pod" --all-containers --tail=15 || true; done
  exit 1
fi
k get pods
k port-forward service/opentuner-front 8000:80 >/dev/null &
trap 'kill %1 %2; rm -rf "$work"' EXIT
for _ in $(seq 30); do curl -fsS $at/accounts/healthz && break; sleep 1; done
SERVER=$at python3 ../end_to_end.py
SERVER=$at BACK=https://opentuner.example.com/ python3 ../end_to_end.py | tail -1 # the web app's way back
