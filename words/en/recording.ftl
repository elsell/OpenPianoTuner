### Guided recordings to train the app's hearing with.

## The parts

recording-sweep = Every key once
    .about = The most useful part, best before a tuning.
recording-room = The room
    .about = What the room sounds like with nothing playing.
recording-ends = Bottom and top, soft and loud
    .about = The keys that are hardest to hear.
recording-octaves = Octaves together
    .about = Two keys at once, up the keyboard.
recording-release = Hold, then let go
    .about = What the dampers do to the reading.
recording-noise = Room sounds over a note
    .about = Talking, clapping and knocking while a key rings.
recording-checks = Check intervals
    .about = Real beats, to time against the expected ones.
recording-unisons = One string, then all
    .about = Needs a mute strip.
recording-pins = Turning a pin
    .about = While you tune, on four keys.
# $count (Count) - how long it takes
# $about (Words) - a sentence about the part
recording-part-seconds = { $count ->
    [one] { $count } second. { $about }
   *[other] { $count } seconds. { $about }
}
# $count (Count) - how long it takes
# $about (Words) - a sentence about the part
recording-part-minutes = { $count ->
    [one] { $count } minute. { $about }
   *[other] { $count } minutes. { $about }
}
recording-part-done = Done
# $part (Words) - the name of a part
recording-all = { $part }: all recorded.

## What to do

recording-quiet = Quiet
recording-talk = Talk
recording-do-quiet = Keep the room quiet and don't touch the piano.
recording-do-talk = Talk in a normal voice, without playing.
# $key (Key) - the key
recording-do-one-string = Mute all strings of { $key } but one, tap Ready, then play it once and let it ring.
# $key (Key) - the key
recording-do-all-strings = Take the mute out, tap Ready, then play { $key } once and let it ring.
# $how (one of medium, softly, loudly) - how hard
recording-do-strike = { $how ->
    [softly] Play it once, softly, and let it ring.
    [loudly] Play it once, loudly, and let it ring.
   *[medium] Play it once, at a medium level, and let it ring.
}
# $interval (one of octave, third, fourth, fifth, sixth, tenth, seventeenth) - which two keys
recording-do-pair = { $interval ->
    [octave] Play both together, an octave, and hold them for 2 seconds.
    [third] Play both together, a major third, and hold them for 2 seconds.
    [fourth] Play both together, a fourth, and hold them for 2 seconds.
    [fifth] Play both together, a fifth, and hold them for 2 seconds.
    [sixth] Play both together, a major sixth, and hold them for 2 seconds.
    [tenth] Play both together, a major tenth, and hold them for 2 seconds.
   *[seventeenth] Play both together, a major seventeenth, and hold them for 2 seconds.
}
recording-do-release = Play it and keep the key down until it says to let go.
recording-do-hold = Keep holding.
recording-do-let-go = Let go now.
# $noise (one of talk, clap, knock, rustle) - what to do
recording-do-noise = { $noise ->
    [talk] Play it, and as soon as it sounds, talk in a normal voice.
    [clap] Play it, and as soon as it sounds, clap your hands twice.
    [knock] Play it, and as soon as it sounds, knock on the case.
   *[rustle] Play it, and as soon as it sounds, rustle paper or jingle keys.
}
# $noise (one of talk, clap, knock, rustle) - what to do
recording-do-noise-now = { $noise ->
    [talk] Now talk in a normal voice while it rings.
    [clap] Now clap your hands twice while it rings.
    [knock] Now knock on the case while it rings.
   *[rustle] Now rustle paper or jingle keys while it rings.
}
# $key (Key) - the key
recording-do-pin-ready = Put the lever on a pin of { $key } and tap Ready. Then strike and turn as you normally tune.
recording-do-pin = Strike and turn as you normally do. Tap Done when it's in tune.
recording-listen = Tap Listen first.

## How it went

recording-no-dampers = The dampers weren't heard. Hold the key until it says to let go.
recording-too-loud = Too loud for the microphone. Play it softer, or move further away.
recording-too-quiet = Too quiet to measure. Play it firmer, or move closer.
# $keys (List) - the key, or both
recording-not-clear = { $keys } didn't read clearly. Play it again and let it ring.
# $heard (Key) - the key it sounded like
# $keys (List) - the key asked for, or both
recording-other-key = That sounded like { $heard }. Play { $keys }.
# $keys (List) - the key, or both
recording-got = Got { $keys }.
# $keys (List) - the key, or both
recording-got-unsure = Got { $keys }, marked as not sure.

## How far it is

recording-no-session = No session yet
# $day (Day) - when it began
# $n (Count) - parts done
# $of (Count) - parts there are
recording-session = Session { $day }, { $n } of { $of } parts done
recording-start = Starting a part starts a session. Each part is saved as you go, so you can stop and come back.
# $count (Count) - how many
takes = { $count ->
    [one] { $count } take
   *[other] { $count } takes
}
# $part (Words) - the name of the part
# $n (Count) - which of them
# $of (Count) - how many there are
# $seconds (Number) - 45
recording-left-seconds = { $part }, { $n } of { $of }, about { $seconds } s left
# $part (Words) - the name of the part
# $n (Count) - which of them
# $of (Count) - how many there are
# $minutes (Number) - 4
recording-left-minutes = { $part }, { $n } of { $of }, about { $minutes } min left
# $seconds (Number) - 12
recording-countdown = { $seconds } s
