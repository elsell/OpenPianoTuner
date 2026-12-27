"""Gives the test people of a throwaway Kanidm their passwords: passwords.py <address> <password of idm_admin> <name>=<password>..."""
import json, sys, urllib.request

address, admin, *people = sys.argv[1:]


def ask(method, path, body=None, headers=None):
    request = urllib.request.Request(address + path, None if body is None else json.dumps(body).encode(),
                                     {"Content-Type": "application/json"} | (headers or {}), method=method)
    with urllib.request.urlopen(request) as answer:
        return json.loads(answer.read() or "null"), answer.headers


# the steps of a sign-in, tied together by a header
_, headers = ask("POST", "/v1/auth", {"step": {"init": "idm_admin"}})
session = {"X-KANIDM-AUTH-SESSION-ID": headers["X-KANIDM-AUTH-SESSION-ID"]}
ask("POST", "/v1/auth", {"step": {"begin": "password"}}, session)
done, _ = ask("POST", "/v1/auth", {"step": {"cred": {"password": admin}}}, session)
me = {"Authorization": "Bearer " + done["state"]["success"]}
# A real one asks for a passkey or a second factor. A script has neither.
ask("PUT", "/v1/group/idm_all_persons/_attr/credential_type_minimum", ["any"], me)
for name, password in (p.split("=", 1) for p in people):
    (change, _), _ = ask("GET", f"/v1/person/{name}/_credential/_update", None, me)
    ask("POST", "/v1/credential/_update", [{"password": password}, change], me)
    ask("POST", "/v1/credential/_commit", change, me)
    print("ok   ", name, "has a password")
