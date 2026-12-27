package main

import (
	"context"
	"encoding/json"
	"errors"
	"fmt"
	"io"
	"log"
	"net/http"
	"net/url"
	"strings"
	"sync"
)

// provider is where people sign in: an OpenID Connect provider with a public client for the app, whose userinfo says for which client a
// token is, as Kanidm's and Dex's do. The app knows neither its address nor its name for the app. It opens /dex/auth and asks /dex/token
// here, called so after the first provider there was, and is sent on.
type provider struct {
	issuer, client string
	http           *http.Client
	mu             sync.Mutex
	known          *endpoints
}

type endpoints struct {
	Issuer string `json:"issuer"`
	Page   string `json:"authorization_endpoint"`
	Token  string `json:"token_endpoint"`
	Person string `json:"userinfo_endpoint"`
}

// find reads where everything is from the provider, once it answers.
func (p *provider) find(ctx context.Context) (*endpoints, error) {
	p.mu.Lock()
	defer p.mu.Unlock()
	if p.known != nil {
		return p.known, nil
	}
	var e endpoints
	request, err := http.NewRequestWithContext(ctx, http.MethodGet, strings.TrimSuffix(p.issuer, "/")+"/.well-known/openid-configuration", nil)
	if err != nil {
		return nil, err
	}
	status, err := p.ask(request, &e)
	switch {
	case err != nil:
		return nil, err
	case status != http.StatusOK || e.Page == "" || e.Token == "" || e.Person == "":
		return nil, fmt.Errorf("the sign-in provider answered %d and doesn't say where to sign in", status)
	case e.Issuer != p.issuer:
		return nil, fmt.Errorf("the sign-in provider calls itself %q, so SIGN_IN_ISSUER has to be that", e.Issuer)
	}
	p.known = &e
	return p.known, nil
}

func (p *provider) ask(request *http.Request, into any) (int, error) {
	answer, err := p.http.Do(request)
	if err != nil {
		return 0, err
	}
	defer answer.Body.Close()
	if answer.StatusCode == http.StatusOK && json.NewDecoder(io.LimitReader(answer.Body, 64<<10)).Decode(into) != nil {
		return answer.StatusCode, errors.New("the sign-in provider's answer can't be read")
	}
	return answer.StatusCode, nil
}

// page sends the browser on to the provider's sign-in page.
func (p *provider) page(w http.ResponseWriter, r *http.Request) {
	at, err := p.find(r.Context())
	if err != nil {
		unreachable(w, err)
		return
	}
	query := r.URL.Query()
	query.Set("client_id", p.client)
	http.Redirect(w, r, at.Page+"?"+query.Encode(), http.StatusFound)
}

// token exchanges the code from the sign-in page. The app has no secret: the proof (PKCE) it sends along is what counts.
func (p *provider) token(w http.ResponseWriter, r *http.Request) {
	r.Body = http.MaxBytesReader(w, r.Body, 64<<10)
	if err := r.ParseForm(); err != nil {
		http.Error(w, "not a form", http.StatusBadRequest)
		return
	}
	at, err := p.find(r.Context())
	if err != nil {
		unreachable(w, err)
		return
	}
	r.PostForm.Set("client_id", p.client)
	request, err := http.NewRequestWithContext(r.Context(), http.MethodPost, at.Token, strings.NewReader(r.PostForm.Encode()))
	if err != nil {
		unreachable(w, err)
		return
	}
	request.Header.Set("Content-Type", "application/x-www-form-urlencoded")
	answer, err := p.http.Do(request)
	if err != nil {
		unreachable(w, err)
		return
	}
	defer answer.Body.Close()
	w.Header().Set("Content-Type", answer.Header.Get("Content-Type"))
	w.Header().Set("Cache-Control", "no-store")
	w.WriteHeader(answer.StatusCode)
	_, _ = io.Copy(w, io.LimitReader(answer.Body, 64<<10))
}

// person asks the provider whose token the request carries, so a person is only who the provider says they are.
func (p *provider) person(r *http.Request) (string, int) {
	at, err := p.find(r.Context())
	if err != nil {
		log.Print(err)
		return "", http.StatusServiceUnavailable
	}
	request, err := http.NewRequestWithContext(r.Context(), http.MethodGet, at.Person, nil)
	if err != nil {
		return "", http.StatusInternalServerError
	}
	request.Header.Set("Authorization", r.Header.Get("Authorization"))
	var who struct {
		Issuer   string `json:"iss"`
		Subject  string `json:"sub"`
		Audience string `json:"aud"`
	}
	status, err := p.ask(request, &who)
	switch {
	case status == 0 || status >= 500:
		log.Print("the sign-in provider answered ", status, " ", err)
		return "", http.StatusServiceUnavailable
	case err != nil, status != http.StatusOK, who.Issuer != p.issuer, who.Audience != p.client, who.Subject == "", who.Subject == operator:
		return "", http.StatusUnauthorized
	}
	return who.Subject, http.StatusOK
}

func unreachable(w http.ResponseWriter, err error) {
	var address *url.Error
	if errors.As(err, &address) {
		err = address.Err // without the address, which can hold the code
	}
	log.Print("sign-in: ", err)
	http.Error(w, "The sign-in page can't be reached. Try again later.", http.StatusBadGateway)
}
