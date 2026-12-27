# The lists behind address suggestions

The app suggests addresses from a list for each state that it keeps on the device ([architecture](../../docs/architecture.md)). The lists lie on the
branch [`addresses`](https://github.com/elsell/OpenPianoTuner/tree/addresses), with a word on whose data it is.

To make them again from newer data, say once a year:

```sh
pip install duckdb pyarrow zipcodes
python tools/addresses/fetch.py 2026-12-16.0 /tmp/fetched   # a release of Overture Maps; 10 to 20 minutes
python tools/addresses/pack.py /tmp/fetched /tmp/lists      # 5 minutes, 10 GB of memory
cd core && cargo run --release -p openpianotuner-app --example addresses -- /tmp/lists NY "12 main st, roch"
```

- Put the files under `1/` on the branch `addresses`, in place of the old ones and as its only commit, so that the repository doesn't keep every
  year's. An app fetches a list it uses again when its own is half a year old.
- `pack.py` also writes `core/crates/app/src/addresses/states.json`, which has the states and the sizes. Look at `SOME` in it again.
- A new way of writing the files goes under `2/`, because older apps go on reading `1/`.
