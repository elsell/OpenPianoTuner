#!/usr/bin/env python3
"""Anna tunes Ben's piano. Olga has nothing to do with either. Against the running backend: ../dev.sh up, then ../dev.sh check

This is the server's side: who may see and do what. The apps' own side, two real cores that meet here, is in
core/crates/app/examples/owner.rs.
"""
import base64, json, pathlib, secrets, sys, time

sys.path.append(str(pathlib.Path(__file__).parent.parent))
from end_to_end import SERVER, ask, check, sign_in

PORTAL = SERVER + "/portal/v1"


class Person:
    def __init__(self, name):
        self.access = sign_in(name).access
        claims = json.loads(base64.urlsafe_b64decode(self.access.split(".")[1] + "=="))
        encode = lambda text: base64.urlsafe_b64encode(text.encode()).rstrip(b"=").decode()
        # what the tuner's app puts into an invitation, so that the owner's app can name the tuner
        self.id = encode(claims["iss"]) + "|" + encode(claims["sub"])

    def ask(self, method, path, body=None):
        headers = {"Authorization": "Bearer " + self.access, "Content-Type": "application/json"}
        if method == "POST":
            headers["Idempotency-Key"] = f'"{secrets.token_hex(12)}"'
        status, _, answer = ask(method, PORTAL + path, None if body is None else json.dumps(body), headers)
        return status, answer

    def list(self, path):
        status, answer = self.ask("GET", path)
        return [x["key"] if "key" in x else x["id"] for x in answer["items"]] if status == 200 else status


def wait_for(what, wanted):
    """SpiceDB hears of a new row a moment later."""
    start = time.time()
    while (got := what()) != wanted and time.time() - start < 15:
        time.sleep(0.1)
    return got == wanted, f"{time.time() - start:.1f} s"


def main():
    anna, ben, olga = Person("anna"), Person("ben"), Person("olga")
    before = set(anna.list("/links"))
    code = secrets.token_hex(16)
    status, link = ben.ask("POST", "/links", {"tuner": anna.id, "code": code})
    check("Ben takes up Anna's invitation", status == 201, status if status != 201 else "")
    at = "/links/" + link["id"]
    right, took = wait_for(lambda: set(anna.list("/links")) - before, {link["id"]})
    check("Anna's app finds him by its code", right and anna.ask("GET", at)[1]["code"] == code, took)

    page = {"key": "home", "rev": "1", "body": json.dumps({"name": "Hall upright"})}
    status, _ = anna.ask("PUT", at + "/pages", page)
    check("Anna's app writes a page for Ben", status == 201, status if status != 201 else "")
    right, took = wait_for(lambda: ben.list(at + "/pages?fields=key,rev"), ["home"])
    check("Ben sees it", right, took)
    status, _ = anna.ask("PUT", at + "/pages", page | {"rev": "2", "body": "{}"})
    row = ben.ask("GET", at + "/pages")[1]["items"][0]
    check("A page can be written anew", status == 200 and row["rev"] == "2" and row["body"] == "{}", status)

    letter = {"key": "check/ab12", "body": base64.b64encode(secrets.token_bytes(300_000)).decode()}
    status, _ = ben.ask("PUT", at + "/letters", letter)
    check("Ben sends a check of his piano, with its sound", status == 201, status if status != 201 else "400 KB")
    right, took = wait_for(lambda: anna.list(at + "/letters?fields=key"), ["check/ab12"])
    row = anna.ask("GET", at + "/letters")[1]["items"][0]
    check("Anna's app has it whole", right and row["body"] == letter["body"], took)
    status, _ = ben.ask("PUT", at + "/letters", letter)
    check("Sending it again changes nothing", status == 200 and len(anna.list(at + "/letters")) == 1, status)

    check("Ben can't write a page", ben.ask("PUT", at + "/pages", page)[0] == 404)
    check("Anna can't write a letter in his name", anna.ask("PUT", at + "/letters", letter | {"key": "x"})[0] == 404)
    check("Olga finds no link, no page and no letter", [olga.ask("GET", at + x)[0] for x in ("", "/pages", "/letters")] == [404] * 3 and link["id"] not in olga.list("/links"))
    check("Olga can't take either away", [olga.ask("DELETE", f"{at}/{x}/{anna.ask('GET', f'{at}/{x}')[1]['items'][0]['id']}")[0] for x in ("pages", "letters")] == [404] * 2)
    status, stolen = olga.ask("POST", "/links", {"tuner": anna.id, "code": secrets.token_hex(16)})
    check("Olga can knock at Anna's with a made-up code, and gets nothing by it", status == 201 and olga.list(f"/links/{stolen['id']}/pages") in ([], 404))
    check("Nobody gets in without signing in", ask("GET", PORTAL + "/links")[0] == 401)

    for kind in "letters", "pages":
        for row in anna.ask("GET", f"{at}/{kind}")[1]["items"]:
            check(f"Anna's app clears the {kind} away", anna.ask("DELETE", f"{at}/{kind}/{row['id']}")[0] in (200, 204))
    check("And ends the link", anna.ask("DELETE", at)[0] in (200, 204))
    right, took = wait_for(lambda: ben.ask("GET", at)[0], 404)
    check("It is gone for Ben too", right, took)


if __name__ == "__main__":
    main()
