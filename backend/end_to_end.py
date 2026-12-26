#!/usr/bin/env python3
"""Two of Anna's devices and one of Ben's, against the running backend. Start it with ./dev.sh up, then ./dev.sh check

This is the server's side of it: what it keeps, refuses and hides. The app's own side, with its real core, follows in
core/crates/app/examples/sync.rs. Device is also the smallest example of how the app keeps in step.
"""
import base64, datetime, hashlib, http.client, json, os, pathlib, re, secrets, sys, time
from urllib.parse import parse_qs, urlencode, urlparse

HERE = pathlib.Path(__file__).parent
PASSWORDS = dict(line.split("=", 1) for line in (HERE / ".dev/secrets.env").read_text().split())
API = ("127.0.0.1", int(os.environ.get("PORT", 8080)))
ACCOUNTS = ("127.0.0.1", int(os.environ.get("ACCOUNTS_PORT", 8081)))
DEX = ("localhost", int(os.environ.get("DEX_PORT", 5556)))
BACK = "http://127.0.0.1/signed-in"
FORM = {"Content-Type": "application/x-www-form-urlencoded"}


def ask(where, method, path, body=None, headers=None):
    connection = http.client.HTTPConnection(*where, timeout=60)
    connection.request(method, path, body, headers or {})
    answer = connection.getresponse()
    text = answer.read()
    connection.close()
    is_json = "json" in (answer.getheader("Content-Type") or "")
    return answer.status, dict(answer.getheaders()), json.loads(text) if is_json and text else text.decode(errors="replace")


def sign_in(name):
    """What the app does: the code flow with PKCE, with this script filling in Dex's form in place of a browser."""
    proof = secrets.token_urlsafe(48)
    challenge = base64.urlsafe_b64encode(hashlib.sha256(proof.encode()).digest()).rstrip(b"=").decode()
    query = {"client_id": "opentuner", "redirect_uri": BACK, "response_type": "code", "scope": "openid email offline_access",
             "state": secrets.token_urlsafe(9), "nonce": secrets.token_urlsafe(9), "code_challenge": challenge, "code_challenge_method": "S256"}
    status, headers, page = ask(DEX, "GET", "/dex/auth/local?" + urlencode(query))
    while status in (302, 303):
        login = urlparse(headers["Location"])
        status, headers, page = ask(DEX, "GET", f"{login.path}?{login.query}")
    form = re.search(r'action="([^"]+)"', page)[1].replace("&amp;", "&")
    credentials = urlencode({"login": f"{name}@opentuner.example", "password": PASSWORDS[name.upper()]})
    status, headers, page = ask(DEX, "POST", form, credentials, FORM)
    while not headers.get("Location", "").startswith(BACK):
        assert status in (302, 303), f"Dex did not take the sign-in: {status}"
        step = urlparse(headers["Location"])
        status, headers, page = ask(DEX, "GET", f"{step.path}?{step.query}")
    code = parse_qs(urlparse(headers["Location"]).query)["code"][0]
    status, _, tokens = ask(DEX, "POST", "/dex/token", urlencode({
        "grant_type": "authorization_code", "code": code, "redirect_uri": BACK, "client_id": "opentuner", "code_verifier": proof}), FORM)
    assert status == 200, tokens
    status, _, token = ask(ACCOUNTS, "POST", "/token", headers={"Authorization": "Bearer " + tokens["access_token"]})
    assert status == 200, token
    return token["access_token"]


