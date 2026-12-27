### The year a piano was built, looked up from its serial number in the app's own table. These stand under the field for the number.

# One year that the number can mean.
# $year (Text) - 1984
years-likely = Likely { $year }
# The words under that year are up to three sentences: which pianos it is about, how far off it may be, and what checks it.
# $from (Text) - 1982
# $to (Text) - 1987
years-between = Between { $from } and { $to }.
# A maker may number some pianos apart, so that the same number means another year.
# $kind (one of grand, upright, grand-and-large-upright, small-upright, square, cabinet, cottage-upright, small-grand, boudoir-grand, cottage-grand, piccolo, mini, early-copy, later-owner, other, paris, london, japan, china, indonesia, taiwan, usa, england, germany) - which pianos this year is about
years-kind = { $kind ->
    [grand] If it is a grand.
    [upright] If it is an upright.
    [grand-and-large-upright] If it is a grand or a large upright.
    [small-upright] If it is a small upright, such as an Acrosonic.
    [square] If it is a square piano.
    [cabinet] If it is a cabinet piano.
    [cottage-upright] If it is a cottage upright.
    [small-grand] If it is one of the small grands first made in 1834.
    [boudoir-grand] If it is a boudoir grand.
    [cottage-grand] If it is a cottage grand.
    [piccolo] If it is a piccolo upright.
    [mini] If it is a Pianette or a Minipiano.
    [early-copy] If it is a copy of an early instrument.
    [later-owner] If it was built for a later owner of the name.
    [paris] Made in Paris.
    [london] Made in London.
    [japan] Made in Japan.
    [china] Made in China.
    [indonesia] Made in Indonesia.
    [taiwan] Made in Taiwan.
    [usa] Made in the United States.
    [england] Made in England.
    [germany] Made in Germany.
   *[other] If it is one of those numbered apart from the others.
}
# What the year rests on. A piano of known year is one with a date written inside it or in the maker's books.
# $check (one of none, pianos, sources, both) - what there is to check it by
years-check = { $check ->
    [pianos] From one source, tried on pianos whose year is known.
    [sources] From more than one source.
    [both] From more than one source, and tried on pianos whose year is known.
   *[none] From one source, with nothing to check it by.
}

## When there is no year

years-no-maker = This maker isn't in the app's table of serial numbers.
years-letters = The letters in this number aren't in the table, so it can't say the year.
years-no-number = This number isn't in the table.
# $year (Text) - 1901
years-below = This number is lower than the first one in the table, which is from about { $year }.
# $year (Text) - 2023
years-past = This number is higher than the last one in the table, which is from about { $year }.
