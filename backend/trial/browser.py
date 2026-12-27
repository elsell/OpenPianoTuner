"""A person at the sign-in pages of a throwaway Kanidm. As a program it prints the address they come back to:
browser.py <page> <where it comes back to> <name>, with the password in the environment under the name in capitals."""
import html, http.client, http.cookies, json, os, re, sys
from urllib.parse import urlencode, urljoin, urlparse

FORM = {"Content-Type": "application/x-www-form-urlencoded"}


def ask(method, url, body=None, headers=None, cookies=None):
    at = urlparse(url)
    connection = (http.client.HTTPSConnection if at.scheme == "https" else http.client.HTTPConnection)(at.netloc, timeout=60)
    headers = dict(headers or {})
    if cookies:
        headers["Cookie"] = "; ".join(f"{k}={v}" for k, v in cookies.items())
    connection.request(method, f"{at.path}?{at.query}" if at.query else at.path, body, headers)
    answer = connection.getresponse()
    text = answer.read()
    connection.close()
    if cookies is not None:
        for line in answer.headers.get_all("Set-Cookie") or []:
            cookies.update({name: one.value for name, one in http.cookies.SimpleCookie(line).items()})
    is_json = "json" in (answer.getheader("Content-Type") or "")
    return answer.status, answer.headers, json.loads(text) if is_json and text else text.decode(errors="replace")


def fill_in(form, name, password):
    """What a person does with a page of the sign-in: their name, their password, and yes to whatever else it asks."""
    fields = {}
    for box in re.findall(r"<input[^>]*>", form):
        box = dict(re.findall(r'([a-z]+)="([^"]*)"', box))
        if "name" in box and box.get("type") != "checkbox":
            fields[box["name"]] = html.unescape(box.get("value", ""))
    fields |= {key: value for key, value in {"username": name, "password": password}.items() if key in fields}
    return urlencode(fields)


def visit(at, back, name, password):
    """Goes wherever the pages send it, until it is back. None when the provider doesn't let this person in."""
    cookies = {}
    status, headers, page = ask("GET", at, cookies=cookies)
    for _ in range(12):
        if status in (302, 303):
            at = urljoin(at, headers["Location"])
            if at.startswith(back + "?"):
                return at
            status, headers, page = ask("GET", at, cookies=cookies)
        elif "Access Denied" in page:
            return None
        else:
            form = re.search(r'<form[^>]*action="([^"]+)".*?</form>', page, re.S)
            assert status == 200 and form, f"The sign-in stopped with {status} at {at}: {page[:300]}"
            at = urljoin(at, html.unescape(form[1]))
            status, headers, page = ask("POST", at, fill_in(form[0], name, password), FORM, cookies)
    raise AssertionError("The provider did not take the password")


if __name__ == "__main__":
    page, back, name = sys.argv[1:]
    print(visit(page, back, name, os.environ[name.upper()]))
