// Accounts stands between the sign-in provider and the Stego service, for the two things Stego has no part for:
//
//   - It opens a tuner's own space the first time they sign in. In Stego only an operator can do that.
//   - It gives the app a token Stego accepts. Dex leaves the optional typ out of a token's header, and Stego refuses
//     such a token. See STEGO.md.
//
// It also keeps a device signed in. Dex can't: it holds one refresh token for each person and app, so signing in on a tablet
// signs the phone out.
//
// The app signs in at Dex and sends Dex's access token to POST /token here. It gets a token for the service, good for minutes,
// and a pass, good for months, which it sends to POST /token from then on. Dex itself checks its token: a person is only who
// Dex's userinfo says they are. A pass can't be taken back alone; a new ACCOUNTS_KEY_FILE ends all of them.
//
// "accounts keys" only writes the public key for the service, for when that runs somewhere else, and is done.
package main

import (
	"bytes"
	"crypto"
	"crypto/rand"
	"crypto/rsa"
	"crypto/sha256"
	"crypto/x509"
	"encoding/base64"
	"encoding/binary"
	"encoding/json"
	"encoding/pem"
	"errors"
	"fmt"
	"io"
	"log"
	"net/http"
	"os"
	"slices"
	"strings"
	"sync"
	"time"
)

const (
	lifetime = 15 * time.Minute
	passLife = 180 * 24 * time.Hour
	renewal  = 7 * 24 * time.Hour // a pass older than this is exchanged for a new one
	operator = "accounts"         // the name under which this program opens spaces, granted once in SpiceDB
)

type accounts struct {
	dex, client string // the provider's address as people see it, and the one client whose tokens count
	near        string // where this program itself reaches the provider, which inside a cluster is another address
	api         string
	issuer      string
	audience    string
	origins     []string
	key         *rsa.PrivateKey
	keyID       string
	http        *http.Client
	opened      sync.Map // the spaces known to be open
}

func main() {
	key, err := readKey(os.Getenv("ACCOUNTS_KEY_FILE"))
	if err != nil {
		log.Fatal("the signing key: ", err)
	}
	point := sha256.Sum256(key.N.Bytes())
	a := &accounts{
		dex: os.Getenv("DEX_ISSUER"), client: os.Getenv("DEX_CLIENT"), api: os.Getenv("API_URL"),
		issuer: os.Getenv("ACCOUNTS_ISSUER"), audience: os.Getenv("ACCOUNTS_AUDIENCE"),
		origins: strings.Split(os.Getenv("CORS_ALLOWED_ORIGINS"), ","),
		key:     key, keyID: encode(point[:12]), http: &http.Client{Timeout: 10 * time.Second},
	}
	if file := os.Getenv("ACCOUNTS_PUBLIC_KEY_FILE"); file != "" {
		if err := a.writePublicKey(file); err != nil {
			log.Fatal("the public key: ", err)
		}
	}
	if slices.Contains(os.Args[1:], "keys") {
		return
	}
	if a.near = os.Getenv("DEX_URL"); a.near == "" {
		a.near = a.dex
	}
	mux := http.NewServeMux()
	mux.HandleFunc("POST /token", a.token)
	mux.HandleFunc("OPTIONS /token", func(w http.ResponseWriter, _ *http.Request) { w.WriteHeader(http.StatusNoContent) })
	mux.HandleFunc("GET /healthz", func(http.ResponseWriter, *http.Request) {})
	a.front(mux)
	server := &http.Server{Addr: os.Getenv("ACCOUNTS_ADDRESS"), Handler: a.crossOrigin(mux), ReadHeaderTimeout: 5 * time.Second,
		ReadTimeout: 10 * time.Second, WriteTimeout: 30 * time.Second, MaxHeaderBytes: 32 << 10}
	log.Fatal(server.ListenAndServe())
}

func (a *accounts) token(w http.ResponseWriter, r *http.Request) {
	subject, issued, status := a.holder(r)
	if status != http.StatusOK && issued.IsZero() {
		subject, status = a.person(r)
	}
	if status != http.StatusOK {
		http.Error(w, http.StatusText(status), status)
		return
	}
	// One space for each person. A shop with several people needs a list here of who works where.
	space := subject
	if err := a.open(r, space, subject); err != nil {
		log.Print("could not open a space: ", err)
		http.Error(w, "try again later", http.StatusServiceUnavailable)
		return
	}
	token, err := a.sign(a.audience, lifetime, map[string]any{"sub": subject, "tenant": space})
	if err != nil {
		http.Error(w, "try again later", http.StatusInternalServerError)
		return
	}
	answer := map[string]any{"access_token": token, "token_type": "Bearer", "expires_in": int(lifetime.Seconds())}
	if time.Since(issued) > renewal {
		if answer["refresh_token"], err = a.sign(a.passes(), passLife, map[string]any{"sub": subject}); err != nil {
			http.Error(w, "try again later", http.StatusInternalServerError)
			return
		}
	}
	w.Header().Set("Content-Type", "application/json")
	w.Header().Set("Cache-Control", "no-store")
	_ = json.NewEncoder(w).Encode(answer)
}

// passes is the audience of a pass. The service takes only its own, so a pass is no use there, and a token for it is none here.
func (a *accounts) passes() string { return a.issuer + "/token" }

