// Serve hands out the built web app, and nothing else, on a server (docs/server.md). It knows every file it has from the start, so an
// address it doesn't know is a plain 404: /api and the sign-in belong to others at the same address.
package main

import (
	"bytes"
	"compress/gzip"
	"context"
	"crypto/sha256"
	"errors"
	"fmt"
	"io/fs"
	"log"
	"mime"
	"net/http"
	"os"
	"os/signal"
	"path"
	"strconv"
	"strings"
	"syscall"
	"time"
)

type file struct {
	kind, keep, mark string
	plain, small     []byte
}

// What the page may do. Scripts come from here alone. It asks two others for something: the server a person types in with its sign-in
// provider, and GitHub for newer screens (docs/screens.md), so any https address will do for that.
var policy = strings.Join([]string{
	"default-src 'none'", "script-src 'self' 'wasm-unsafe-eval'", "worker-src 'self'", "style-src 'self'", "img-src 'self' blob: data:",
	"media-src 'self' blob:", "font-src 'self'", "manifest-src 'self'", "connect-src 'self' https:", "base-uri 'none'", "form-action 'none'", "frame-ancestors 'none'",
}, "; ")

var kinds = map[string]string{".html": "text/html; charset=utf-8", ".js": "text/javascript; charset=utf-8", ".wasm": "application/wasm", ".webmanifest": "application/manifest+json"}

func read(from fs.FS) (map[string]file, error) {
	files := map[string]file{}
	err := fs.WalkDir(from, ".", func(name string, entry fs.DirEntry, err error) error {
		if err != nil || entry.IsDir() {
			return err
		}
		plain, err := fs.ReadFile(from, name)
		if err != nil {
			return err
		}
		f := file{kind: kinds[path.Ext(name)], keep: "no-cache", mark: fmt.Sprintf("%x", sha256.Sum256(plain))[:20], plain: plain}
		if f.kind == "" {
			f.kind = mime.TypeByExtension(path.Ext(name))
		}
		if strings.HasPrefix(name, "assets/") {
			f.keep = "public, max-age=31536000, immutable" // the name changes with what is in it
		}
		var small bytes.Buffer
		w, _ := gzip.NewWriterLevel(&small, gzip.BestCompression)
		_, _ = w.Write(plain)
		_ = w.Close()
		if small.Len() < len(plain)*9/10 {
			f.small = small.Bytes()
		}
		files["/"+name] = f
		return nil
	})
	if index, ok := files["/index.html"]; ok {
		files["/"] = index
	} else if err == nil {
		err = errors.New("there is no index.html")
	}
	return files, err
}

func serve(files map[string]file) http.Handler {
	return http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		h := w.Header()
		h.Set("X-Content-Type-Options", "nosniff")
		h.Set("Content-Security-Policy", policy)
		h.Set("Permissions-Policy", "microphone=(self), camera=(self), screen-wake-lock=(self), geolocation=(), payment=(), usb=()")
		h.Set("Referrer-Policy", "no-referrer")
		h.Set("Cross-Origin-Opener-Policy", "same-origin")
		f, ok := files[r.URL.Path]
		if !ok {
			h.Set("Cache-Control", "no-store")
			http.Error(w, "Not here.", http.StatusNotFound)
			return
		}
		if r.Method != http.MethodGet && r.Method != http.MethodHead {
			h.Set("Allow", "GET, HEAD")
			http.Error(w, "This only reads.", http.StatusMethodNotAllowed)
			return
		}
		body, mark := f.plain, `"`+f.mark+`"`
		if f.small != nil {
			h.Set("Vary", "Accept-Encoding")
			if strings.Contains(r.Header.Get("Accept-Encoding"), "gzip") {
				body, mark = f.small, `"`+f.mark+`-gz"`
				h.Set("Content-Encoding", "gzip")
			}
		}
		h.Set("Content-Type", f.kind)
		h.Set("Cache-Control", f.keep)
		h.Set("ETag", mark)
		if strings.Contains(r.Header.Get("If-None-Match"), mark) {
			h.Del("Content-Encoding")
			w.WriteHeader(http.StatusNotModified)
			return
		}
		h.Set("Content-Length", strconv.Itoa(len(body)))
		if r.Method == http.MethodGet {
			_, _ = w.Write(body)
		}
	})
}

func main() {
	files, err := read(os.DirFS(os.Args[1]))
	if err != nil {
		log.Fatal("the web app: ", err)
	}
	server := &http.Server{Addr: ":8000", Handler: serve(files), ReadHeaderTimeout: 5 * time.Second, ReadTimeout: 10 * time.Second, WriteTimeout: 2 * time.Minute, IdleTimeout: 2 * time.Minute}
	stop, done := signal.NotifyContext(context.Background(), syscall.SIGTERM, os.Interrupt)
	defer done()
	go func() {
		<-stop.Done()
		time.Sleep(3 * time.Second) // others may not know yet that this one is going
		_ = server.Shutdown(context.Background())
	}()
	log.Printf("%d files at %s", len(files)-1, server.Addr)
	if err := server.ListenAndServe(); !errors.Is(err, http.ErrServerClosed) {
		log.Fatal(err)
	}
	time.Sleep(200 * time.Millisecond)
}
