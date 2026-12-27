package main

import (
	"io"
	"log"
	"mime"
	"net/http"
	"net/http/httputil"
	"net/url"
	"os"
	"time"
)

// front puts everything at one address, for a server in the workshop or at home: the web app, the way to
// the sign-in page, POST /token and the service. So people type one address into the app. A larger setup does this in its own proxy.
// FRONT_WEB can stay empty: then the server is there for the phone apps only.
func (a *accounts) front(own http.Handler) {
	address := os.Getenv("FRONT_ADDRESS")
	if address == "" {
		return
	}
	_ = mime.AddExtensionType(".webmanifest", "application/manifest+json")
	mux := http.NewServeMux()
	mux.HandleFunc("GET /dex/auth", a.signIn.page)
	mux.HandleFunc("POST /dex/token", a.signIn.token)
	mux.Handle("/api/", pass(a.api))
	mux.Handle("/accounts/", http.StripPrefix("/accounts", own))
	if web := os.Getenv("FRONT_WEB"); web != "" {
		mux.Handle("/", http.FileServer(http.Dir(web)))
	} else {
		mux.HandleFunc("GET /{$}", func(w http.ResponseWriter, _ *http.Request) {
			_, _ = io.WriteString(w, "This is a server for OpenTuner. To use it, type its address into the app, in Settings.\n")
		})
	}
	serve := func(address string) *http.Server {
		return &http.Server{Addr: address, Handler: mux, ReadHeaderTimeout: 5 * time.Second, ReadTimeout: time.Minute, WriteTimeout: time.Minute}
	}
	go func() { log.Fatal(serve(address).ListenAndServe()) }()
	if secure := os.Getenv("FRONT_TLS_ADDRESS"); secure != "" {
		go func() {
			log.Fatal(serve(secure).ListenAndServeTLS(os.Getenv("FRONT_TLS_CERTIFICATE_FILE"), os.Getenv("FRONT_TLS_KEY_FILE")))
		}()
	}
}

// pass hands a request on to the program at this address, with the path as it is.
func pass(to string) http.Handler {
	target, err := url.Parse(to)
	if err != nil {
		log.Fatal("an address to pass requests on to: ", err)
	}
	target.Path = ""
	return &httputil.ReverseProxy{Rewrite: func(r *httputil.ProxyRequest) {
		r.SetURL(target)
		r.Out.Header.Del("Origin") // the browser sees one site, so there is nothing to allow
	}}
}
