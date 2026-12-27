# The image that hands out the web app on a server: the built app and one small program, on nothing at all (docs/server.md).
# `npm run build` comes first: the app is the same for every kind of computer, so only the program is built here.
FROM --platform=$BUILDPLATFORM registry.access.redhat.com/hi/go:1.27-builder@sha256:7e1ee5de46eec7615da55ea1725edb8b617c756b967d372dfb31db96df55233b AS build
USER 0
WORKDIR /src
ENV CGO_ENABLED=0 GOTOOLCHAIN=local GOFLAGS=-mod=readonly
COPY serve/ ./
ARG TARGETARCH
RUN GOARCH=$TARGETARCH go build -trimpath -buildvcs=false -ldflags=-s -o /made/serve .

FROM scratch
COPY --from=build /made/serve /serve
COPY dist/ /web/
USER 65532:65532
EXPOSE 8000
ENTRYPOINT ["/serve", "/web"]
