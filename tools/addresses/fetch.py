"""Brings the addresses of the United States from Overture Maps, without what Open Piano Tuner has no use for, for pack.py.

Overture's files hold the whole world, 28 GB of it. Their ends say which parts are about the United States, and only the wanted columns
of those are read: about 1 GB. Files that are here already aren't fetched again.
"""
import io, multiprocessing, os, pathlib, re, sys, time, urllib.parse, urllib.request
import pyarrow.compute as pc, pyarrow.parquet as pq

STORE = 'https://overturemaps-us-west-2.s3.us-west-2.amazonaws.com/'
WANTED = ['street', 'number', 'postcode', 'postal_city', 'address_levels.list.element.value']
COUNTRY = 'country'


def ask(url, first=None, last=None):
    trouble = None
    for again in range(6):
        try:
            headers = {} if first is None else {'Range': f'bytes={first}-{last - 1}'}
            with urllib.request.urlopen(urllib.request.Request(url, headers=headers), timeout=120) as answer:
                body = answer.read()
            if first is None or len(body) == last - first:
                return body
        except OSError as e:
            trouble = e
        time.sleep(2 ** again)
    raise RuntimeError(f'{url} did not come: {trouble}')


class Far(io.RawIOBase):
    """A file that is read from afar, with the pieces fetched so far."""
    def __init__(self, url, size):
        self.url, self.size, self.at, self.pieces = url, size, 0, {}

    def fetch(self, first, last):
        self.pieces[first, last] = ask(self.url, first, last)
        return self.pieces[first, last]

    def readable(self): return True
    def seekable(self): return True
    def tell(self): return self.at

    def seek(self, by, whence=0):
        self.at = by + (0, self.at, self.size)[whence]
        return self.at

    def read(self, n=-1):
        first, last = self.at, self.size if n < 0 else min(self.size, self.at + n)
        self.at = last
        for (a, b), piece in self.pieces.items():
            if a <= first and last <= b:
                return piece[first - a:last - a]
        return ask(self.url, first, last)


def bring(job):
    number, (key, size), folder = job
    target = folder / f'{number:02}.parquet'
    if target.exists():
        return
    file = Far(STORE + urllib.parse.quote(key), size)
    end = size - int.from_bytes(file.fetch(size - 8, size)[:4], 'little') - 8
    file.fetch(end, size)
    source, writer = pq.ParquetFile(file, buffer_size=0, pre_buffer=False), None
    for g in range(source.metadata.num_row_groups):
        group = source.metadata.row_group(g)
        columns = {c.path_in_schema: c for c in map(group.column, range(group.num_columns))}
        there = columns[COUNTRY].statistics
        if not there.min <= 'US' <= there.max:
            continue
        for name in [*WANTED, COUNTRY]:
            c = columns[name]
            first = min(filter(None, [c.dictionary_page_offset, c.data_page_offset]))
            file.fetch(first, first + c.total_compressed_size)
        rows = source.read_row_group(g, columns=[*WANTED, COUNTRY])
        rows = rows.filter(pc.equal(rows[COUNTRY], 'US')).drop([COUNTRY])
        file.pieces = {k: v for k, v in file.pieces.items() if k[1] == size}
        writer = writer or pq.ParquetWriter(f'{target}.part', rows.schema, compression='zstd')
        writer.write_table(rows)
    if writer:
        writer.close()
        os.rename(f'{target}.part', target)


if __name__ == '__main__':
    release, folder = sys.argv[1], pathlib.Path(sys.argv[2])
    folder.mkdir(parents=True, exist_ok=True)
    listing = ask(f'{STORE}?list-type=2&prefix=release/{release}/theme=addresses/').decode()
    files = [(k, int(s)) for k, s in re.findall(r'<Key>(.*?)</Key>.*?<Size>(\d+)</Size>', listing)]
    with multiprocessing.Pool(24) as pool:
        for _ in pool.imap_unordered(bring, [(n, f, folder) for n, f in enumerate(files)]):
            pass
