"""What an administrator does in a throwaway Kanidm. As a program it gives people their passwords:
people.py <address> <password of idm_admin> <name>=<password>..."""
import json, sys, urllib.request


class Kanidm:
    def __init__(self, address, password):
        self.address, self.me = address, {}
        # the steps of a sign-in, tied together by a header
        _, headers = self.ask("POST", "/v1/auth", {"step": {"init": "idm_admin"}})
        session = {"X-KANIDM-AUTH-SESSION-ID": headers["X-KANIDM-AUTH-SESSION-ID"]}
        self.ask("POST", "/v1/auth", {"step": {"begin": "password"}}, session)
        done, _ = self.ask("POST", "/v1/auth", {"step": {"cred": {"password": password}}}, session)
        self.me = {"Authorization": "Bearer " + done["state"]["success"]}

    def ask(self, method, path, body=None, headers=None):
        request = urllib.request.Request(self.address + path, None if body is None else json.dumps(body).encode(),
                                         {"Content-Type": "application/json"} | self.me | (headers or {}), method=method)
        with urllib.request.urlopen(request) as answer:
            return json.loads(answer.read() or "null"), answer.headers

    def password(self, name, password):
        # A real one asks for a passkey or a second factor. A script has neither.
        self.ask("PUT", "/v1/group/idm_all_persons/_attr/credential_type_minimum", ["any"])
        (change, _), _ = self.ask("GET", f"/v1/person/{name}/_credential/_update")
        self.ask("POST", "/v1/credential/_update", [{"password": password}, change])
        self.ask("POST", "/v1/credential/_commit", change)

    def leave(self, name, group):
        self.ask("DELETE", f"/v1/group/{group}/_attr/member", [name])

    def close(self, name):
        """The account counts for nothing from now on."""
        self.ask("PUT", f"/v1/person/{name}/_attr/account_expire", ["1970-01-01T00:00:00+00:00"])

    def open(self, name):
        self.ask("DELETE", f"/v1/person/{name}/_attr/account_expire")


if __name__ == "__main__":
    kanidm = Kanidm(*sys.argv[1:3])
    for name, password in (p.split("=", 1) for p in sys.argv[3:]):
        kanidm.password(name, password)
        print("ok   ", name, "has a password")
