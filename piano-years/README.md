# The year a piano was built, from its serial number

A table of 4,714 ranges of serial numbers for 227 makers, with the years they were built, how far off each year may be, and where it
comes from. The app looks a piano up in it on the piano's own page, with no connection needed. Anyone can use it for something else too.

**A year here is an estimate.** 3,751 of the 4,714 ranges have nothing to check them by. [HOW-SURE.md](HOW-SURE.md) says what was tested and
how it went, and [GAPS.md](GAPS.md) what is missing.

| File | What it holds |
|---|---|
| `ranges.csv` | Every range: the numbers, the years, the doubt and the sources |
| `makers.csv` | The makers, how their names are also written, and what to watch out for in their numbers |
| `counts.csv` | The counts a maker kept apart, such as one for each factory, and what the app calls them |
| `single-pianos.csv` | 147 dated pianos of makers with too few of them for a range. The app doesn't use these |
| `sources.csv` | The 190 sources, with their addresses and the day they were read |
| `pack.mjs` | Packs it all for the app |

After a change, run `node piano-years/pack.mjs`, and try a number with
`cd core && cargo run -p openpianotuner-app --example years -- "Yamaha U1" 3500000`.

## Reading it

- `serial_from` and `serial_to` are the first and last number of a range. `date_from` and `date_to` are the dates that belong to them, in years:
  1927.5 is the middle of 1927. For a number in between, go along the straight line.
- `doubt_years` is how far off that date may be to either side. **Show the span, never only the year.**
- `count` is `main`, or one that the maker kept apart: another factory, grands, or pianos that a later owner of the name built. The same number
  then means different years, so ask, or show each. `letters` are the ones that mark a count: J is Indonesia on a Yamaha.
- `cross_check` says what there is to check a range by: `none`, a `dated piano` within two years of it, a `second source`, or both.
- `interpolated` is `yes` when no source prints the year for these numbers, only the ones before and after.
- `grade` says where a range comes from: A the maker itself or its factory books, B other evidence than the trade lists, C trade lists only,
  D a few single pianos. It doesn't say how exact it is.
- Below the first number and past the last one, there is no year. Don't draw the line on.

The number was given while the piano was made. It could be shipped or sold a year or more later. Many old American names were sold on, and then
use the numbers of the later owner.

## Where it comes from

190 sources, the makers' own first: 22 are the makers' own lists and papers, 64 are archives, museums, papers of the time and historians, 77 are technicians, dealers and
collectors, and 27 are trade lists. Many of the trade lists on the web copy the same printed atlas, so together they count as one source, however many
agree. No printed atlas was copied.

Only numbers and years were taken, never a page's words or pictures, and put together here in a form of its own. Sites that forbid copying were
left out, and so were the first and last register numbers in the finding aid of the Philharmonie de Paris, which asks to be asked first. Thank
you to everyone in `sources.csv` who wrote these numbers down and put them where others can read them. If a year is wrong, or something of
yours shouldn't be here, open an issue.
