#!/usr/bin/env bash
# Puts the whole server on the Kubernetes that kubectl points at, with made-up secrets and test tuners, and plays the two devices of
# end_to_end.py against it. People sign in at a Kanidm of its own, with the client of example/kanidm.json. For a throwaway cluster: the
# Server image workflow makes one, with ingress-nginx. This computer has to know kanidm.sign-in.svc as 127.0.0.1. Usage: ./try.sh <image>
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

# Kanidm, with two tuners, Olga, who opens their tenants, and Eve, who has an account but isn't let in.
mkdir -p "$dev"
for name in ANNA BEN EVE OLGA; do echo "$name=$(secret)"; done >"$dev/secrets.env"
. "$dev/secrets.env"
openssl req -x509 -newkey ec -pkeyopt ec_paramgen_curve:P-256 -nodes -days 2 -subj /CN=kanidm -addext subjectAltName=DNS:kanidm.sign-in.svc \
  -keyout "$work/key.pem" -out "$work/chain.pem" 2>/dev/null
s() { kubectl -n sign-in "$@"; }
kubectl create namespace sign-in --dry-run=client -o yaml | kubectl apply -f -
s create configmap kanidm --from-file=../trial/server.toml --from-file="$work/chain.pem" --from-file="$work/key.pem" --dry-run=client -o yaml | s apply -f -
sed 's/"ben"\]/"ben", "olga"]/' example/kanidm.json >"$work/60-opentuner.json"
s create configmap kanidm-people --from-file=../trial/50-people.json --from-file="$work/60-opentuner.json" --dry-run=client -o yaml | s apply -f -
s apply -f ../trial/kanidm.yaml
made sign-in-certificate --from-file="$work/chain.pem"
issuer=$idm/oauth2/openid/open-piano-tuner
sed "s/opentuner.example.com/localhost/; s/externalName: .*/externalName: ${idm:8:18}.cluster.local/; s/idm.example.com/${idm:8:18}/; s/443/8443/; s/^  annotations:/&\n    nginx.ingress.kubernetes.io\/ssl-redirect: \"false\"/" example/ingress.yaml >"$work/ingress.yaml"
# The web app in a browser goes to the address that Kanidm knows.
sed "s/^  name: .*/&-web/; s/name: opentuner-sign-in, port/name: opentuner-sign-in-web, port/; s/externalName: .*/externalName: ${idm:8:18}.cluster.local/; s/idm.example.com/${idm:8:18}/; s/443/8443/" example/ingress.yaml >"$work/ingress-web.yaml"
cat >"$work/kustomization.yaml" <<EOF
apiVersion: kustomize.config.k8s.io/v1beta1
kind: Kustomization
namespace: opentuner
resources: [$(realpath --relative-to="$work" base), ingress.yaml, ingress-web.yaml]
configMapGenerator:
  - { name: opentuner-sign-in, literals: ["issuer=$issuer", client=open-piano-tuner, "keys=$issuer/public_key.jwk"] }
  # Only because this Kanidm's certificate is made here. A real one has one that everybody knows.
  - { name: opentuner-config, behavior: merge, literals: [STEGO_AUTHN_CA_FILE=/run/opentuner/sign-in/chain.pem] }
patches:
  - target: { kind: Deployment, name: "opentuner(-worker)?" }
    patch: |
      - { op: add, path: /spec/template/spec/volumes/-, value: { name: sign-in, secret: { secretName: sign-in-certificate, defaultMode: 0440 } } }
      - { op: add, path: /spec/template/spec/containers/0/volumeMounts/-, value: { name: sign-in, mountPath: /run/opentuner/sign-in } }
images: [{ name: ghcr.io/elsell/openpianotuner-server, newName: "${image%:*}", newTag: "${image##*:}" }, { name: ghcr.io/elsell/openpianotuner-web, newName: web, newTag: try }]
EOF
kubectl kustomize "$work" >"$work/all.yaml"
# ingress-nginx looks at every address first, and may only just have started
for try in 1 2 3 4 5 6; do kubectl apply -f "$work/all.yaml" && break; [ $try != 6 ]; sleep 10; done

s wait --for=condition=Available deployment/kanidm --timeout=3m || { s get pods; s logs deployment/kanidm --tail=40; exit 1; }
s port-forward service/kanidm 8443:8443 >/dev/null &
export SSL_CERT_FILE=$work/chain.pem
for _ in $(seq 30); do curl -fsS $idm/status && break; sleep 1; done
admin=$(s exec deployment/kanidm -- /sbin/kanidmd scripting recover-account idm_admin | grep -o '"output":"[^"]*"' | cut -d'"' -f4)
python3 ../trial/people.py "$idm" "$admin" "anna=$ANNA" "ben=$BEN" "eve=$EVE" "olga=$OLGA"
printf 'KANIDM=%s\nKANIDM_ADMIN=%s\n' "$idm" "$admin" >>"$dev/secrets.env"

if ! k wait --for=condition=Available deployment --all --timeout=4m; then
  k get pods,cluster,certificate
  k get events --sort-by=.lastTimestamp | tail -30
  for pod in $(k get pods -o name); do echo "== $pod"; k logs "$pod" --all-containers --tail=15 || true; done
  exit 1
fi
k get pods
# Olga, by her id in trial/50-people.json
k exec deployment/opentuner -- /prepare operator 2d5a3a4e-7f3a-4a58-8b8e-6c5d9a1e0f04
kubectl -n ingress-nginx port-forward service/ingress-nginx-controller 8000:80 >/dev/null &
trap 'kill %1 %2; rm -rf "$work"' EXIT
for _ in $(seq 30); do curl -fsS $at/.well-known/openid-configuration >/dev/null && curl -fsS $at/api/v1/openapi >/dev/null && break; sleep 1; done
SERVER=$at python3 ../end_to_end.py
SERVER=$at BACK=https://opentuner.example.com/ python3 ../end_to_end.py | tail -1 # the web app's way back
kubectl -n ingress-nginx port-forward service/ingress-nginx-controller 8444:443 >/dev/null &
sleep 2
(cd ../../apps/web && ANNA=$ANNA node scripts/together.mjs "$HOME/together")
