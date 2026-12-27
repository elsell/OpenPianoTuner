### Pianos and their visits, moving strikes to another piano, and Settings.

# The name of the first piano, until the person gives it another. It is saved as it is here.
piano-practice = Practice piano
# The name of a piano made for strikes that were moved. It is saved as it is here.
# $n (Count) - 2
piano-numbered = Piano { $n }
# $n (Count) - which visit
# $day (Day) - when it began
piano-visit = Visit { $n }, { $day }
# $visits (Words) - 2 visits
# $strikes (Words) - 176 strikes
piano-summary = { $visits }, { $strikes }
# $visits (Words) - 2 visits
# $strikes (Words) - 176 strikes
piano-summary-locked = { $visits }, { $strikes }, curve locked
# $count (Count) - how many
visits = { $count ->
    [one] { $count } visit
   *[other] { $count } visits
}
# A client's piano that has no name of its own. It is saved as it is here.
# $client (Text) - the client's name
piano-of-client = { $client }'s piano
piano-plain-low-auto = Find it
# For a new piano: the person doesn't know its lowest plain string.
piano-plain-low-unknown = Not sure
# $n (Count) - which visit
# $day (Day) - when it began
# $strikes (Words) - 88 strikes
piano-visit-info = Visit { $n } began on { $day } and has { $strikes }.
# $day (Day) - when
# $keys (Words) - 88 keys
piano-locked = Curve locked on { $day } from { $keys }.
piano-not-measured = No keys measured yet, so targets are those of a typical piano.
# $keys (Words) - 31 keys
piano-measured-unlocked = { $keys } measured. Lock the curve on Sweep to tune to it.
# $keys (Words) - 31 keys
piano-measured = { $keys } measured.
# $key (Key) - the key
piano-lowest-plain = The lowest plain string is { $key }.

## When strikes look like another piano's

# $piano (Text) - the open piano's name
wrong-piano = This may not be { $piano }. Its saved strings don't match these.
# $piano (Text) - the open piano's name
# $other (Text) - another piano's name
wrong-piano-fits = This may not be { $piano }. Its saved strings don't match these, but those of { $other } do.
# $piano (Text) - the open piano's name
# $days (List) - Dec 18 and Dec 20
wrong-piano-mixed = Some strikes saved under { $piano }, from { $days }, may be another piano's.
# $piano (Text) - the open piano's name
move-why-other = Too many of these strings differ from the ones saved for { $piano }. Pitch isn't counted, so drift or a pitch raise doesn't cause this. New strings can.
# $piano (Text) - the open piano's name
move-why-mixed = The strikes just made match some of those saved for { $piano }, but not the ones ticked here.
move-why = Readings and sound move together, and nothing is lost: they can be moved back the same way.
# $strikes (Words) - 14 strikes
# $piano (Text) - the piano they went to
moved = { $strikes } moved to { $piano }.
moved-open = That piano is open now.
# $piano (Text) - the piano they came from
moved-locked = { $piano }'s curve was locked with them in it: unlock it on Sweep and lock it again.
# $days (Words) - Dec 18
# $strikes (Words) - 14 strikes
move-group = { $days }, { $strikes }
move-latest = Latest
move-new = A new piano

## Settings

# $pianos (Words) - 3 pianos
# $strikes (Words) - 1,204 strikes
# $size (Words) - 3.4 MB
settings-storage = { $pianos } and { $strikes }, { $size }
# What a new piano starts with.
# $pitch (Number) - 440
# $curve (Words) - Octave blend
settings-new-pianos-now = { $pitch } Hz, { $curve }
# $count (Count) - how many
pianos = { $count ->
    [one] { $count } piano
   *[other] { $count } pianos
}
# Under About in Settings. A screen's layout and words can be renewed without a new version of the app
settings-screens-own = The screens this version came with.
# $day (Date) - the day they were made, Dec 28, 2026
settings-screens-newer = Newer screens, from { $day }.
news-new = New
# A heading in What's new.
# $version (Text) - 0.12.0
news-version = Version { $version }
# Under that heading.
# $day (Day) - when that version came out
# $n (Count) - how many changes it brought
news-about = { $n ->
    [one] { $day }, { $n } change
   *[other] { $day }, { $n } changes
}
# Small headings within a version, over what was mended, what became quicker, and what was undone again.
news-fixed = Fixed
news-faster = Faster
news-taken-back = Taken back

## The app

app-stop = Stop
app-listen = Listen
app-no-mic = The microphone is off for this app. Turn it on in the device's settings.
