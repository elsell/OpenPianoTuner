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
resources: [$(realpath --relative-to="$work" "$FIRST"), ingress.yaml]
configMapGenerator:
  - { name: opentuner-sign-in, literals: ["issuer=$idm/oauth2/openid/open-piano-tuner", client=open-piano-tuner] }
patches:
  # Only because this Kanidm's certificate is made here. A real one has one that everybody knows.
  - target: { kind: Deployment, name: opentuner-accounts }
    patch: |
      - { op: add, path: /spec/template/spec/volumes/-, value: { name: sign-in, secret: { secretName: sign-in-certificate, defaultMode: 0440 } } }
      - { op: add, path: /spec/template/spec/containers/0/volumeMounts/-, value: { name: sign-in, mountPath: /run/opentuner/sign-in } }
      - { op: add, path: /spec/template/spec/containers/0/env/-, value: { name: SSL_CERT_FILE, value: /run/opentuner/sign-in/chain.pem } }
EOF
cat >"$work/ingress.yaml" <<'EOF'
apiVersion: networking.k8s.io/v1
kind: Ingress
metadata:
  name: opentuner
  annotations: { nginx.ingress.kubernetes.io/ssl-redirect: "false" }
spec:
  ingressClassName: nginx
  rules:
    - host: localhost
      http:
        paths:
          - {path: /, pathType: Prefix, backend: {service: {name: opentuner-front, port: {number: 80}}}}
EOF
kubectl kustomize "$work" >"$work/all.yaml"
grep image: "$work/all.yaml" | sort | uniq -c
for try in 1 2 3 4 5 6; do kubectl apply --server-side -f "$work/all.yaml" && break; [ $try != 6 ]; sleep 10; done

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
kubectl -n ingress-nginx port-forward service/ingress-nginx-controller 8000:80 >/dev/null &
trap 'kill %1 %2; rm -rf "$work"' EXIT
for _ in $(seq 30); do curl -fsS $at/accounts/healthz && break; sleep 1; done
SERVER=$at python3 ../end_to_end.py
SERVER=$at BACK=https://opentuner.example.com/ python3 ../end_to_end.py | tail -1 # the web app's way back

echo "=== The live version is running and holds Anna's pianos. Now the new files."
db() { k exec opentuner-postgres-1 -c postgres -- psql -qAt -U postgres -d opentuner -c "select table_schema||'.'||table_name||' '||(xpath('/row/n/text()', query_to_xml(format('select count(*) n from %I.%I', table_schema, table_name), false, true, '')))[1]::text from information_schema.tables where table_type='BASE TABLE' and table_schema not in ('pg_catalog','information_schema') order by 1"; }
db >"$work/before"; cat "$work/before"
pod() { k get pod opentuner-postgres-1 -o jsonpath='{.metadata.uid} {.status.containerStatuses[0].restartCount}{"\n"}'; }
was=$(pod)
old=$PWD/base
sed -i "s|^resources: .*|resources: [$(realpath --relative-to="$work" "$THEN"), ingress.yaml]|" "$work/kustomization.yaml"
k get cluster opentuner-postgres -o jsonpath='{.spec.imageName}{"\n"}'; k get pod opentuner-postgres-1 -o jsonpath='{.status.containerStatuses[0].imageID}{"\n"}'
cat >"$work/ingress.yaml" <<'EOF'
apiVersion: networking.k8s.io/v1
kind: Ingress
metadata:
  name: opentuner
  annotations: { nginx.ingress.kubernetes.io/ssl-redirect: "false" }
spec:
  ingressClassName: nginx
  rules:
    - host: localhost
      http:
        paths:
          - {path: /api, pathType: Prefix, backend: {service: {name: opentuner-front, port: {number: 80}}}}
          - {path: /accounts, pathType: Prefix, backend: {service: {name: opentuner-front, port: {number: 80}}}}
          - {path: /dex, pathType: Prefix, backend: {service: {name: opentuner-front, port: {number: 80}}}}
          - {path: /, pathType: Prefix, backend: {service: {name: open-piano-tuner-web, port: {number: 80}}}}
EOF
kubectl kustomize "$work" >"$work/new.yaml"; grep image: "$work/new.yaml" | sort | uniq -c
(while :; do printf '%s %s\n' "$(date +%s.%N | cut -c1-12)" "$(curl -s -m 2 -o /dev/null -w '%{http_code}' $at/accounts/healthz)/$(curl -s -m 2 -o /dev/null -w '%{http_code}' $at/api/v1/openapi)"; sleep 0.3; done >"$work/answers") & poll=$!
k delete job --all --wait # Argo CD replaces it, as its annotation says
kubectl apply --server-side -f "$work/new.yaml" | grep -v unchanged
for d in $(k get deployment -o name); do k rollout status $d --timeout=4m; done
for _ in $(seq 60); do [ "$(k get pod opentuner-postgres-1 -o jsonpath='{.spec.containers[0].image}' 2>/dev/null)" = "$(k get cluster opentuner-postgres -o jsonpath='{.spec.imageName}')" ] && break; sleep 2; done
k wait --for=condition=Ready pod/opentuner-postgres-1 --timeout=3m; for d in $(k get deployment -o name); do k rollout status $d --timeout=4m; done
sleep 30; kill $poll; k get cluster opentuner-postgres; k get pod opentuner-postgres-1 -o jsonpath='{.status.containerStatuses[0].imageID}{"\n"}'
echo "answers during it:"; cut -d' ' -f2 "$work/answers" | sort | uniq -c; awk '$2!="200/200"{if(!a)a=$1;b=$1}END{print "not all there for", b-a, "s"}' "$work/answers"
db >"$work/after"; diff "$work/before" "$work/after" && echo "ok    Every table has the rows it had"
echo "PostgreSQL before: $was, after: $(pod)"
k get pods
curl -fsS $at/ | grep -o '<div id="app">'; curl -fsSI $at/ | grep -i "content-security\|permissions-policy"
echo "$(curl -s -o /dev/null -w '%{http_code}' $at/.well-known/openid-configuration) for the new sign-in, which is not there yet"
echo "$(curl -s -o /dev/null -w '%{http_code}' $at/dex/auth) at /dex/auth, $(curl -s -o /dev/null -w '%{http_code}' $at/api/v1/libraries) at /api without a sign-in"
SERVER=$at python3 ../end_to_end.py
cd ../../apps/web && node scripts/beside.mjs $at/