class Device:
    # A change can show up this long after changes that arrived later, because Stego lists a row only once SpiceDB knows it.
    LATE = datetime.timedelta(minutes=10)

    def __init__(self, person):
        self.token = sign_in(person)
        self.outbox = []     # changes to send, oldest first
        self.changes = {}    # every change this device knows, by id
        self.bookmark = ""   # where to start looking next time
        # Everyone's library has the same name, so two devices that start at the same moment get the same one.
        status, headers, library = self.api("PUT", "/libraries", {"name": "main"})
        assert status in (200, 201, 409), library
        if status == 409:
            time.sleep(1)
            library = self.api("GET", "/libraries")[2]["items"][0]
        self.path = f"/libraries/{library['id']}/changes"
        self.after = headers.get("Authz-Revocation-Location", "").rsplit("/", 1)[-1] if status == 201 else ""

    def api(self, method, path, body=None, headers=None):
        headers = {"Authorization": "Bearer " + self.token, "Content-Type": "application/json"} | (headers or {})
        return ask(API, method, "/api/v1" + path, None if body is None else json.dumps(body), headers)

    def save(self, record, content=None, deleted=False, at=None):
        """Offline: note what a record looks like now. Nothing here needs the server."""
        change = {"change_id": secrets.token_hex(16), "record": record, "deleted": deleted,
                  "changed_at": (at or datetime.datetime.now(datetime.UTC)).isoformat().replace("+00:00", "Z")}
        if content is not None:
            change["body"] = json.dumps(content)
        self.changes[change["change_id"]] = change
        self.outbox.append(change)
        return change

    def push(self):
        while self.outbox:
            status, _, answer = self.send(self.outbox[0])
            if status == 409:    # it got there just before, and the server can't read it back yet
                time.sleep(0.5)
                continue
            assert status in (200, 201), answer
            self.outbox.pop(0)

    def send(self, change):
        # Right after the library was made, a write has to wait until the server knows whose it is.
        return self.api("PUT", self.path, change, {"Authz-Revocation-After": self.after} if self.after else None)

    def pull(self):
        """Look for changes: first only at their ids, then at those this device doesn't know. Gives how many were new."""
        new, cursor = 0, self.bookmark
        while True:
            query = {"orderBy": "received_at", "pageSize": 200, "fields": "change_id,received_at"} | ({"cursor": cursor} if cursor else {})
            status, headers, page = self.api("GET", f"{self.path}?{urlencode(query)}")
            assert status == 200, page
            for item in page["items"]:
                if item["change_id"] not in self.changes:
                    status, _, change = self.api("GET", f"{self.path}/{item['id']}")
                    assert status == 200, change
                    self.changes[change["change_id"]] = change
                    new += 1
            cursor = page.get("next")
            if not cursor:
                return new
            now = datetime.datetime.strptime(headers["Date"], "%a, %d %b %Y %H:%M:%S GMT").replace(tzinfo=datetime.UTC)
            if now - datetime.datetime.fromisoformat(page["items"][-1]["received_at"]) > self.LATE:
                self.bookmark = cursor

    def records(self):
        """What all the changes add up to. The one rule for conflicts: a deletion always wins, then the newest edit."""
        newest = {}
        for change in self.changes.values():
            rank = (change["deleted"], datetime.datetime.fromisoformat(change["changed_at"]), change["change_id"])
            if change["record"] not in newest or rank > newest[change["record"]][0]:
                newest[change["record"]] = rank, change
        return {name: [json.loads(line) for line in change["body"].splitlines()] for name, (_, change) in sorted(newest.items()) if not change["deleted"]}


def check(what, right, detail=""):
    print(("ok    " if right else "WRONG ") + what + (f"  ({detail})" if detail else ""))
    if not right:
        sys.exit(1)


def pull_until(device, wanted):
    """A change is readable a moment after it was sent, so give it up to 20 seconds."""
    start = time.time()
    got = device.pull()
    while got < wanted and time.time() - start < 20:
        time.sleep(0.2)
        got += device.pull()
    return got, f"{time.time() - start:.1f} s"


