#!/usr/bin/env python3
"""Two of Anna's devices and one of Ben's, against the running backend. Start it with ./dev.sh up, then ./dev.sh check

This is the server's side of it: what it keeps, refuses and hides. The app's own side, with its real core, follows in
core/crates/app/examples/sync.rs. Device is also the smallest example of how the app keeps in step.
"""
import base64, concurrent.futures, datetime, hashlib, json, os, pathlib, secrets, sys, time
from urllib.parse import parse_qs, urlencode, urlparse

HERE = pathlib.Path(__file__).parent
sys.path.append(str(HERE / "trial"))
from browser import FORM, ask, visit
from people import Kanidm

PASSWORDS = dict(line.split("=", 1) for line in (HERE / ".dev/secrets.env").read_text().split())
# One address has it all, as in the app. SERVER names another one than ./dev.sh up makes, and with it goes the check of the service's
# own door, which only ./dev.sh opens.
SERVER = os.environ.get("SERVER", "http://localhost:" + os.environ.get("FRONT_PORT", "8000"))
API = None if "SERVER" in os.environ else "http://127.0.0.1:" + os.environ.get("PORT", "8080")
CLIENT = "open-piano-tuner"
BACK = os.environ.get("BACK", "opentuner://signed-in")  # where the phone apps are called back


def sign_in(name):
    """What the app does: the code flow with PKCE. None when the provider doesn't let this person in."""
    proof = secrets.token_urlsafe(48)
    challenge = base64.urlsafe_b64encode(hashlib.sha256(proof.encode()).digest()).rstrip(b"=").decode()
    status, _, provider = ask("GET", SERVER + "/.well-known/openid-configuration")
    assert status == 200, provider
    query = {"client_id": CLIENT, "redirect_uri": BACK, "response_type": "code", "scope": "pianos",
             "state": secrets.token_urlsafe(9), "code_challenge": challenge, "code_challenge_method": "S256"}
    at = visit(provider["authorization_endpoint"] + "?" + urlencode(query), BACK, name, PASSWORDS[name.upper()])
    if at is None:
        return None
    back = parse_qs(urlparse(at).query)
    assert back["state"] == [query["state"]], "The answer is to another question"
    return Tokens(provider["token_endpoint"], {"grant_type": "authorization_code", "code": back["code"][0], "redirect_uri": BACK, "code_verifier": proof})


class Tokens:
    """The provider's own. The server takes the access token as it is. The other one gets the next pair, once."""
    def __init__(self, url, proof):
        self.url = url
        assert self.fetch(proof), "The provider gives no token for the code"

    def fetch(self, proof):
        status, _, answer = ask("POST", self.url, urlencode(proof | {"client_id": CLIENT}), FORM)
        if status == 200:
            self.access, self.refresh = answer["access_token"], answer["refresh_token"]
        return status == 200

    def renew(self):
        return self.fetch({"grant_type": "refresh_token", "refresh_token": self.refresh})


def open_tenant(access):
    """Someone new needs a tenant, and only an operator can open one."""
    person = json.loads(base64.urlsafe_b64decode(access.split(".")[1] + "=="))["sub"]
    status, _, answer = ask("POST", SERVER + "/api/v1/stego/tenants", json.dumps({"tenant_id": person, "admins": [{"subject": person}]}),
                            {"Authorization": "Bearer " + sign_in("olga").access, "Content-Type": "application/json", "Idempotency-Key": f'"open-{person}"'})
    assert status in (200, 201), answer


