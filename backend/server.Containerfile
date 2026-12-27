# The image a server runs: Stego's service, the accounts program and prepare, on nothing at all. There is no shell, no package and
# no library in it, so what can have a hole is these three programs and the Go that built them.
#
# Stego writes a Containerfile of its own beside this one. It is for the service alone and for a build system called Konflux, so it
# isn't used here. The build comes from Red Hat's hardened images: https://images.redhat.com
FROM --platform=$BUILDPLATFORM registry.access.redhat.com/hi/go:1.27-builder@sha256:7e1ee5de46eec7615da55ea1725edb8b617c756b967d372dfb31db96df55233b AS build
USER 0
WORKDIR /src
ENV CGO_ENABLED=0 GOTOOLCHAIN=local GOFLAGS=-mod=readonly GOCACHE=/cache
COPY go.mod go.sum ./
RUN --mount=type=cache,target=/go --mount=type=cache,target=/cache go mod download && go mod verify
COPY out/ out/
COPY accounts/ accounts/
COPY prepare/ prepare/
ARG TARGETARCH
RUN --mount=type=cache,target=/go --mount=type=cache,target=/cache mkdir /made && export GOARCH=$TARGETARCH && \
    go build -trimpath -buildvcs=false -ldflags=-s -o /made/service ./out && \
    go build -trimpath -buildvcs=false -ldflags=-s -o /made/accounts ./accounts && \
    go build -trimpath -buildvcs=false -ldflags=-s -o /made/prepare ./prepare
RUN for f in /etc/ssl/certs/ca-certificates.crt /etc/pki/ca-trust/extracted/pem/tls-ca-bundle.pem; do [ ! -f $f ] || cp -L $f /made/ca-certificates.crt; done; test -s /made/ca-certificates.crt

FROM scratch
COPY --from=build /made/ca-certificates.crt /etc/ssl/certs/ca-certificates.crt
COPY --from=build /made/service /made/accounts /made/prepare /
COPY out/internal/tenancy/migrations/roles.sql /roles.sql
USER 65532:65532
ENTRYPOINT ["/service"]
