### The year a piano was built, looked up from its serial number in the app's own table. These stand under the field for the number.

# One year that the number can mean.
# $year (Text) - 1984
years-likely = Probablemente { $year }
# The words under that year are up to three sentences: which pianos it is about, how far off it may be, and what checks it.
# $from (Text) - 1982
# $to (Text) - 1987
years-between = Entre { $from } y { $to }.
# A maker may number some pianos apart, so that the same number means another year.
# $kind (one of grand, upright, grand-and-large-upright, small-upright, square, cabinet, cottage-upright, small-grand, boudoir-grand, cottage-grand, piccolo, mini, early-copy, later-owner, other, paris, london, japan, china, indonesia, taiwan, usa, england, germany) - which pianos this year is about
years-kind = { $kind ->
    [grand] Si es de cola.
    [upright] Si es vertical.
    [grand-and-large-upright] Si es de cola o un vertical grande.
    [small-upright] Si es un vertical pequeño, como un Acrosonic.
    [square] Si es un piano de mesa.
    [cabinet] Si es un piano de gabinete.
    [cottage-upright] Si es un vertical bajo de tipo «cottage».
    [small-grand] Si es uno de los pianos de cola pequeños que empezaron en 1834.
    [boudoir-grand] Si es un piano de cola «boudoir».
    [cottage-grand] Si es un piano de cola «cottage».
    [piccolo] Si es un vertical «piccolo».
    [mini] Si es un Pianette o un Minipiano.
    [early-copy] Si es la copia de un instrumento antiguo.
    [later-owner] Si se fabricó para un dueño posterior de la marca.
    [paris] Fabricado en París.
    [london] Fabricado en Londres.
    [japan] Fabricado en Japón.
    [china] Fabricado en China.
    [indonesia] Fabricado en Indonesia.
    [taiwan] Fabricado en Taiwán.
    [usa] Fabricado en Estados Unidos.
    [england] Fabricado en Inglaterra.
    [germany] Fabricado en Alemania.
   *[other] Si es uno de los que se numeraron aparte.
}
# What the year rests on. A piano of known year is one with a date written inside it or in the maker's books.
# $check (one of none, pianos, sources, both) - what there is to check it by
years-check = { $check ->
    [pianos] De una sola fuente, probada con pianos de año conocido.
    [sources] De más de una fuente.
    [both] De más de una fuente, y probado con pianos de año conocido.
   *[none] De una sola fuente, sin nada con que comprobarlo.
}

## When there is no year

years-no-maker = Esta marca no está en la tabla de números de serie de la app.
years-letters = Las letras de este número no están en la tabla, así que no se puede saber el año.
years-no-number = Este número no está en la tabla.
# $year (Text) - 1901
years-below = Este número es menor que el primero de la tabla, que es de hacia { $year }.
# $year (Text) - 2023
years-past = Este número es mayor que el último de la tabla, que es de hacia { $year }.
