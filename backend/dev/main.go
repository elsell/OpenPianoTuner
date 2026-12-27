// Dev stands in for the ingress of a real server (cluster/example/ingress.yaml) on this computer: the web app, the service under /api, the one
// where owners and tuners meet under /portal, and what the sign-in provider says of itself, all at one address.
package main

import (
	"crypto/tls"
	"crypto/x509"
	"log"
	"mime"
	"net/http"
	"net/http/httputil"
	"net/url"
	"os"
)

func main() {
	trust := x509.NewCertPool()
	certificate, err := os.ReadFile(os.Getenv("DEV_CA_FILE"))
	if err != nil || !trust.AppendCertsFromPEM(certificate) {
		log.Fatal("no certificate in DEV_CA_FILE")
	}
	to := func(address string, path string) http.Handler {
		target, err := url.Parse(address)
		if err != nil {
			log.Fatal(err)
		}
		return &httputil.ReverseProxy{
			Transport: &http.Transport{TLSClientConfig: &tls.Config{RootCAs: trust}},
			Rewrite: func(r *httputil.ProxyRequest) {
				r.SetURL(target)
				r.Out.Header.Del("Origin") // the browser sees one site, so there is nothing to allow
				if path != "" {
					r.Out.URL.Path = target.Path + path
				}
			},
		}
	}
	_ = mime.AddExtensionType(".webmanifest", "application/manifest+json")
	const wellKnown = "/.well-known/openid-configuration"
	http.Handle(wellKnown, to(os.Getenv("DEV_ISSUER"), wellKnown))
	http.Handle("/api/", to(os.Getenv("DEV_API"), ""))
	http.Handle("/portal/", to(os.Getenv("DEV_PORTAL"), ""))
	http.Handle("/", http.FileServer(http.Dir(os.Getenv("DEV_WEB"))))
	go func() {
		log.Fatal(http.ListenAndServeTLS(os.Getenv("DEV_TLS_ADDRESS"), os.Getenv("DEV_CERTIFICATE_FILE"), os.Getenv("DEV_KEY_FILE"), nil))
	}()
	log.Fatal(http.ListenAndServe(os.Getenv("DEV_ADDRESS"), nil))
}