// holder says whose pass the request carries and when it was given out. The time is zero for anything but a pass of ours.
func (a *accounts) holder(r *http.Request) (string, time.Time, int) {
	pass := strings.TrimPrefix(r.Header.Get("Authorization"), "Bearer ")
	at := strings.LastIndex(pass, ".")
	head, body, _ := strings.Cut(pass[:max(at, 0)], ".")
	signature, err := base64.RawURLEncoding.DecodeString(pass[at+1:])
	sum := sha256.Sum256([]byte(head + "." + body))
	if err != nil || rsa.VerifyPKCS1v15(&a.key.PublicKey, crypto.SHA256, sum[:], signature) != nil {
		return "", time.Time{}, http.StatusUnauthorized
	}
	var claims struct {
		Audience string `json:"aud"`
		Subject  string `json:"sub"`
		Issued   int64  `json:"iat"`
		Expires  int64  `json:"exp"`
	}
	text, err := base64.RawURLEncoding.DecodeString(body)
	if err != nil || json.Unmarshal(text, &claims) != nil || claims.Audience != a.passes() || time.Now().Unix() > claims.Expires {
		return "", time.Unix(claims.Issued, 0), http.StatusUnauthorized
	}
	return claims.Subject, time.Unix(claims.Issued, 0), http.StatusOK
}

// person asks Dex who the bearer is.
func (a *accounts) person(r *http.Request) (string, int) {
	request, err := http.NewRequestWithContext(r.Context(), http.MethodGet, a.near+"/userinfo", nil)
	if err != nil {
		return "", http.StatusInternalServerError
	}
	request.Header.Set("Authorization", r.Header.Get("Authorization"))
	answer, err := a.http.Do(request)
	if err != nil {
		return "", http.StatusServiceUnavailable
	}
	defer answer.Body.Close()
	var who struct {
		Issuer   string `json:"iss"`
		Subject  string `json:"sub"`
		Audience string `json:"aud"`
	}
	switch {
	case answer.StatusCode >= 500:
		return "", http.StatusServiceUnavailable
	case answer.StatusCode != http.StatusOK,
		json.NewDecoder(io.LimitReader(answer.Body, 64<<10)).Decode(&who) != nil,
		who.Issuer != a.dex, who.Audience != a.client, who.Subject == "", who.Subject == operator:
		return "", http.StatusUnauthorized
	}
	return who.Subject, http.StatusOK
}

// open provisions the tenant in Stego. Doing it again changes nothing.
func (a *accounts) open(r *http.Request, space, admin string) error {
	if _, known := a.opened.Load(space); known {
		return nil
	}
	token, err := a.sign(a.audience, lifetime, map[string]any{"sub": operator, "tenant": operator})
	if err != nil {
		return err
	}
	body, _ := json.Marshal(map[string]any{"tenant_id": space, "admins": []any{map[string]string{"subject": admin}}})
	request, err := http.NewRequestWithContext(r.Context(), http.MethodPost, a.api+"/stego/tenants", bytes.NewReader(body))
	if err != nil {
		return err
	}
	request.Header.Set("Authorization", "Bearer "+token)
	request.Header.Set("Content-Type", "application/json")
	request.Header.Set("Idempotency-Key", `"open-`+space+`"`)
	answer, err := a.http.Do(request)
	if err != nil {
		return errors.New("the service does not answer")
	}
	defer answer.Body.Close()
	text, _ := io.ReadAll(io.LimitReader(answer.Body, 4<<10))
	open := answer.StatusCode == http.StatusOK || answer.StatusCode == http.StatusCreated ||
		answer.StatusCode == http.StatusConflict && bytes.Contains(text, []byte("tenant.provisioned"))
	if !open {
		return fmt.Errorf("the service answered %d", answer.StatusCode)
	}
	a.opened.Store(space, true)
	return nil
}

func (a *accounts) sign(audience string, life time.Duration, claims map[string]any) (string, error) {
	now := time.Now()
	claims["iss"], claims["aud"], claims["iat"], claims["exp"] = a.issuer, audience, now.Unix(), now.Add(life).Unix()
	header, _ := json.Marshal(map[string]string{"alg": "RS256", "typ": "at+jwt", "kid": a.keyID})
	body, _ := json.Marshal(claims)
	text := encode(header) + "." + encode(body)
	sum := sha256.Sum256([]byte(text))
	signature, err := rsa.SignPKCS1v15(rand.Reader, a.key, crypto.SHA256, sum[:])
	return text + "." + encode(signature), err
}

func (a *accounts) crossOrigin(next http.Handler) http.Handler {
	return http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		w.Header().Add("Vary", "Origin")
		if origin := r.Header.Get("Origin"); origin != "" && slices.Contains(a.origins, origin) {
			w.Header().Set("Access-Control-Allow-Origin", origin)
			w.Header().Set("Access-Control-Allow-Headers", "Authorization")
		}
		next.ServeHTTP(w, r)
	})
}

func readKey(path string) (*rsa.PrivateKey, error) {
	text, err := os.ReadFile(path)
	if err != nil {
		return nil, err
	}
	block, _ := pem.Decode(text)
	if block == nil {
		return nil, errors.New("no PEM in the file")
	}
	key, err := x509.ParsePKCS8PrivateKey(block.Bytes)
	if err != nil {
		return nil, err
	}
	private, ok := key.(*rsa.PrivateKey)
	if !ok || private.N.BitLen() < 2048 {
		return nil, errors.New("not an RSA key of 2048 bits or more")
	}
	return private, nil
}

// writePublicKey writes the key set that the Stego service checks tokens with.
func (a *accounts) writePublicKey(path string) error {
	exponent := binary.BigEndian.AppendUint32(nil, uint32(a.key.E))
	set, _ := json.Marshal(map[string]any{"keys": []any{map[string]string{"kty": "RSA", "use": "sig", "alg": "RS256", "kid": a.keyID,
		"n": encode(a.key.N.Bytes()), "e": encode(bytes.TrimLeft(exponent, "\x00"))}}})
	return os.WriteFile(path, set, 0o600)
}

func encode(data []byte) string { return base64.RawURLEncoding.EncodeToString(data) }