def main():
    phone, laptop, stranger = Device("anna"), Device("anna"), Device("ben")
    check("Anna signs in on her phone and her laptop, Ben on his phone", phone.path == laptop.path != stranger.path)
    for device in phone, laptop, stranger:
        device.pull()

    piano, visit = "piano/" + secrets.token_hex(8), "visit/" + secrets.token_hex(8)
    strikes = [{"id": secrets.token_hex(8), "key": 1 + n % 88, "at": 1e9 + n, "partial": 1, "frequency": 27.5 * 2 ** (n % 88 / 12), "sigma": 0.12,
                "cents": 0.4, "sure": 0.98, "beatRate": 0.0, "partials": [[p, 27.5 * p, -3.0 * p] for p in range(1, 9)]} for n in range(500)]
    phone.save(piano, {"name": "Church hall upright"})
    phone.save(visit, {"piano": piano, "began": 1e9})
    phone.save(f"strikes/{visit[6:]}/1", strikes)
    phone.save("settings", {"a4": 440})
    sent = list(phone.outbox)
    started = time.time()
    phone.push()
    check("The phone sends a piano, a visit, 500 strikes and the settings", not phone.outbox, f"4 requests, {time.time() - started:.2f} s")
    got, took = pull_until(laptop, 4)
    check("The laptop reads exactly those", got == 4 and laptop.records() == phone.records(), took)

    phone.outbox = list(sent)
    phone.push()
    check("Sending all of it again changes nothing", laptop.pull() == 0 and laptop.records() == phone.records())
    status, _, answer = phone.send(sent[0] | {"body": "{}"})
    check("A change that was sent can't be rewritten", status == 400, answer["validation_errors"][0]["message"])

    # The laptop goes offline, renames the piano, and only comes back after the phone has deleted it.
    time.sleep(0.01)
    phone.save(piano, deleted=True)
    phone.push()
    laptop.save(piano, {"name": "Old church hall upright"}, at=datetime.datetime.now(datetime.UTC) + datetime.timedelta(minutes=5))
    laptop.push()
    got, took = pull_until(laptop, 1)
    check("The laptop learns that the piano was deleted", got == 1 and piano not in laptop.records(), took)
    got, took = pull_until(phone, 1)
    check("The laptop's late edit doesn't bring it back", got == 1 and piano not in phone.records() and phone.records() == laptop.records(), took)

    fresh = Device("anna")
    fresh.pull()
    check("A new device reads the same from the start", fresh.records() == phone.records())

    clip = phone.save("clip/" + strikes[0]["id"], {"wav": base64.b64encode(secrets.token_bytes(250_000)).decode()})
    phone.push()
    got, took = pull_until(laptop, 1)
    check("A sound clip of 250 KB arrives whole", laptop.changes[clip["change_id"]]["body"] == clip["body"], took)

    status, _, item = phone.api("GET", phone.path + "?pageSize=1")
    one = item["items"][0]["id"]
    check("Ben has nothing of Anna's", not set(phone.changes) & set(stranger.changes))
    check("Ben can't list Anna's changes", stranger.api("GET", phone.path)[0] == 404)
    check("Ben can't read one by its id", stranger.api("GET", f"{phone.path}/{one}")[0] == stranger.api("GET", f"{stranger.path}/{one}")[0] == 404)
    check("Ben can't add one", stranger.api("PUT", phone.path, sent[0])[0] == 404)
    check("Ben's list of libraries holds only his own", [f"/libraries/{x['id']}/changes" for x in stranger.api("GET", "/libraries")[2]["items"]] == [stranger.path])
    check("Nobody gets in without signing in", ask(API, "GET", "/api/v1" + phone.path)[0] == 401)

    status, headers, _ = ask(API, "OPTIONS", "/api/v1/libraries", headers={"Origin": "http://localhost:5173", "Access-Control-Request-Method": "PUT"})
    check("The web app may call it from its own address", status == 204 and headers.get("Access-Control-Allow-Origin") == "http://localhost:5173")
    status, _, document = ask(API, "GET", "/api/v1/openapi")
    check("The OpenAPI document is open to everyone", status == 200 and document["openapi"].startswith("3."), "OpenAPI " + document["openapi"])


main()