class Device:
    # A change can show up this long after changes that arrived later, because Stego lists a row only once SpiceDB knows it.
    LATE = datetime.timedelta(minutes=10)

    def __init__(self, person):
        self.tokens = sign_in(person)
        self.outbox = []     # changes to send, oldest first
        self.changes = {}    # every change this device knows, by id
        self.bookmark = ""   # where to start looking next time
        # A tuner has one library, always with this name, so every device ends up at the same one.
        status, headers, library = self.api("PUT", "/libraries", {"name": "main"})
        if status == 403 and library["code"].endswith("tenant.not_provisioned"):
            open_tenant(self.tokens.access)
            for _ in range(50):  # until the server knows whose it is
                status, headers, library = self.api("PUT", "/libraries", {"name": "main"})
                if status not in (403, 404):
                    break
                time.sleep(0.2)
        assert status in (200, 201), library
        self.path = f"/libraries/{library['id']}/changes"
        self.after = headers.get("Authz-Revocation-Location", "").rsplit("/", 1)[-1]
        for _ in range(50):  # the first time, until the server knows whose it is
            if self.api("GET", self.path)[0] != 404:
                break
            time.sleep(0.2)

    def libraries(self):
        return self.api("GET", "/libraries")[2]["items"]

    def api(self, method, path, body=None, headers=None):
        headers = {"Authorization": "Bearer " + self.tokens.access, "Content-Type": "application/json"} | (headers or {})
        return ask(method, SERVER + "/api/v1" + path, None if body is None else json.dumps(body), headers)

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


def pull_until(device, wanted, patience=20):
    """A change is readable a moment after it was sent, so give it some seconds."""
    start = time.time()
    got = device.pull()
    while got < wanted and time.time() - start < patience:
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

    started = time.time()
    burst = [phone.save(f"times/{secrets.token_hex(8)}", {"n": n}) for n in range(300)]
    with concurrent.futures.ThreadPoolExecutor(8) as many:
        answers = [answer[0] for answer in many.map(phone.send, burst)]
    phone.outbox.clear()
    took_to_send = time.time() - started
    got, took = pull_until(laptop, 300, 60)
    check("300 changes at once all arrive", set(answers) == {201} and got == 300, f"sent in {took_to_send:.1f} s, the last one readable {took} later")
    twice = "times/" + secrets.token_hex(8)
    check("A change sent twice in a row is one change", [phone.send(phone.save(twice, {"n": 1}))[0], phone.send(phone.outbox.pop())[0]] == [201, 200])

    old = laptop.api("GET", laptop.path + "?" + urlencode({"search": f"record = '{twice}'"}))[2]["items"]
    check("A change that nobody needs any more can go", len(old) == 1 and laptop.api("DELETE", f"{laptop.path}/{old[0]['id']}")[0] == 204
          and phone.api("GET", f"{phone.path}/{old[0]['id']}")[0] == 404)

    status, _, item = phone.api("GET", phone.path + "?pageSize=1")
    one = item["items"][0]["id"]
    check("Ben has nothing of Anna's", not set(phone.changes) & set(stranger.changes))
    check("Ben can't list Anna's changes", stranger.api("GET", phone.path)[0] == 404)
    check("Ben can't read one by its id", stranger.api("GET", f"{phone.path}/{one}")[0] == stranger.api("GET", f"{stranger.path}/{one}")[0] == 404)
    check("Ben can't have one go", stranger.api("DELETE", f"{phone.path}/{one}")[0] == 404)
    check("Ben can't add one", stranger.api("PUT", phone.path, sent[0])[0] == 404)
    check("Ben's list of libraries holds only his own", [f"/libraries/{x['id']}/changes" for x in stranger.libraries()] == [stranger.path])
    check("Nobody gets in without signing in", ask("GET", SERVER + "/api/v1" + phone.path)[0] == 401)

    check("Eve has an account at Kanidm, but isn't one of the tuners, and isn't let in", sign_in("eve") is None)

    check("Both of Anna's devices stay signed in side by side", phone.tokens.renew() and laptop.tokens.renew() and phone.tokens.renew())
    check("The server takes the new token", phone.pull() == 0)
    kanidm = Kanidm(PASSWORDS["KANIDM"], PASSWORDS["KANIDM_ADMIN"])
    kanidm.close("ben")
    check("Ben's account is closed in Kanidm: his device gets no new token", not stranger.tokens.renew())
    kanidm.open("ben")

    if API:
        status, headers, _ = ask("OPTIONS", API + "/api/v1/libraries", headers={"Origin": "http://localhost:5173", "Access-Control-Request-Method": "PUT"})
        check("The web app may call it from its own address", status == 204 and headers.get("Access-Control-Allow-Origin") == "http://localhost:5173")
    status, _, document = ask("GET", SERVER + "/api/v1/openapi")
    check("The OpenAPI document is open to everyone", status == 200 and document["openapi"].startswith("3."), "OpenAPI " + document["openapi"])


main()
