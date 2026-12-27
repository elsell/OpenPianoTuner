"""Packs the addresses that fetch.py brought into one small file for each state, for core/crates/app/src/addresses/list.rs to read.

A file, where every number is a LEB128 varint and every text has its length in one byte before it:
  "OTA1"
  places    how many; for each its name, and its ZIP code plus one, or 0 when nobody said
  streets   how many, in the order of their bytes; for each
              how many bytes it shares with the one before, and the text of the rest
              how many bytes its places take; for each place
                how much further on it is in the list of places, how many bytes its numbers take, and the numbers

The house numbers are in order, each as how much larger it is than the one before, in half bytes: three bits and whether more come,
the lowest first and the lower half of a byte first. A half byte left over is an 8, a number that never ends.

Only the leading digits of a house number are kept, and no flat, name or place on the map.
"""
import collections, json, pathlib, re, sys
import duckdb, pyarrow as pa, zipcodes

HERE = pathlib.Path(__file__).resolve().parents[2] / 'core/crates/app/src/addresses'
SHORT = json.loads((HERE / 'short.json').read_text())
WAYS = {long: short for short, longs in SHORT['ways'].items() for long in [*longs, short.lower()]}
SIDES = {long: short for short, longs in SHORT['sides'].items() for long in [*longs, short.lower()]}
CITIES = {z['zip_code']: (z['city'], z['state']) for z in zipcodes.list_all()}


NAMES = dict(p.split(':') for p in """AK:Alaska AL:Alabama AR:Arkansas AZ:Arizona CA:California CO:Colorado CT:Connecticut DC:District_of_Columbia DE:Delaware
FL:Florida GA:Georgia HI:Hawaii IA:Iowa ID:Idaho IL:Illinois IN:Indiana KS:Kansas KY:Kentucky LA:Louisiana MA:Massachusetts MD:Maryland ME:Maine
MI:Michigan MN:Minnesota MO:Missouri MS:Mississippi MT:Montana NC:North_Carolina ND:North_Dakota NE:Nebraska NH:New_Hampshire NJ:New_Jersey
NM:New_Mexico NV:Nevada NY:New_York OH:Ohio OK:Oklahoma OR:Oregon PA:Pennsylvania PR:Puerto_Rico RI:Rhode_Island SC:South_Carolina SD:South_Dakota
TN:Tennessee TX:Texas UT:Utah VA:Virginia VI:Virgin_Islands VT:Vermont WA:Washington WI:Wisconsin WV:West_Virginia WY:Wyoming""".split())
# Lists with little more than half as many houses as the Census counted homes in 2020, or fewer. The app says so. Look again with new data.
SOME = {'GA', 'ID', 'LA', 'MI', 'MO', 'PA', 'SC', 'SD', 'VI'}


def capital(word):
    """A word of a name written in capitals only, as people write it."""
    if word.upper() in ('US', 'FM', 'CR', 'SR', 'RR', 'TX', 'II', 'III', 'IV', 'JFK', 'MLK'):
        return word.upper()
    if any(c.isdigit() for c in word):
        return word.lower() if re.fullmatch(r'\d+(ST|ND|RD|TH)', word) else word
    word = word.capitalize()
    word = re.sub(r"^(Mc|O')([a-z])", lambda m: m[1] + m[2].upper(), word)
    return re.sub(r'([-/.])([a-z])', lambda m: m[1] + m[2].upper(), word)


def street(name):
    """The usual short form: "NORTH MAIN STREET" and "N Main St" are one street."""
    words = re.sub(r'<null>|[,;]', ' ', name or '', flags=re.I).split()
    if not words or len(name) > 70 or not any(c.isalnum() for c in name):
        return None
    words = [capital(w) if w.isupper() or w.islower() else w for w in words]
    key = lambda i: words[i].lower().strip('.')
    end = len(words) - 1
    if end > 0 and key(end) in SIDES:
        words[end] = SIDES[key(end)]
        end -= 1
    if end > 0 and key(end) in WAYS:
        words[end] = WAYS[key(end)]
        end -= 1
    # "North St" is a name, and so is the North of "North N St"
    if end > 0 and key(0) in SIDES:
        words[0] = SIDES[key(0)]
    return ' '.join(words)


def varint(n):
    out = bytearray()
    while n > 127:
        out.append(n & 127 | 128)
        n >>= 7
    out.append(n)
    return bytes(out)


def text(t):
    b = t.encode()
    return bytes([len(b)]) + b


def halves(numbers):
    out, last = [], 0
    for n in numbers:
        more, last = n - last, n
        while more > 7:
            out.append(more & 7 | 8)
            more >>= 3
        out.append(more)
    out += [8] * (len(out) % 2)
    return bytes(a | b << 4 for a, b in zip(out[::2], out[1::2]))


def pack(rows):
    """Rows of a street, a town, a ZIP code or None, and the numbers there."""
    places = sorted({r[1:3] for r in rows}, key=lambda p: (p[1] or '', p[0]))
    at = {p: i for i, p in enumerate(places)}
    out = bytearray(b'OTA1' + varint(len(places)))
    for town, code in places:
        out += text(town) + varint(int(code) + 1 if code else 0)
    streets = collections.defaultdict(list)
    for name, town, code, numbers in rows:
        streets[name.encode()].append((at[town, code], numbers))
    out += varint(len(streets))
    before = b''
    for name in sorted(streets):
        same = 0
        while same < min(len(before), len(name)) and before[same] == name[same]:
            same += 1
        body, last = bytearray(), 0
        for place, numbers in sorted(streets[name]):
            packed = halves(sorted(numbers))
            body += varint(place - last) + varint(len(packed)) + packed
            last = place
        out += bytes([same, len(name) - same]) + name[same:] + varint(len(body)) + body
        before = name
    return bytes(out)


def main(source, target):
    target = pathlib.Path(target)
    target.mkdir(parents=True, exist_ok=True)
    db = duckdb.connect()
    db.execute("set memory_limit='10GB'")
    db.execute(f"""create table raw as select street, address_levels[1].value state, left(postcode, 5) code, coalesce(postal_city, address_levels[2].value) town,
        postal_city is not null posted, try_cast(regexp_extract(number, '^0*([0-9]{{1,6}})', 1) as int) number
        from read_parquet('{source}/*.parquet') where street is not null""")
    names = [n for (n,) in db.execute('select distinct street from raw').fetchall()]
    db.register('streets', pa.table({'street': names, 'name': [street(n) for n in names]}))
    # of one street written in several ways, the one that isn't all capitals and is found most
    db.execute("""create table ways as select lower(name) low, arg_max(name, n) name from
        (select name, count(*) n from raw join streets using (street) where name is not null group by 1) group by 1""")
    db.execute('create table spelled as select street, ways.name from streets join ways on lower(streets.name) = low')
    sizes = {}
    for (state,) in db.execute('select distinct state from raw where state is not null order by 1').fetchall():
        rows = db.execute("""select name, code, town, posted, list(distinct number) from raw join spelled using (street)
            where state = ? and number > 0 group by all""", [state]).fetchall()
        # a town is what the post calls it. Where the source doesn't know that, it is the ZIP code's own.
        known = collections.defaultdict(set)
        for name, code, town, posted, numbers in rows:
            code = code if code and CITIES.get(code, ('', ''))[1] == state else None
            town = re.sub(r'\s+', ' ', (town or '').strip())
            if code and not posted or not town or 'unincorporated' in town.lower():
                town = CITIES[code][0] if code else ''
            # "Barre City" is Barre to the post
            if code and re.sub(r' (city|town|village|township|twp|borough|cdp)$', '', town, flags=re.I).lower() == CITIES[code][0].lower():
                town = CITIES[code][0]
            if town and len(town) < 60:
                known[name, ' '.join(capital(w) if w.isupper() or w.islower() else w for w in town.split()), code].update(numbers)
        # nobody has to choose between a house and the same one without its ZIP code
        coded = collections.defaultdict(set)
        for (name, town, code), numbers in known.items():
            if code:
                coded[name, town] |= numbers
        kept = [(n, t, c, left) for (n, t, c), numbers in known.items() if (left := numbers if c else numbers - coded.get((n, t), set()))]
        count = sum(len(r[3]) for r in kept)
        if count < 1000:
            continue
        data = pack(kept)
        (target / f'us-{state.lower()}').write_bytes(data)
        sizes[state] = {'houses': count, 'bytes': len(data)}
        print(state, count, len(data), flush=True)
    # what the app says about them
    lines = [json.dumps({'id': s, 'name': NAMES[s].replace('_', ' '), 'bytes': size['bytes'], **({'some': True} if s in SOME else {})}) for s, size in sizes.items()]
    (HERE / 'states.json').write_text('[\n  ' + ',\n  '.join(lines) + '\n]\n')


if __name__ == '__main__':
    main(*sys.argv[1:])
