account-signed-in = ‏‮Signed‬‏ ‏‮in‬‏
account-not-signed-in = ‏‮Not‬‏ ‏‮signed‬‏ ‏‮in‬‏
account-again = ‏‮Sign‬‏ ‏‮in‬‏ ‏‮again‬‏
account-again-why = ‏‮The‬‏ ‏‮sign‬‏-‏‮in‬‏ ‏‮ran‬‏ ‏‮out‬‏. ‏‮Your‬‏ ‏‮pianos‬‏ ‏‮are‬‏ ‏‮safe‬‏ ‏‮on‬‏ ‏‮this‬‏ ‏‮device‬‏. ‏‮Sign‬‏ ‏‮in‬‏ ‏‮again‬‏ ‏‮to‬‏ ‏‮keep‬‏ ‏‮them‬‏ ‏‮in‬‏ ‏‮step‬‏.
account-failed = ‏‮The‬‏ ‏‮sign‬‏-‏‮in‬‏ ‏‮didn't‬‏ ‏‮work‬‏. ‏‮Try‬‏ ‏‮it‬‏ ‏‮once‬‏ ‏‮more‬‏.
account-can = ‏‮Everything‬‏ ‏‮works‬‏ ‏‮without‬‏ ‏‮an‬‏ ‏‮account‬‏. ‏‮Sign‬‏ ‏‮in‬‏ ‏‮to‬‏ ‏‮keep‬‏ ‏‮your‬‏ ‏‮pianos‬‏ ‏‮in‬‏ ‏‮step‬‏ ‏‮on‬‏ ‏‮your‬‏ ‏‮other‬‏ ‏‮devices‬‏.
account-needs-server = ‏‮Everything‬‏ ‏‮works‬‏ ‏‮without‬‏ ‏‮an‬‏ ‏‮account‬‏. ‏‮To‬‏ ‏‮keep‬‏ ‏‮your‬‏ ‏‮pianos‬‏ ‏‮in‬‏ ‏‮step‬‏ ‏‮on‬‏ ‏‮your‬‏ ‏‮other‬‏ ‏‮devices‬‏, ‏‮type‬‏ ‏‮the‬‏ ‏‮address‬‏ ‏‮of‬‏ ‏‮an‬‏ ‏‮Open‬‏ ‏‮Piano‬‏ ‏‮Tuner‬‏ ‏‮server‬‏ ‏‮and‬‏ ‏‮sign‬‏ ‏‮in‬‏ ‏‮there‬‏.
sync-waiting-connection =
    { $count ->
        [one] { $count } ‏‮change‬‏ ‏‮waiting‬‏ ‏‮for‬‏ ‏‮a‬‏ ‏‮connection‬‏.
       *[other] { $count } ‏‮changes‬‏ ‏‮waiting‬‏ ‏‮for‬‏ ‏‮a‬‏ ‏‮connection‬‏.
    }
sync-waiting =
    { $count ->
        [one] { $count } ‏‮change‬‏ ‏‮waiting‬‏ ‏‮to‬‏ ‏‮be‬‏ ‏‮sent‬‏.
       *[other] { $count } ‏‮changes‬‏ ‏‮waiting‬‏ ‏‮to‬‏ ‏‮be‬‏ ‏‮sent‬‏.
    }
sync-fetching = ‏‮Fetching‬‏ ‏‮what‬‏ ‏‮your‬‏ ‏‮other‬‏ ‏‮devices‬‏ ‏‮have‬‏.
sync-offline = ‏‮No‬‏ ‏‮connection‬‏ ‏‮to‬‏ ‏‮the‬‏ ‏‮server‬‏.
sync-offline-since =
    { $when ->
        [now] ‏‮No‬‏ ‏‮connection‬‏ ‏‮to‬‏ ‏‮the‬‏ ‏‮server‬‏. ‏‮Last‬‏ ‏‮in‬‏ ‏‮step‬‏ ‏‮just‬‏ ‏‮now‬‏.
        [minutes]
            { $count ->
                [one] ‏‮No‬‏ ‏‮connection‬‏ ‏‮to‬‏ ‏‮the‬‏ ‏‮server‬‏. ‏‮Last‬‏ ‏‮in‬‏ ‏‮step‬‏ { $count } ‏‮minute‬‏ ‏‮ago‬‏.
               *[other] ‏‮No‬‏ ‏‮connection‬‏ ‏‮to‬‏ ‏‮the‬‏ ‏‮server‬‏. ‏‮Last‬‏ ‏‮in‬‏ ‏‮step‬‏ { $count } ‏‮minutes‬‏ ‏‮ago‬‏.
            }
        [hours]
            { $count ->
                [one] ‏‮No‬‏ ‏‮connection‬‏ ‏‮to‬‏ ‏‮the‬‏ ‏‮server‬‏. ‏‮Last‬‏ ‏‮in‬‏ ‏‮step‬‏ { $count } ‏‮hour‬‏ ‏‮ago‬‏.
               *[other] ‏‮No‬‏ ‏‮connection‬‏ ‏‮to‬‏ ‏‮the‬‏ ‏‮server‬‏. ‏‮Last‬‏ ‏‮in‬‏ ‏‮step‬‏ { $count } ‏‮hours‬‏ ‏‮ago‬‏.
            }
       *[day] ‏‮No‬‏ ‏‮connection‬‏ ‏‮to‬‏ ‏‮the‬‏ ‏‮server‬‏. ‏‮Last‬‏ ‏‮in‬‏ ‏‮step‬‏ ‏‮on‬‏ { $day }.
    }
sync-arrived = ‏‮Changes‬‏ ‏‮from‬‏ ‏‮another‬‏ ‏‮device‬‏ ‏‮show‬‏ ‏‮up‬‏ ‏‮when‬‏ ‏‮you‬‏ ‏‮stop‬‏ ‏‮listening‬‏.
sync-connecting = ‏‮Connecting‬‏.
sync-in-step =
    { $when ->
        [now] ‏‮In‬‏ ‏‮step‬‏, ‏‮just‬‏ ‏‮now‬‏.
        [minutes]
            { $count ->
                [one] ‏‮In‬‏ ‏‮step‬‏, { $count } ‏‮minute‬‏ ‏‮ago‬‏.
               *[other] ‏‮In‬‏ ‏‮step‬‏, { $count } ‏‮minutes‬‏ ‏‮ago‬‏.
            }
        [hours]
            { $count ->
                [one] ‏‮In‬‏ ‏‮step‬‏, { $count } ‏‮hour‬‏ ‏‮ago‬‏.
               *[other] ‏‮In‬‏ ‏‮step‬‏, { $count } ‏‮hours‬‏ ‏‮ago‬‏.
            }
       *[day] ‏‮In‬‏ ‏‮step‬‏, ‏‮on‬‏ { $day }.
    }
sync-in-step-behind =
    { $when ->
        [now] ‏‮In‬‏ ‏‮step‬‏, ‏‮just‬‏ ‏‮now‬‏, ‏‮but‬‏ ‏‮for‬‏ ‏‮changes‬‏ ‏‮from‬‏ ‏‮a‬‏ ‏‮newer‬‏ ‏‮version‬‏ ‏‮of‬‏ ‏‮the‬‏ ‏‮app‬‏. ‏‮Update‬‏ ‏‮this‬‏ ‏‮one‬‏ ‏‮to‬‏ ‏‮see‬‏ ‏‮them‬‏.
        [minutes]
            { $count ->
                [one] ‏‮In‬‏ ‏‮step‬‏, { $count } ‏‮minute‬‏ ‏‮ago‬‏, ‏‮but‬‏ ‏‮for‬‏ ‏‮changes‬‏ ‏‮from‬‏ ‏‮a‬‏ ‏‮newer‬‏ ‏‮version‬‏ ‏‮of‬‏ ‏‮the‬‏ ‏‮app‬‏. ‏‮Update‬‏ ‏‮this‬‏ ‏‮one‬‏ ‏‮to‬‏ ‏‮see‬‏ ‏‮them‬‏.
               *[other] ‏‮In‬‏ ‏‮step‬‏, { $count } ‏‮minutes‬‏ ‏‮ago‬‏, ‏‮but‬‏ ‏‮for‬‏ ‏‮changes‬‏ ‏‮from‬‏ ‏‮a‬‏ ‏‮newer‬‏ ‏‮version‬‏ ‏‮of‬‏ ‏‮the‬‏ ‏‮app‬‏. ‏‮Update‬‏ ‏‮this‬‏ ‏‮one‬‏ ‏‮to‬‏ ‏‮see‬‏ ‏‮them‬‏.
            }
        [hours]
            { $count ->
                [one] ‏‮In‬‏ ‏‮step‬‏, { $count } ‏‮hour‬‏ ‏‮ago‬‏, ‏‮but‬‏ ‏‮for‬‏ ‏‮changes‬‏ ‏‮from‬‏ ‏‮a‬‏ ‏‮newer‬‏ ‏‮version‬‏ ‏‮of‬‏ ‏‮the‬‏ ‏‮app‬‏. ‏‮Update‬‏ ‏‮this‬‏ ‏‮one‬‏ ‏‮to‬‏ ‏‮see‬‏ ‏‮them‬‏.
               *[other] ‏‮In‬‏ ‏‮step‬‏, { $count } ‏‮hours‬‏ ‏‮ago‬‏, ‏‮but‬‏ ‏‮for‬‏ ‏‮changes‬‏ ‏‮from‬‏ ‏‮a‬‏ ‏‮newer‬‏ ‏‮version‬‏ ‏‮of‬‏ ‏‮the‬‏ ‏‮app‬‏. ‏‮Update‬‏ ‏‮this‬‏ ‏‮one‬‏ ‏‮to‬‏ ‏‮see‬‏ ‏‮them‬‏.
            }
       *[day] ‏‮In‬‏ ‏‮step‬‏, ‏‮on‬‏ { $day }, ‏‮but‬‏ ‏‮for‬‏ ‏‮changes‬‏ ‏‮from‬‏ ‏‮a‬‏ ‏‮newer‬‏ ‏‮version‬‏ ‏‮of‬‏ ‏‮the‬‏ ‏‮app‬‏. ‏‮Update‬‏ ‏‮this‬‏ ‏‮one‬‏ ‏‮to‬‏ ‏‮see‬‏ ‏‮them‬‏.
    }
sync-refused =
    { $count ->
        [one] ‏‮The‬‏ ‏‮server‬‏ ‏‮doesn't‬‏ ‏‮take‬‏ { $count } ‏‮change‬‏. ‏‮They‬‏ ‏‮are‬‏ ‏‮safe‬‏ ‏‮on‬‏ ‏‮this‬‏ ‏‮device‬‏.
       *[other] ‏‮The‬‏ ‏‮server‬‏ ‏‮doesn't‬‏ ‏‮take‬‏ { $count } ‏‮changes‬‏. ‏‮They‬‏ ‏‮are‬‏ ‏‮safe‬‏ ‏‮on‬‏ ‏‮this‬‏ ‏‮device‬‏.
    }
files-all = ‏‮All‬‏ ‏‮of‬‏ ‏‮them‬‏ ‏‮are‬‏ ‏‮on‬‏ ‏‮the‬‏ ‏‮server‬‏.
files-sending =
    { $count ->
        [one] ‏‮Sending‬‏ { $count } ‏‮to‬‏ ‏‮the‬‏ ‏‮server‬‏.
       *[other] ‏‮Sending‬‏ { $count } ‏‮to‬‏ ‏‮the‬‏ ‏‮server‬‏.
    }
files-wait =
    { $count ->
        [one] { $count } ‏‮waiting‬‏ ‏‮to‬‏ ‏‮be‬‏ ‏‮sent‬‏.
       *[other] { $count } ‏‮waiting‬‏ ‏‮to‬‏ ‏‮be‬‏ ‏‮sent‬‏.
    }
files-wait-for-wifi =
    { $count ->
        [one] { $count } ‏‮waiting‬‏ ‏‮for‬‏ ‏‮Wi‬‏-‏‮Fi‬‏.
       *[other] { $count } ‏‮waiting‬‏ ‏‮for‬‏ ‏‮Wi‬‏-‏‮Fi‬‏.
    }
files-full =
    { $count ->
        [one] ‏‮Your‬‏ ‏‮server‬‏ ‏‮has‬‏ ‏‮no‬‏ ‏‮room‬‏ ‏‮left‬‏ ‏‮for‬‏ { $count } ‏‮of‬‏ ‏‮them‬‏. ‏‮It‬‏ ‏‮is‬‏ ‏‮safe‬‏ ‏‮on‬‏ ‏‮this‬‏ ‏‮device‬‏.
       *[other] ‏‮Your‬‏ ‏‮server‬‏ ‏‮has‬‏ ‏‮no‬‏ ‏‮room‬‏ ‏‮left‬‏ ‏‮for‬‏ { $count } ‏‮of‬‏ ‏‮them‬‏. ‏‮They‬‏ ‏‮are‬‏ ‏‮safe‬‏ ‏‮on‬‏ ‏‮this‬‏ ‏‮device‬‏.
    }
files-not-kept = ‏‮This‬‏ ‏‮server‬‏ ‏‮doesn't‬‏ ‏‮keep‬‏ ‏‮sounds‬‏ ‏‮and‬‏ ‏‮photos‬‏ ‏‮yet‬‏. ‏‮They‬‏ ‏‮are‬‏ ‏‮safe‬‏ ‏‮on‬‏ ‏‮this‬‏ ‏‮device‬‏.
files-refused =
    { $count ->
        [one] ‏‮The‬‏ ‏‮server‬‏ ‏‮doesn't‬‏ ‏‮take‬‏ { $count } ‏‮of‬‏ ‏‮them‬‏. ‏‮It‬‏ ‏‮is‬‏ ‏‮safe‬‏ ‏‮on‬‏ ‏‮this‬‏ ‏‮device‬‏.
       *[other] ‏‮The‬‏ ‏‮server‬‏ ‏‮doesn't‬‏ ‏‮take‬‏ { $count } ‏‮of‬‏ ‏‮them‬‏. ‏‮They‬‏ ‏‮are‬‏ ‏‮safe‬‏ ‏‮on‬‏ ‏‮this‬‏ ‏‮device‬‏.
    }
sound-elsewhere = ‏‮This‬‏ ‏‮sound‬‏ ‏‮is‬‏ ‏‮on‬‏ ‏‮the‬‏ ‏‮device‬‏ ‏‮that‬‏ ‏‮heard‬‏ ‏‮it‬‏.
sound-not-sent-yet = ‏‮This‬‏ ‏‮sound‬‏ ‏‮isn't‬‏ ‏‮on‬‏ ‏‮the‬‏ ‏‮server‬‏ ‏‮yet‬‏. ‏‮It‬‏ ‏‮is‬‏ ‏‮on‬‏ ‏‮the‬‏ ‏‮device‬‏ ‏‮that‬‏ ‏‮heard‬‏ ‏‮it‬‏.
sound-no-connection = ‏‮There‬‏ ‏‮is‬‏ ‏‮no‬‏ ‏‮connection‬‏ ‏‮to‬‏ ‏‮fetch‬‏ ‏‮this‬‏ ‏‮sound‬‏.
addresses-offer = ‏‮Suggest‬‏ ‏‮addresses‬‏ ‏‮as‬‏ ‏‮I‬‏ ‏‮type‬‏
addresses-offer-why = ‏‮Pick‬‏ ‏‮your‬‏ ‏‮state‬‏ ‏‮once‬‏. ‏‮It‬‏ ‏‮works‬‏ ‏‮offline‬‏ ‏‮too‬‏.
addresses-coming = ‏‮Getting‬‏ ‏‮the‬‏ ‏‮addresses‬‏ ‏‮of‬‏ { $state }
addresses-type-on = ‏‮You‬‏ ‏‮can‬‏ ‏‮type‬‏ ‏‮on‬‏ ‏‮by‬‏ ‏‮hand‬‏ ‏‮meanwhile‬‏.
addresses-none = ‏‮No‬‏ ‏‮suggestion‬‏ ‏‮for‬‏ ‏‮this‬‏ ‏‮address‬‏
addresses-none-why = ‏‮Type‬‏ ‏‮on‬‏ ‏‮by‬‏ ‏‮hand‬‏, ‏‮or‬‏ ‏‮add‬‏ ‏‮another‬‏ ‏‮state‬‏.
addresses-fetching = ‏‮Getting‬‏ ‏‮it‬‏
addresses-failed = ‏‮It‬‏ ‏‮didn't‬‏ ‏‮come‬‏. ‏‮Check‬‏ ‏‮your‬‏ ‏‮connection‬‏ ‏‮and‬‏ ‏‮tap‬‏ ‏‮again‬‏.
addresses-some = ‏‮Many‬‏ ‏‮addresses‬‏ ‏‮are‬‏ ‏‮missing‬‏
app-back = ‏‮Back‬‏
app-close = ‏‮Close‬‏
app-waiting = ‏‮Something‬‏ ‏‮new‬‏
app-done = ‏‮Done‬‏
app-choose = ‏‮Choose‬‏
app-photo-elsewhere = ‏‮On‬‏ ‏‮its‬‏ ‏‮way‬‏ ‏‮from‬‏ ‏‮your‬‏ ‏‮other‬‏ ‏‮device‬‏
app-clear = ‏‮Clear‬‏
app-open = ‏‮Open‬‏
app-folded = ‏‮Closed‬‏
app-controls = ‏‮Controls‬‏
app-screens = ‏‮Screens‬‏
app-more = ‏‮More‬‏
app-larger = ‏‮Make‬‏ { $graph } ‏‮larger‬‏
app-smaller = ‏‮Make‬‏ { $graph } ‏‮smaller‬‏
app-whole = ‏‮Show‬‏ ‏‮it‬‏ ‏‮whole‬‏
app-larger-short = ‏‮Make‬‏ ‏‮it‬‏ ‏‮larger‬‏
app-smaller-short = ‏‮Make‬‏ ‏‮it‬‏ ‏‮smaller‬‏
app-graphs = ‏‮Graphs‬‏
app-page = { $screen } - ‏‮Open‬‏ ‏‮Piano‬‏ ‏‮Tuner‬‏
tuned-on = ‏‮Tuned‬‏ { $date }
never-tuned = ‏‮Not‬‏ ‏‮tuned‬‏ ‏‮yet‬‏
tuned-and-due = ‏‮Tuned‬‏ { $date }. ‏‮Due‬‏ ‏‮again‬‏ ‏‮on‬‏ { $due }.
tuned-and-overdue = ‏‮Tuned‬‏ { $date }. ‏‮Due‬‏ ‏‮since‬‏ { $due }.
tuned-no-next = ‏‮Tuned‬‏ { $date }. ‏‮You‬‏ ‏‮turned‬‏ ‏‮reminders‬‏ ‏‮off‬‏ ‏‮for‬‏ ‏‮this‬‏ ‏‮piano‬‏.
first-due = ‏‮The‬‏ ‏‮next‬‏ ‏‮tuning‬‏ ‏‮is‬‏ ‏‮on‬‏ { $due }.
every-months =
    { $n ->
        [one] ‏‮Every‬‏ ‏‮month‬‏
       *[other] ‏‮Every‬‏ { $n } ‏‮months‬‏
    }
every-usual =
    { $n ->
        [one] ‏‮As‬‏ ‏‮usual‬‏, ‏‮every‬‏ ‏‮month‬‏
       *[other] ‏‮As‬‏ ‏‮usual‬‏, ‏‮every‬‏ { $n } ‏‮months‬‏
    }
every-never = ‏‮Don't‬‏ ‏‮remind‬‏ ‏‮me‬‏
months =
    { $n ->
        [one] { $n } ‏‮month‬‏
       *[other] { $n } ‏‮months‬‏
    }
client-none = ‏‮No‬‏ ‏‮client‬‏
client-line = { $pianos }. { $tuned }.
client-line-one = { $piano }. { $tuned }.
client-line-none = ‏‮No‬‏ ‏‮pianos‬‏ ‏‮yet‬‏
client-due = ‏‮Due‬‏
client-call = ‏‮Call‬‏
client-text = ‏‮Text‬‏
client-email = ‏‮Email‬‏
client-map = ‏‮Directions‬‏
client-form-new = ‏‮New‬‏ ‏‮client‬‏
client-form-edit = ‏‮Client‬‏ ‏‮details‬‏
piano-line = { $client }. { $tuned }.
piano-and-more = { $piano }. { $what }
visit-tuned-badge = ‏‮Tuned‬‏
service-none = ‏‮No‬‏ ‏‮notes‬‏ ‏‮yet‬‏
tuning-start = ‏‮Start‬‏ ‏‮tuning‬‏
tuning-go-on = ‏‮Go‬‏ ‏‮on‬‏ ‏‮tuning‬‏
tuning-look = ‏‮See‬‏ ‏‮this‬‏ ‏‮tuning‬‏
visit-open = ‏‮This‬‏ ‏‮visit‬‏
visit-start = ‏‮Start‬‏ ‏‮a‬‏ ‏‮visit‬‏ ‏‮without‬‏ ‏‮tuning‬‏
piano-and-client = { $piano }, { $client }
service-struck = { $keys } ‏‮struck‬‏, ‏‮from‬‏ { $from } ‏‮to‬‏ { $to }.
service-struck-days = { $keys } ‏‮struck‬‏, ‏‮from‬‏ { $from } ‏‮to‬‏ { $to }.
service-not-struck = ‏‮No‬‏ ‏‮keys‬‏ ‏‮struck‬‏ ‏‮at‬‏ ‏‮this‬‏ ‏‮visit‬‏.
part-name =
    { $part ->
        [case] ‏‮Case‬‏ ‏‮and‬‏ ‏‮finish‬‏
        [keys] ‏‮Keys‬‏
        [action] ‏‮Action‬‏
        [hammers] ‏‮Hammers‬‏
        [dampers] ‏‮Dampers‬‏
        [strings] ‏‮Strings‬‏
        [pins] ‏‮Tuning‬‏ ‏‮pins‬‏
        [bridges] ‏‮Bridges‬‏
        [soundboard] ‏‮Soundboard‬‏
        [plate] ‏‮Plate‬‏
        [pedals] ‏‮Pedals‬‏
        [legs] ‏‮Legs‬‏ ‏‮and‬‏ ‏‮casters‬‏
        [room] ‏‮Room‬‏ ‏‮and‬‏ ‏‮humidity‬‏
       *[whole] ‏‮The‬‏ ‏‮whole‬‏ ‏‮piano‬‏
    }
part-short =
    { $part ->
        [case] ‏‮Case‬‏
        [keys] ‏‮Keys‬‏
        [action] ‏‮Action‬‏
        [hammers] ‏‮Hammers‬‏
        [dampers] ‏‮Dampers‬‏
        [strings] ‏‮Strings‬‏
        [pins] ‏‮Pins‬‏
        [bridges] ‏‮Bridges‬‏
        [soundboard] ‏‮Soundboard‬‏
        [plate] ‏‮Plate‬‏
        [pedals] ‏‮Pedals‬‏
        [legs] ‏‮Legs‬‏
        [room] ‏‮Room‬‏
       *[whole] ‏‮Piano‬‏
    }
part-name-photos = { $part } ({ $n })
part-how =
    { $how ->
        [fine] ‏‮Fine‬‏
        [needs] ‏‮Needs‬‏ ‏‮work‬‏
       *[done] ‏‮Done‬‏
    }
part-look = ‏‮Take‬‏ ‏‮a‬‏ ‏‮look‬‏
part-last-needs = ‏‮Needed‬‏ ‏‮work‬‏ ‏‮on‬‏ { $date }.
part-last-needs-note = ‏‮Needed‬‏ ‏‮work‬‏ ‏‮on‬‏ { $date }: { $note }
photos =
    { $n ->
        [one] { $n } ‏‮photo‬‏
       *[other] { $n } ‏‮photos‬‏
    }
photo-no-camera = ‏‮Open‬‏ ‏‮Piano‬‏ ‏‮Tuner‬‏ ‏‮isn't‬‏ ‏‮allowed‬‏ ‏‮to‬‏ ‏‮use‬‏ ‏‮the‬‏ ‏‮camera‬‏. ‏‮You‬‏ ‏‮can‬‏ ‏‮change‬‏ ‏‮that‬‏ ‏‮in‬‏ ‏‮your‬‏ ‏‮device's‬‏ ‏‮settings‬‏.
photo-unreadable = ‏‮That‬‏ ‏‮file‬‏ ‏‮can't‬‏ ‏‮be‬‏ ‏‮opened‬‏ ‏‮as‬‏ ‏‮a‬‏ ‏‮photo‬‏ ‏‮here‬‏. ‏‮One‬‏ ‏‮saved‬‏ ‏‮as‬‏ ‏‮JPEG‬‏ ‏‮or‬‏ ‏‮PNG‬‏ ‏‮works‬‏ ‏‮everywhere‬‏.
inspection-none = ‏‮Not‬‏ ‏‮started‬‏
inspection-needs =
    { $n ->
        [one] { $n } ‏‮part‬‏ ‏‮needs‬‏ ‏‮work‬‏
       *[other] { $n } ‏‮parts‬‏ ‏‮need‬‏ ‏‮work‬‏
    }
inspection-open =
    { $n ->
        [one] { $n } ‏‮part‬‏ ‏‮to‬‏ ‏‮go‬‏
       *[other] { $n } ‏‮parts‬‏ ‏‮to‬‏ ‏‮go‬‏
    }
inspection-fine = ‏‮Everything‬‏ ‏‮is‬‏ ‏‮in‬‏ ‏‮order‬‏
inspection-all-fine = ‏‮Everything‬‏ ‏‮is‬‏ ‏‮fine‬‏
inspection-rest-fine = ‏‮The‬‏ ‏‮rest‬‏ ‏‮is‬‏ ‏‮fine‬‏
measured-pitch = ‏‮Pitch‬‏
measured-pitch-is =
    { $way ->
        [flat] { $cents } ‏‮cents‬‏ ‏‮flat‬‏ ‏‮before‬‏ ‏‮tuning‬‏
        [sharp] { $cents } ‏‮cents‬‏ ‏‮sharp‬‏ ‏‮before‬‏ ‏‮tuning‬‏
       *[level] ‏‮On‬‏ ‏‮pitch‬‏ ‏‮before‬‏ ‏‮tuning‬‏
    }
measured-in-tune = ‏‮In‬‏ ‏‮tune‬‏ ‏‮now‬‏
measured-in-tune-are = { $keys } ‏‮of‬‏ { $all } ‏‮keys‬‏ ‏‮are‬‏ ‏‮within‬‏ { $cents } ‏‮cents‬‏
measured-unisons = ‏‮Unisons‬‏
measured-unisons-clean = ‏‮No‬‏ ‏‮beating‬‏ ‏‮heard‬‏
measured-unisons-beat = ‏‮Beating‬‏ ‏‮at‬‏ { $keys }
measured-held = ‏‮Pins‬‏ ‏‮hold‬‏
measured-held-all = ‏‮Every‬‏ ‏‮key‬‏ ‏‮stayed‬‏ ‏‮where‬‏ ‏‮you‬‏ ‏‮left‬‏ ‏‮it‬‏
measured-held-not = ‏‮Moved‬‏ ‏‮more‬‏ ‏‮than‬‏ { $cents } ‏‮cents‬‏ ‏‮after‬‏ ‏‮you‬‏ ‏‮left‬‏ ‏‮them‬‏: { $keys }
measured-slow = ‏‮Took‬‏ ‏‮long‬‏
measured-slow-are = { $keys }
money = { $sign }{ $amount }
money-below = −{ $money }
invoice-tuning = ‏‮Piano‬‏ ‏‮tuning‬‏
invoice-number = ‏‮Invoice‬‏ { $number }
invoice-not-sent = ‏‮Not‬‏ ‏‮sent‬‏
invoice-open = ‏‮Not‬‏ ‏‮paid‬‏ ‏‮yet‬‏
invoice-due = ‏‮Due‬‏ { $date }
invoice-late = ‏‮Late‬‏ ‏‮since‬‏ { $date }
invoice-part-paid = { $money } ‏‮paid‬‏. ‏‮The‬‏ ‏‮rest‬‏ ‏‮is‬‏ ‏‮due‬‏ { $date }.
invoice-part-paid-no-date = { $money } ‏‮paid‬‏
invoice-part-paid-late = { $money } ‏‮paid‬‏. ‏‮The‬‏ ‏‮rest‬‏ ‏‮is‬‏ ‏‮late‬‏ ‏‮since‬‏ { $date }.
invoice-paid = ‏‮Paid‬‏
invoice-paid-on = ‏‮Paid‬‏ { $date }
invoice-some-back = ‏‮Paid‬‏, ‏‮and‬‏ { $money } ‏‮given‬‏ ‏‮back‬‏
invoice-all-back = ‏‮Paid‬‏, ‏‮and‬‏ ‏‮all‬‏ ‏‮of‬‏ ‏‮it‬‏ ‏‮given‬‏ ‏‮back‬‏
invoice-cancelled = ‏‮Cancelled‬‏ { $date }
invoice-line-empty = ‏‮Something‬‏ ‏‮without‬‏ ‏‮a‬‏ ‏‮name‬‏
invoice-line = ‏‮On‬‏ ‏‮the‬‏ ‏‮invoice‬‏
estimate-line = ‏‮On‬‏ ‏‮the‬‏ ‏‮estimate‬‏
invoice-add-own = ‏‮Something‬‏ ‏‮else‬‏
invoice-discount = ‏‮Discount‬‏
line-times = { $n } × { $money }
invoice-send = ‏‮Send‬‏
invoice-send-again = ‏‮Send‬‏ ‏‮again‬‏
invoice-send-receipt = ‏‮Send‬‏ ‏‮receipt‬‏
invoice-page = ‏‮Page‬‏ { $n } ‏‮of‬‏ { $all }. ‏‮Tap‬‏ ‏‮it‬‏ ‏‮to‬‏ ‏‮turn‬‏.
paid-how =
    { $how ->
        [cash] ‏‮Cash‬‏
        [venmo] ‏‮Venmo‬‏
        [check] ‏‮Check‬‏
        [card] ‏‮Card‬‏
        [transfer] ‏‮Bank‬‏ ‏‮transfer‬‏
        [none] ‏‮Not‬‏ ‏‮noted‬‏
       *[other] ‏‮Another‬‏ ‏‮way‬‏
    }
payments =
    { $n ->
        [one] { $n } ‏‮payment‬‏
       *[other] { $n } ‏‮payments‬‏
    }
pay-work = ‏‮Piano‬‏ ‏‮work‬‏
pay-with-tip = { $money } ‏‮and‬‏ ‏‮a‬‏ ‏‮tip‬‏ ‏‮of‬‏ { $tip }
pay-with-tax = { $money } ‏‮of‬‏ ‏‮it‬‏ ‏‮is‬‏ ‏‮tax‬‏
pay-rest = { $money } ‏‮is‬‏ ‏‮still‬‏ ‏‮to‬‏ ‏‮pay‬‏ ‏‮after‬‏ ‏‮this‬‏.
pay-too-much = ‏‮That‬‏ ‏‮is‬‏ { $money } ‏‮more‬‏ ‏‮than‬‏ ‏‮is‬‏ ‏‮left‬‏.
tip-none = ‏‮No‬‏ ‏‮tip‬‏
tip-own = ‏‮Other‬‏
tips-off = ‏‮Don't‬‏ ‏‮ask‬‏
tips-on = ‏‮Tips‬‏
cash-exact = ‏‮Exact‬‏
cash-change = ‏‮Give‬‏ ‏‮back‬‏ { $money }
venmo-to = ‏‮Venmo‬‏ @{ $name }, { $money }
venmo-scan = ‏‮Point‬‏ ‏‮your‬‏ ‏‮phone's‬‏ ‏‮camera‬‏ ‏‮here‬‏, ‏‮or‬‏ ‏‮tap‬‏. ‏‮Venmo‬‏ ‏‮opens‬‏ ‏‮with‬‏ ‏‮the‬‏ ‏‮amount‬‏ ‏‮filled‬‏ ‏‮in‬‏.
venmo-mark = ‏‮Please‬‏ ‏‮mark‬‏ ‏‮it‬‏ ‏‮as‬‏ ‏‮a‬‏ ‏‮purchase‬‏ ‏‮in‬‏ ‏‮Venmo‬‏.
venmo-pay = ‏‮Pay‬‏ ‏‮with‬‏ ‏‮Venmo‬‏:
venmo-pay-marked = ‏‮Pay‬‏ ‏‮with‬‏ ‏‮Venmo‬‏, ‏‮and‬‏ ‏‮please‬‏ ‏‮mark‬‏ ‏‮it‬‏ ‏‮as‬‏ ‏‮a‬‏ ‏‮purchase‬‏ ‏‮there‬‏:
pay-mark = ‏‮Mark‬‏ { $money } ‏‮as‬‏ ‏‮paid‬‏
pay-marked = { $how }, { $money }
pay-all-paid = ‏‮Everything‬‏ ‏‮on‬‏ ‏‮this‬‏ ‏‮invoice‬‏ ‏‮is‬‏ ‏‮paid‬‏.
given-back = ‏‮Given‬‏ ‏‮back‬‏, { $how }
with-tip = ‏‮tip‬‏ ‏‮of‬‏ { $money }
payment-in = ‏‮Payment‬‏
payment-back = ‏‮Money‬‏ ‏‮given‬‏ ‏‮back‬‏
refund-most = ‏‮At‬‏ ‏‮most‬‏ { $money }.
refund-mark = ‏‮Mark‬‏ { $money } ‏‮as‬‏ ‏‮given‬‏ ‏‮back‬‏
letter-hello = ‏‮Hello‬‏
letter-hello-name = ‏‮Hello‬‏ { $name }
invoice-letter = { $hello }, ‏‮here‬‏ ‏‮is‬‏ ‏‮invoice‬‏ { $number } ‏‮for‬‏ { $money }, ‏‮due‬‏ ‏‮on‬‏ { $date }. ‏‮Thank‬‏ ‏‮you‬‏!
invoice-letter-no-date = { $hello }, ‏‮here‬‏ ‏‮is‬‏ ‏‮invoice‬‏ { $number } ‏‮for‬‏ { $money }. ‏‮Thank‬‏ ‏‮you‬‏!
receipt-letter = { $hello }, ‏‮here‬‏ ‏‮is‬‏ ‏‮your‬‏ ‏‮receipt‬‏ ‏‮for‬‏ ‏‮invoice‬‏ { $number }, { $money } ‏‮paid‬‏. ‏‮Thank‬‏ ‏‮you‬‏!
invoice-subject = ‏‮Invoice‬‏ { $number } ‏‮from‬‏ { $shop }
nudge-letter = { $hello }, ‏‮a‬‏ ‏‮short‬‏ ‏‮reminder‬‏ ‏‮that‬‏ ‏‮invoice‬‏ { $number } ‏‮for‬‏ { $money } ‏‮is‬‏ ‏‮due‬‏ ‏‮on‬‏ { $date }.
nudge-letter-late = { $hello }, ‏‮a‬‏ ‏‮short‬‏ ‏‮reminder‬‏ ‏‮that‬‏ ‏‮invoice‬‏ { $number } ‏‮for‬‏ { $money } ‏‮was‬‏ ‏‮due‬‏ ‏‮on‬‏ { $date }.
nudge-letter-no-date = { $hello }, ‏‮a‬‏ ‏‮short‬‏ ‏‮reminder‬‏ ‏‮that‬‏ ‏‮invoice‬‏ { $number } ‏‮for‬‏ { $money } ‏‮is‬‏ ‏‮still‬‏ ‏‮open‬‏.
nudge-asked = { $standing }. ‏‮You‬‏ ‏‮wrote‬‏ ‏‮on‬‏ { $asked }.
terms-at-once = ‏‮At‬‏ ‏‮once‬‏
terms-days =
    { $n ->
        [one] { $n } ‏‮day‬‏
       *[other] { $n } ‏‮days‬‏
    }
earnings-year = { $year }
earnings-of-which-late = { $money } ‏‮late‬‏
earnings-none-open = ‏‮Everything‬‏ ‏‮is‬‏ ‏‮paid‬‏
earnings-none-here = ‏‮None‬‏
earnings-none-found = ‏‮Nothing‬‏ ‏‮found‬‏
money-reminder = ‏‮Not‬‏ ‏‮paid‬‏ ‏‮yet‬‏
price-usual-badge = ‏‮Tuning‬‏
report-period =
    { $period ->
        [month] ‏‮This‬‏ ‏‮month‬‏
        [lastMonth] ‏‮Last‬‏ ‏‮month‬‏
        [quarter] ‏‮This‬‏ ‏‮quarter‬‏
        [year] ‏‮This‬‏ ‏‮year‬‏
        [lastYear] ‏‮Last‬‏ ‏‮year‬‏
       *[all] ‏‮All‬‏ ‏‮of‬‏ ‏‮it‬‏
    }
report-month = { $month } { $year }
report-before =
    { $period ->
        [month] { $money } ‏‮the‬‏ ‏‮month‬‏ ‏‮before‬‏
        [quarter] { $money } ‏‮the‬‏ ‏‮quarter‬‏ ‏‮before‬‏
       *[year] { $money } ‏‮the‬‏ ‏‮year‬‏ ‏‮before‬‏
    }
report-before-so-far =
    { $period ->
        [month] { $money } ‏‮by‬‏ ‏‮this‬‏ ‏‮day‬‏ ‏‮a‬‏ ‏‮month‬‏ ‏‮before‬‏
        [quarter] { $money } ‏‮by‬‏ ‏‮this‬‏ ‏‮day‬‏ ‏‮a‬‏ ‏‮quarter‬‏ ‏‮before‬‏
       *[year] { $money } ‏‮by‬‏ ‏‮this‬‏ ‏‮day‬‏ ‏‮a‬‏ ‏‮year‬‏ ‏‮before‬‏
    }
report-work = ‏‮Work‬‏
report-tips = ‏‮Tips‬‏
report-fees = ‏‮Fees‬‏
report-kept = ‏‮Left‬‏ ‏‮after‬‏ ‏‮fees‬‏
report-tax = ‏‮Tax‬‏ ‏‮in‬‏ ‏‮it‬‏
report-count = { $n } ×
report-invoiced = { $money } ‏‮before‬‏ ‏‮tax‬‏, ‏‮paid‬‏ ‏‮or‬‏ ‏‮not‬‏.
earnings-owed = { $money } ‏‮unpaid‬‏
invoice-word = ‏‮Invoice‬‏
receipt-word = ‏‮Receipt‬‏
invoice-word-cancelled = ‏‮Cancelled‬‏
invoice-fact-number = ‏‮Number‬‏
invoice-fact-date = ‏‮Date‬‏
invoice-fact-due = ‏‮Pay‬‏ ‏‮by‬‏
invoice-to = ‏‮For‬‏
invoice-piano = ‏‮Piano‬‏
invoice-serial = ‏‮Serial‬‏ ‏‮number‬‏ { $serial }
invoice-what = ‏‮What‬‏
invoice-amount = ‏‮Amount‬‏
invoice-before-tax = ‏‮Before‬‏ ‏‮tax‬‏
invoice-tax = ‏‮Tax‬‏, { $rate }
invoice-total = ‏‮Total‬‏
invoice-paid-so-far = ‏‮Paid‬‏
invoice-left = ‏‮Still‬‏ ‏‮to‬‏ ‏‮pay‬‏
invoice-too-much = ‏‮Paid‬‏ ‏‮too‬‏ ‏‮much‬‏
invoice-given-back = ‏‮Given‬‏ ‏‮back‬‏
tip-received = ‏‮Tip‬‏, ‏‮thank‬‏ ‏‮you‬‏
invoice-how-to-pay = ‏‮How‬‏ ‏‮to‬‏ ‏‮pay‬‏
invoice-note = ‏‮Note‬‏
invoice-file = ‏‮Invoice‬‏ { $number } { $client }
estimate-number = ‏‮Estimate‬‏ { $number }
estimate-add = ‏‮Add‬‏ ‏‮to‬‏ ‏‮the‬‏ ‏‮estimate‬‏
estimate-until = ‏‮Good‬‏ ‏‮until‬‏ { $date }
estimate-waiting = ‏‮Waiting‬‏ ‏‮for‬‏ ‏‮an‬‏ ‏‮answer‬‏
estimate-over = ‏‮No‬‏ ‏‮answer‬‏ ‏‮by‬‏ { $date }
estimate-accepted = ‏‮Accepted‬‏ { $date }
estimate-declined = ‏‮Declined‬‏ { $date }
estimates-open =
    { $n ->
        [one] { $n } ‏‮open‬‏
       *[other] { $n } ‏‮open‬‏
    }
estimate-word = ‏‮Estimate‬‏
estimate-fact-until = ‏‮Good‬‏ ‏‮until‬‏
estimate-file = ‏‮Estimate‬‏ { $number } { $client }
estimate-subject = ‏‮Estimate‬‏ { $number } ‏‮from‬‏ { $shop }
estimate-letter = { $hello }, ‏‮here‬‏ ‏‮is‬‏ ‏‮the‬‏ ‏‮estimate‬‏ ‏‮for‬‏ { $money }, ‏‮good‬‏ ‏‮until‬‏ { $date }. ‏‮Write‬‏ ‏‮back‬‏ ‏‮if‬‏ ‏‮you'd‬‏ ‏‮like‬‏ ‏‮me‬‏ ‏‮to‬‏ ‏‮go‬‏ ‏‮ahead‬‏.
estimate-letter-no-date = { $hello }, ‏‮here‬‏ ‏‮is‬‏ ‏‮the‬‏ ‏‮estimate‬‏ ‏‮for‬‏ { $money }. ‏‮Write‬‏ ‏‮back‬‏ ‏‮if‬‏ ‏‮you'd‬‏ ‏‮like‬‏ ‏‮me‬‏ ‏‮to‬‏ ‏‮go‬‏ ‏‮ahead‬‏.
did-estimate = ‏‮Sent‬‏ ‏‮an‬‏ ‏‮estimate‬‏ ‏‮to‬‏ { $client }
did-estimate-accepted = { $client } ‏‮accepted‬‏ ‏‮an‬‏ ‏‮estimate‬‏
did-estimate-declined = { $client } ‏‮declined‬‏ ‏‮an‬‏ ‏‮estimate‬‏
repeat-name = ‏‮Repeating‬‏ ‏‮invoice‬‏
repeat-this = ‏‮Repeat‬‏ ‏‮this‬‏ ‏‮invoice‬‏
repeat-open = ‏‮Open‬‏ ‏‮the‬‏ ‏‮repeating‬‏ ‏‮invoice‬‏
repeat-every =
    { $every ->
        [w1] ‏‮Every‬‏ ‏‮week‬‏
        [w2] ‏‮Every‬‏ 2 ‏‮weeks‬‏
        [m1] ‏‮Every‬‏ ‏‮month‬‏
        [m2] ‏‮Every‬‏ 2 ‏‮months‬‏
        [m3] ‏‮Every‬‏ 3 ‏‮months‬‏
        [m6] ‏‮Every‬‏ 6 ‏‮months‬‏
       *[m12] ‏‮Every‬‏ ‏‮year‬‏
    }
repeat-line = { $every }. { $standing }
repeat-next = ‏‮Next‬‏ ‏‮on‬‏ { $date }
repeat-ready = ‏‮Ready‬‏ ‏‮since‬‏ { $date }
repeat-stopped = ‏‮Stopped‬‏ { $date }
repeat-over = ‏‮Ended‬‏ { $date }
repeat-reminder = ‏‮Invoices‬‏ ‏‮ready‬‏ ‏‮to‬‏ ‏‮send‬‏
payplan-title = ‏‮Payment‬‏ ‏‮plan‬‏
payplan-whole = ‏‮All‬‏ ‏‮at‬‏ ‏‮once‬‏
payplan-deposit = ‏‮Deposit‬‏ ‏‮and‬‏ ‏‮rest‬‏
payplan-in-parts =
    { $n ->
        [one] { $n } ‏‮part‬‏
       *[other] { $n } ‏‮parts‬‏
    }
payplan-deposit-name = ‏‮Deposit‬‏
payplan-rest = ‏‮The‬‏ ‏‮rest‬‏
payplan-accepted = ‏‮When‬‏ ‏‮accepted‬‏
payplan-after =
    { $n ->
        [one] { $n } ‏‮day‬‏ ‏‮after‬‏ ‏‮accepting‬‏
       *[other] { $n } ‏‮days‬‏ ‏‮after‬‏ ‏‮accepting‬‏
    }
payplan-part = ‏‮Part‬‏ { $n } ‏‮of‬‏ { $all }
invoice-add = ‏‮Add‬‏ ‏‮to‬‏ ‏‮the‬‏ ‏‮invoice‬‏
invoice-next-part = ‏‮Next‬‏ { $money } ‏‮due‬‏ { $date }
invoice-next-part-late = { $money } ‏‮late‬‏ ‏‮since‬‏ { $date }
invoice-letter-parts = { $hello }, ‏‮here‬‏ ‏‮is‬‏ ‏‮invoice‬‏ { $number } ‏‮for‬‏ { $money }. ‏‮The‬‏ ‏‮next‬‏ ‏‮payment‬‏ ‏‮is‬‏ { $part }, ‏‮due‬‏ ‏‮on‬‏ { $date }. ‏‮Thank‬‏ ‏‮you‬‏!
invoice-letter-parts-now = { $hello }, ‏‮here‬‏ ‏‮is‬‏ ‏‮invoice‬‏ { $number } ‏‮for‬‏ { $money }. ‏‮The‬‏ ‏‮first‬‏ ‏‮payment‬‏ ‏‮of‬‏ { $part } ‏‮is‬‏ ‏‮due‬‏ ‏‮now‬‏. ‏‮Thank‬‏ ‏‮you‬‏!
nudge-letter-part = { $hello }, ‏‮a‬‏ ‏‮short‬‏ ‏‮reminder‬‏ ‏‮that‬‏ ‏‮the‬‏ ‏‮next‬‏ ‏‮payment‬‏ ‏‮for‬‏ ‏‮invoice‬‏ { $number }, { $money }, ‏‮is‬‏ ‏‮due‬‏ ‏‮on‬‏ { $date }.
nudge-letter-part-late = { $hello }, ‏‮a‬‏ ‏‮short‬‏ ‏‮reminder‬‏ ‏‮that‬‏ { $money } ‏‮for‬‏ ‏‮invoice‬‏ { $number } ‏‮was‬‏ ‏‮due‬‏ ‏‮on‬‏ { $date }.
csv-day = ‏‮Date‬‏
csv-invoice = ‏‮Invoice‬‏
csv-client = ‏‮Client‬‏
csv-how = ‏‮Paid‬‏ ‏‮by‬‏
csv-amount = ‏‮Amount‬‏
csv-tax = ‏‮Tax‬‏ ‏‮in‬‏ ‏‮it‬‏
csv-currency = ‏‮Currency‬‏
csv-tip = ‏‮Tip‬‏
csv-fee = ‏‮Fee‬‏
csv-what = ‏‮For‬‏
csv-note = ‏‮Note‬‏
csv-file = ‏‮Payments‬‏ ‏‮until‬‏ { $day }
csv-file-span = ‏‮Payments‬‏ { $first } ‏‮to‬‏ { $last }
due-line = { $piano }. ‏‮Tuned‬‏ { $date }.
due-letter = ‏‮Hello‬‏ { $name }, ‏‮your‬‏ ‏‮piano‬‏ ‏‮was‬‏ ‏‮last‬‏ ‏‮tuned‬‏ ‏‮on‬‏ { $date }, ‏‮so‬‏ ‏‮it's‬‏ ‏‮due‬‏ ‏‮again‬‏. ‏‮Would‬‏ ‏‮you‬‏ ‏‮like‬‏ ‏‮to‬‏ ‏‮set‬‏ ‏‮a‬‏ ‏‮time‬‏?
due-letter-no-date = ‏‮Hello‬‏ { $name }, ‏‮your‬‏ ‏‮piano‬‏ ‏‮is‬‏ ‏‮due‬‏ ‏‮for‬‏ ‏‮a‬‏ ‏‮tuning‬‏. ‏‮Would‬‏ ‏‮you‬‏ ‏‮like‬‏ ‏‮to‬‏ ‏‮set‬‏ ‏‮a‬‏ ‏‮time‬‏?
due-reminder = ‏‮Due‬‏ ‏‮for‬‏ ‏‮a‬‏ ‏‮tuning‬‏
due-subject = ‏‮Your‬‏ ‏‮piano‬‏ ‏‮is‬‏ ‏‮due‬‏ ‏‮for‬‏ ‏‮a‬‏ ‏‮tuning‬‏
due-send-text = ‏‮Send‬‏ ‏‮as‬‏ ‏‮a‬‏ ‏‮text‬‏
due-send-email = ‏‮Send‬‏ ‏‮as‬‏ ‏‮an‬‏ ‏‮email‬‏
due-asked = { $due } ‏‮You‬‏ ‏‮wrote‬‏ ‏‮on‬‏ { $asked }.
due-asked-badge = ‏‮Written‬‏ ‏‮to‬‏
due-not-later = ‏‮No‬‏
due-in-months =
    { $n ->
        [one] ‏‮In‬‏ ‏‮a‬‏ ‏‮month‬‏
       *[other] ‏‮In‬‏ { $n } ‏‮months‬‏
    }
activity-everything = ‏‮Activity‬‏
did-tune = ‏‮Tuned‬‏ { $piano }
did-visit = ‏‮Visited‬‏ { $piano }
did-self-check = ‏‮Self‬‏-‏‮check‬‏ ‏‮of‬‏ { $piano }
did-client-added = ‏‮Added‬‏ { $client }
did-client-changed = ‏‮Changed‬‏ { $client }'‏‮s‬‏ ‏‮details‬‏
did-client-deleted = ‏‮Deleted‬‏ ‏‮a‬‏ ‏‮client‬‏
did-piano-added = ‏‮Added‬‏ { $piano }
did-piano-filed = { $piano } ‏‮is‬‏ ‏‮now‬‏ { $client }'‏‮s‬‏
did-piano-changed = ‏‮Changed‬‏ ‏‮the‬‏ ‏‮details‬‏ ‏‮of‬‏ { $piano }
did-note = ‏‮Wrote‬‏ ‏‮service‬‏ ‏‮notes‬‏ ‏‮for‬‏ { $piano }
did-call = ‏‮Called‬‏ { $client }
did-write = ‏‮Wrote‬‏ ‏‮to‬‏ { $client }
did-remind = ‏‮Reminded‬‏ { $client } ‏‮of‬‏ ‏‮a‬‏ ‏‮tuning‬‏
did-put-off = ‏‮Put‬‏ ‏‮off‬‏ ‏‮the‬‏ ‏‮reminder‬‏ ‏‮for‬‏ { $piano }
did-invoice = ‏‮Sent‬‏ ‏‮an‬‏ ‏‮invoice‬‏ ‏‮to‬‏ { $client }
did-pay = { $client } ‏‮paid‬‏
did-cancel = ‏‮Cancelled‬‏ ‏‮an‬‏ ‏‮invoice‬‏ ‏‮to‬‏ { $client }
did-ask-to-pay = ‏‮Asked‬‏ { $client } ‏‮for‬‏ ‏‮a‬‏ ‏‮payment‬‏
did-give-back = ‏‮Gave‬‏ ‏‮money‬‏ ‏‮back‬‏ ‏‮to‬‏ { $client }
did-inspect = ‏‮Looked‬‏ ‏‮over‬‏ { $piano }
did-photo = ‏‮Took‬‏ ‏‮photos‬‏ ‏‮of‬‏ { $piano }
someone-deleted = ‏‮a‬‏ ‏‮deleted‬‏ ‏‮client‬‏
clients-count =
    { $n ->
        [one] { $n } ‏‮client‬‏
       *[other] { $n } ‏‮clients‬‏
    }
past-summary = { $visits } ‏‮for‬‏ { $clients }, { $money } ‏‮in‬‏ ‏‮all‬‏
past-summary-free = { $visits } ‏‮for‬‏ { $clients }
past-known =
    { $n ->
        [one] { $n } ‏‮of‬‏ ‏‮these‬‏ ‏‮clients‬‏ ‏‮is‬‏ ‏‮in‬‏ ‏‮the‬‏ ‏‮app‬‏ ‏‮already‬‏, ‏‮and‬‏ ‏‮the‬‏ ‏‮visits‬‏ ‏‮go‬‏ ‏‮there‬‏.
       *[other] { $n } ‏‮of‬‏ ‏‮these‬‏ ‏‮clients‬‏ ‏‮are‬‏ ‏‮in‬‏ ‏‮the‬‏ ‏‮app‬‏ ‏‮already‬‏, ‏‮and‬‏ ‏‮the‬‏ ‏‮visits‬‏ ‏‮go‬‏ ‏‮there‬‏.
    }
past-here =
    { $n ->
        [one] { $n } ‏‮visit‬‏ ‏‮is‬‏ ‏‮in‬‏ ‏‮the‬‏ ‏‮app‬‏ ‏‮already‬‏ ‏‮and‬‏ ‏‮isn't‬‏ ‏‮added‬‏ ‏‮again‬‏.
       *[other] { $n } ‏‮visits‬‏ ‏‮are‬‏ ‏‮in‬‏ ‏‮the‬‏ ‏‮app‬‏ ‏‮already‬‏ ‏‮and‬‏ ‏‮aren't‬‏ ‏‮added‬‏ ‏‮again‬‏.
    }
past-all-here = ‏‮All‬‏ ‏‮of‬‏ ‏‮these‬‏ ‏‮visits‬‏ ‏‮are‬‏ ‏‮in‬‏ ‏‮the‬‏ ‏‮app‬‏ ‏‮already‬‏.
past-left-out = ‏‮Left‬‏ ‏‮out‬‏: { $columns }.
past-here-badge = ‏‮Already‬‏ ‏‮here‬‏
past-line = { $date }. { $what }
past-line-number = ‏‮Line‬‏ { $n }
past-no-day = ‏‮No‬‏ ‏‮date‬‏
past-bad-day = “{ $text }” ‏‮isn't‬‏ ‏‮a‬‏ ‏‮date‬‏
past-future = { $date } ‏‮is‬‏ ‏‮still‬‏ ‏‮to‬‏ ‏‮come‬‏
past-no-client = ‏‮No‬‏ ‏‮client's‬‏ ‏‮name‬‏
past-bad-amount = “{ $text }” ‏‮isn't‬‏ ‏‮an‬‏ ‏‮amount‬‏
past-nothing = ‏‮No‬‏ ‏‮visits‬‏ ‏‮found‬‏. ‏‮The‬‏ ‏‮list‬‏ ‏‮needs‬‏ ‏‮a‬‏ ‏‮column‬‏ ‏‮with‬‏ ‏‮the‬‏ ‏‮date‬‏ ‏‮and‬‏ ‏‮one‬‏ ‏‮with‬‏ ‏‮the‬‏ ‏‮client's‬‏ ‏‮name‬‏.
past-not-text = ‏‮This‬‏ ‏‮app‬‏ ‏‮can't‬‏ ‏‮read‬‏ ‏‮that‬‏ ‏‮file‬‏. ‏‮Save‬‏ ‏‮it‬‏ ‏‮as‬‏ ‏‮CSV‬‏, ‏‮or‬‏ ‏‮copy‬‏ ‏‮the‬‏ ‏‮cells‬‏ ‏‮and‬‏ ‏‮paste‬‏ ‏‮them‬‏ ‏‮here‬‏.
past-add = ‏‮Add‬‏ { $visits }
past-done =
    { $n ->
        [one] { $n } ‏‮visit‬‏ ‏‮is‬‏ ‏‮in‬‏ ‏‮the‬‏ ‏‮app‬‏ ‏‮now‬‏.
       *[other] { $n } ‏‮visits‬‏ ‏‮are‬‏ ‏‮in‬‏ ‏‮the‬‏ ‏‮app‬‏ ‏‮now‬‏.
    }
past-ask-undo = ‏‮This‬‏ ‏‮takes‬‏ ‏‮out‬‏ { $visits }, ‏‮with‬‏ ‏‮the‬‏ ‏‮clients‬‏, ‏‮pianos‬‏, ‏‮invoices‬‏ ‏‮and‬‏ ‏‮payments‬‏ ‏‮that‬‏ ‏‮came‬‏ ‏‮with‬‏ ‏‮them‬‏. ‏‮Whatever‬‏ ‏‮you‬‏ ‏‮have‬‏ ‏‮worked‬‏ ‏‮on‬‏ ‏‮since‬‏ ‏‮stays‬‏.
past-undone = ‏‮It‬‏ ‏‮is‬‏ ‏‮all‬‏ ‏‮out‬‏ ‏‮again‬‏.
past-undone-but =
    { $n ->
        [one] ‏‮It‬‏ ‏‮is‬‏ ‏‮out‬‏ ‏‮again‬‏, ‏‮but‬‏ ‏‮for‬‏ { $n } ‏‮visit‬‏ ‏‮that‬‏ ‏‮you‬‏ ‏‮have‬‏ ‏‮worked‬‏ ‏‮on‬‏ ‏‮since‬‏.
       *[other] ‏‮It‬‏ ‏‮is‬‏ ‏‮out‬‏ ‏‮again‬‏, ‏‮but‬‏ ‏‮for‬‏ { $n } ‏‮visits‬‏ ‏‮that‬‏ ‏‮you‬‏ ‏‮have‬‏ ‏‮worked‬‏ ‏‮on‬‏ ‏‮since‬‏.
    }
did-bring-in = ‏‮Added‬‏ { $visits } ‏‮from‬‏ ‏‮a‬‏ ‏‮list‬‏
past-headings =
    { $column ->
        [day] ‏‮date‬‏, ‏‮day‬‏, ‏‮visited‬‏, ‏‮service‬‏ ‏‮date‬‏, ‏‮visit‬‏ ‏‮date‬‏
        [client] ‏‮customer‬‏, ‏‮client‬‏, ‏‮name‬‏, ‏‮customer‬‏ ‏‮name‬‏, ‏‮client‬‏ ‏‮name‬‏, ‏‮bill‬‏ ‏‮to‬‏
        [charge] ‏‮charge‬‏, ‏‮price‬‏, ‏‮amount‬‏, ‏‮fee‬‏, ‏‮total‬‏, ‏‮cost‬‏, ‏‮charged‬‏, ‏‮paid‬‏, ‏‮income‬‏
       *[note] ‏‮notes‬‏, ‏‮note‬‏, ‏‮comments‬‏, ‏‮comment‬‏, ‏‮description‬‏, ‏‮service‬‏, ‏‮work‬‏, ‏‮details‬‏, ‏‮memo‬‏
    }
past-paid-words = ‏‮payment‬‏, ‏‮paid‬‏, ‏‮pay‬‏
past-way-words =
    { $how ->
        [cash] ‏‮cash‬‏
        [venmo] ‏‮venmo‬‏
        [check] ‏‮check‬‏, ‏‮cheque‬‏
        [card] ‏‮card‬‏, ‏‮credit‬‏, ‏‮debit‬‏, ‏‮visa‬‏, ‏‮mastercard‬‏, ‏‮amex‬‏
       *[transfer] ‏‮transfer‬‏, ‏‮zelle‬‏, ‏‮ach‬‏, ‏‮wire‬‏
    }
past-tuning-words = ‏‮tun‬‏, ‏‮pitch‬‏ ‏‮raise‬‏
interval =
    { $interval ->
        [third] ‏‮Major‬‏ ‏‮third‬‏
        [sixth] ‏‮Major‬‏ ‏‮sixth‬‏
        [tenth] ‏‮Major‬‏ ‏‮tenth‬‏
        [seventeenth] ‏‮Major‬‏ ‏‮seventeenth‬‏
        [fourth] ‏‮Fourth‬‏
       *[fifth] ‏‮Fifth‬‏
    }
interval-inside =
    { $interval ->
        [third] ‏‮major‬‏ ‏‮third‬‏
        [sixth] ‏‮major‬‏ ‏‮sixth‬‏
        [tenth] ‏‮major‬‏ ‏‮tenth‬‏
        [seventeenth] ‏‮major‬‏ ‏‮seventeenth‬‏
        [fourth] ‏‮fourth‬‏
       *[fifth] ‏‮fifth‬‏
    }
check-target = ‏‮target‬‏ { $cents }
check-interval = { $lower } ‏‮with‬‏ { $upper }, { $beats }
check-interval-heard = { $lower } ‏‮with‬‏ { $upper }, { $beats }, ‏‮heard‬‏ { $heard }
check-interval-heard-none = { $lower } ‏‮with‬‏ { $upper }, { $beats }, ‏‮heard‬‏ ‏‮none‬‏
check-title = { interval } { $lower } ‏‮with‬‏ { $upper }
check-none = ‏‮No‬‏ ‏‮interval‬‏ ‏‮below‬‏ ‏‮this‬‏ ‏‮key‬‏
check-none-why = ‏‮Pick‬‏ ‏‮a‬‏ ‏‮higher‬‏ ‏‮key‬‏: ‏‮these‬‏ ‏‮checks‬‏ ‏‮need‬‏ ‏‮another‬‏ ‏‮key‬‏ ‏‮below‬‏ ‏‮it‬‏.
check-too-fast = ‏‮These‬‏ ‏‮beats‬‏ ‏‮are‬‏ ‏‮too‬‏ ‏‮fast‬‏ ‏‮to‬‏ ‏‮time‬‏. ‏‮Pick‬‏ ‏‮another‬‏ ‏‮interval‬‏.
check-strike = ‏‮Strike‬‏ { $lower } ‏‮and‬‏ { $upper } ‏‮together‬‏ ‏‮and‬‏ ‏‮let‬‏ ‏‮them‬‏ ‏‮ring‬‏ ‏‮for‬‏ 2 ‏‮seconds‬‏.
check-too-short = ‏‮That‬‏ ‏‮was‬‏ ‏‮too‬‏ ‏‮short‬‏ ‏‮to‬‏ ‏‮time‬‏. ‏‮Strike‬‏ { $lower } ‏‮and‬‏ { $upper } ‏‮again‬‏ ‏‮and‬‏ ‏‮let‬‏ ‏‮them‬‏ ‏‮ring‬‏.
check-heard-none = ‏‮none‬‏
check-right = ‏‮Right‬‏. ‏‮The‬‏ { interval-inside } ‏‮beats‬‏ ‏‮as‬‏ ‏‮this‬‏ ‏‮piano's‬‏ ‏‮curve‬‏ ‏‮asks‬‏.
check-too-slow = ‏‮Too‬‏ ‏‮slow‬‏ ‏‮to‬‏ ‏‮time‬‏, ‏‮and‬‏ ‏‮hardly‬‏ ‏‮any‬‏ ‏‮beat‬‏ ‏‮was‬‏ ‏‮expected‬‏: ‏‮the‬‏ { interval-inside } ‏‮is‬‏ ‏‮about‬‏ ‏‮right‬‏.
check-no-beat = ‏‮No‬‏ ‏‮clear‬‏ ‏‮beat‬‏, ‏‮though‬‏ { $beats } ‏‮was‬‏ ‏‮expected‬‏. ‏‮Strike‬‏ ‏‮both‬‏ ‏‮keys‬‏ ‏‮again‬‏, ‏‮equally‬‏ ‏‮loud‬‏.
check-off =
    { $much ->
        [little] ‏‮A‬‏ ‏‮little‬‏ { check-speed }
       *[much] ‏‮Too‬‏ { check-speed }
    }. ‏‮The‬‏ { interval-inside } ‏‮is‬‏ ‏‮about‬‏ { $cents } ‏‮cents‬‏ { check-width } ‏‮than‬‏ ‏‮this‬‏ ‏‮piano's‬‏ ‏‮curve‬‏.
check-speed =
    { $speed ->
        [fast] ‏‮fast‬‏
       *[slow] ‏‮slow‬‏
    }
check-width =
    { $width ->
        [wider] ‏‮wider‬‏
       *[narrower] ‏‮narrower‬‏
    }
check-verdict =
    { $verdict ->
        [right] ‏‮Right‬‏
        [fast] ‏‮Fast‬‏
        [slow] ‏‮Slow‬‏
       *[none] ‏‮No‬‏ ‏‮beat‬‏
    }
check-pair = { $lower } ‏‮with‬‏ { $upper }
check-saved-detail = { interval }, { $at }, { $heard } ‏‮heard‬‏, { $expected } ‏‮expected‬‏
check-rough = ‏‮Fewer‬‏ ‏‮than‬‏ ‏‮two‬‏ ‏‮beats‬‏ ‏‮fit‬‏ ‏‮in‬‏ ‏‮the‬‏ ‏‮ring‬‏, ‏‮so‬‏ ‏‮this‬‏ ‏‮is‬‏ ‏‮rough‬‏.
octave-type =
    { $kind ->
        [two-one] 2 ‏‮to‬‏ 1
        [four-two] 4 ‏‮to‬‏ 2
       *[six-three] 6 ‏‮to‬‏ 3
    }
octave-name = { $lower } ‏‮to‬‏ { $upper }
octave-heard = ‏‮Octave‬‏ { $lower } ‏‮with‬‏ { $upper }
octave-heard-why = ‏‮two‬‏ ‏‮keys‬‏ ‏‮struck‬‏ ‏‮together‬‏, ‏‮not‬‏ ‏‮logged‬‏ ‏‮as‬‏ ‏‮a‬‏ ‏‮strike‬‏
octave-width =
    { $width ->
        [pure] { $give }, ‏‮pure‬‏ 2 ‏‮to‬‏ 1
        [wide] { $give }, ‏‮wide‬‏ ‏‮of‬‏ ‏‮pure‬‏
       *[narrow] { $give }, ‏‮narrow‬‏ ‏‮of‬‏ ‏‮pure‬‏
    }
octave-unsure = ‏‮Not‬‏ ‏‮sure‬‏
octave-first-look = ‏‮First‬‏ ‏‮look‬‏
octave-settled = ‏‮Settled‬‏
octave-pure = ‏‮A‬‏ ‏‮pure‬‏ { octave-type } ‏‮octave‬‏
octave-nearest-wide = ‏‮Nearest‬‏ ‏‮to‬‏ ‏‮a‬‏ { octave-type } ‏‮octave‬‏, ‏‮wide‬‏ ‏‮by‬‏ { $beats }
octave-nearest-narrow = ‏‮Nearest‬‏ ‏‮to‬‏ ‏‮a‬‏ { octave-type } ‏‮octave‬‏, ‏‮narrow‬‏ ‏‮by‬‏ { $beats }
octave-verdict-right = { $nearest }, ‏‮just‬‏ ‏‮as‬‏ ‏‮this‬‏ ‏‮piano's‬‏ ‏‮curve‬‏ ‏‮asks‬‏.
octave-verdict = { $nearest }, { $cents } ‏‮cents‬‏ { check-width } ‏‮than‬‏ ‏‮this‬‏ ‏‮piano's‬‏ ‏‮curve‬‏ ‏‮asks‬‏.
octave-pair = { octave-pair-lower } ‏‮of‬‏ { $lower } ‏‮with‬‏ { octave-pair-upper } ‏‮of‬‏ { $upper }
octave-pair-lower =
    { NUMBER($a, type: "ordinal") ->
        [one] { $a }‏‮st‬‏
        [two] { $a }‏‮nd‬‏
        [few] { $a }‏‮rd‬‏
       *[other] { $a }‏‮th‬‏
    }
octave-pair-upper =
    { NUMBER($b, type: "ordinal") ->
        [one] { $b }‏‮st‬‏
        [two] { $b }‏‮nd‬‏
        [few] { $b }‏‮rd‬‏
       *[other] { $b }‏‮th‬‏
    }
octave-pair-off = { $cents } ‏‮c‬‏, { $beats }
octave-pair-nearest = ‏‮Nearest‬‏
octave-guide-width = ‏‮Width‬‏
    .about = ‏‮How‬‏ ‏‮many‬‏ ‏‮cents‬‏ ‏‮wide‬‏ ‏‮or‬‏ ‏‮narrow‬‏ ‏‮it‬‏ ‏‮is‬‏, ‏‮and‬‏ ‏‮whether‬‏ ‏‮this‬‏ ‏‮piano's‬‏ ‏‮curve‬‏ ‏‮asks‬‏ ‏‮for‬‏ ‏‮more‬‏ ‏‮or‬‏ ‏‮less‬‏
octave-guide-type = ‏‮Matching‬‏ ‏‮partials‬‏
    .about = ‏‮Which‬‏ ‏‮kind‬‏ ‏‮of‬‏ ‏‮octave‬‏ ‏‮it‬‏ ‏‮is‬‏ ‏‮nearest‬‏ ‏‮to‬‏, ‏‮such‬‏ ‏‮as‬‏ 2 ‏‮to‬‏ 1 ‏‮or‬‏ 4 ‏‮to‬‏ 2
octave-guide-beats = ‏‮Beats‬‏
    .about = ‏‮How‬‏ ‏‮fast‬‏ ‏‮the‬‏ ‏‮two‬‏ ‏‮keys‬‏ ‏‮beat‬‏ ‏‮against‬‏ ‏‮each‬‏ ‏‮other‬‏, ‏‮as‬‏ ‏‮a‬‏ ‏‮number‬‏ ‏‮and‬‏ ‏‮as‬‏ ‏‮a‬‏ ‏‮wave‬‏
client-tuned = ‏‮Tuned‬‏ { $date }
client-heard = ‏‮Heard‬‏ { $date }
client-visit-check = { $date }, ‏‮self‬‏-‏‮check‬‏
client-visit-now = { $date }, ‏‮this‬‏ ‏‮visit‬‏
client-average = ‏‮Average‬‏ ‏‮distance‬‏ ‏‮from‬‏ ‏‮the‬‏ ‏‮curve‬‏
client-average-before = ‏‮before‬‏ ‏‮tuning‬‏
client-average-was = ‏‮was‬‏ { $cents }
client-within = ‏‮keys‬‏ ‏‮within‬‏ { $cents } ‏‮cents‬‏
client-within-was = ‏‮keys‬‏ ‏‮within‬‏ { $cents } ‏‮cents‬‏, ‏‮was‬‏ { $before }
client-clean = ‏‮keys‬‏ ‏‮with‬‏ ‏‮a‬‏ ‏‮clean‬‏ ‏‮unison‬‏
client-clean-was = ‏‮keys‬‏ ‏‮with‬‏ ‏‮a‬‏ ‏‮clean‬‏ ‏‮unison‬‏, ‏‮was‬‏ { $before }
client-stop = ‏‮Stop‬‏
client-play-all = ‏‮Play‬‏ ‏‮all‬‏
client-tap = ‏‮Tap‬‏ ‏‮a‬‏ ‏‮key‬‏ ‏‮to‬‏ ‏‮hear‬‏ ‏‮it‬‏
client-key-both = { $key }: { $before } ‏‮before‬‏, { $after } ‏‮after‬‏
client-key-before = { $key }: { $before } ‏‮before‬‏
client-key-after = { $key }: { $after } ‏‮after‬‏
client-key-none = { $key } ‏‮wasn't‬‏ ‏‮recorded‬‏
self-check-title = ‏‮Piano‬‏ ‏‮self‬‏-‏‮check‬‏
self-check-press = ‏‮Press‬‏ ‏‮this‬‏ ‏‮key‬‏ ‏‮firmly‬‏ ‏‮once‬‏ ‏‮and‬‏ ‏‮let‬‏ ‏‮it‬‏ ‏‮ring‬‏.
self-check-skipped = ‏‮Skipped‬‏. ‏‮Press‬‏ ‏‮this‬‏ ‏‮key‬‏ ‏‮firmly‬‏ ‏‮once‬‏ ‏‮and‬‏ ‏‮let‬‏ ‏‮it‬‏ ‏‮ring‬‏.
self-check-all = ‏‮Thank‬‏ ‏‮you‬‏, ‏‮that's‬‏ ‏‮all‬‏ ‏‮the‬‏ ‏‮keys‬‏.
self-check-other-key = ‏‮That‬‏ ‏‮sounded‬‏ ‏‮like‬‏ { $heard }. ‏‮Press‬‏ ‏‮the‬‏ ‏‮lit‬‏ ‏‮key‬‏, { $wanted }.
self-check-not-clear = ‏‮That‬‏ ‏‮wasn't‬‏ ‏‮clear‬‏. ‏‮Press‬‏ ‏‮the‬‏ ‏‮lit‬‏ ‏‮key‬‏ ‏‮once‬‏, ‏‮firmly‬‏, ‏‮and‬‏ ‏‮let‬‏ ‏‮it‬‏ ‏‮ring‬‏.
self-check-again = ‏‮Heard‬‏ ‏‮it‬‏, ‏‮but‬‏ ‏‮not‬‏ ‏‮clearly‬‏ ‏‮enough‬‏. ‏‮Press‬‏ ‏‮it‬‏ ‏‮again‬‏ ‏‮and‬‏ ‏‮let‬‏ ‏‮it‬‏ ‏‮ring‬‏.
self-check-got = ‏‮Got‬‏ { $key }. ‏‮Now‬‏ ‏‮the‬‏ ‏‮next‬‏ ‏‮lit‬‏ ‏‮key‬‏.
self-check-listen = ‏‮Tap‬‏ ‏‮Listen‬‏, ‏‮then‬‏ ‏‮press‬‏ ‏‮the‬‏ ‏‮lit‬‏ ‏‮key‬‏.
self-check-progress = ‏‮Key‬‏ { $n } ‏‮of‬‏ { $of }
self-check-where =
    { $key ->
        [c1] ‏‮The‬‏ ‏‮C‬‏ ‏‮three‬‏ ‏‮octaves‬‏ ‏‮below‬‏ ‏‮middle‬‏ ‏‮C‬‏
        [c2] ‏‮The‬‏ ‏‮C‬‏ ‏‮two‬‏ ‏‮octaves‬‏ ‏‮below‬‏ ‏‮middle‬‏ ‏‮C‬‏
        [c3] ‏‮The‬‏ ‏‮C‬‏ ‏‮below‬‏ ‏‮middle‬‏ ‏‮C‬‏
        [a3] ‏‮The‬‏ ‏‮A‬‏ ‏‮just‬‏ ‏‮below‬‏ ‏‮middle‬‏ ‏‮C‬‏
        [c4] ‏‮Middle‬‏ ‏‮C‬‏
        [a4] ‏‮The‬‏ ‏‮A‬‏ ‏‮just‬‏ ‏‮above‬‏ ‏‮middle‬‏ ‏‮C‬‏
        [c5] ‏‮The‬‏ ‏‮C‬‏ ‏‮above‬‏ ‏‮middle‬‏ ‏‮C‬‏
        [c6] ‏‮The‬‏ ‏‮C‬‏ ‏‮two‬‏ ‏‮octaves‬‏ ‏‮above‬‏ ‏‮middle‬‏ ‏‮C‬‏
       *[c7] ‏‮The‬‏ ‏‮C‬‏ ‏‮three‬‏ ‏‮octaves‬‏ ‏‮above‬‏ ‏‮middle‬‏ ‏‮C‬‏
    }
self-check-result = ‏‮Thank‬‏ ‏‮you‬‏. { $near } ‏‮of‬‏ { $of } ‏‮keys‬‏ ‏‮are‬‏ ‏‮within‬‏ { $cents } ‏‮cents‬‏.
self-check-none-moved = ‏‮No‬‏ ‏‮key‬‏ ‏‮moved‬‏ ‏‮since‬‏ ‏‮the‬‏ ‏‮last‬‏ ‏‮tuning‬‏.
self-check-moved = ‏‮Moved‬‏ ‏‮since‬‏ ‏‮the‬‏ ‏‮last‬‏ ‏‮tuning‬‏: { $keys }.
self-check-off = ‏‮from‬‏ ‏‮its‬‏ ‏‮target‬‏
self-check-off-moved = ‏‮from‬‏ ‏‮its‬‏ ‏‮target‬‏, { $cents } ‏‮since‬‏ ‏‮the‬‏ ‏‮last‬‏ ‏‮tuning‬‏
self-check-moved-badge = ‏‮Moved‬‏
self-check-opened = ‏‮Your‬‏ ‏‮client's‬‏ ‏‮self‬‏-‏‮check‬‏ ‏‮from‬‏ { $day }: { $near } ‏‮of‬‏ { $of } ‏‮keys‬‏ ‏‮are‬‏ ‏‮within‬‏ { $cents } ‏‮cents‬‏.
self-check-here-already = ‏‮That‬‏ ‏‮self‬‏-‏‮check‬‏ ‏‮is‬‏ ‏‮here‬‏ ‏‮already‬‏.
self-check-no-file = ‏‮That‬‏ ‏‮file‬‏ ‏‮isn't‬‏ ‏‮a‬‏ ‏‮self‬‏-‏‮check‬‏. ‏‮Ask‬‏ ‏‮for‬‏ ‏‮the‬‏ ‏‮one‬‏ ‏‮the‬‏ ‏‮app‬‏ ‏‮makes‬‏ ‏‮when‬‏ ‏‮the‬‏ ‏‮last‬‏ ‏‮key‬‏ ‏‮is‬‏ ‏‮done‬‏.
drawing-flat = ‏‮flat‬‏
drawing-sharp = ‏‮sharp‬‏
drawing-now = ‏‮now‬‏
drawing-seconds-ago = { $seconds } ‏‮s‬‏ ‏‮ago‬‏
drawing-quiet = ‏‮quiet‬‏
drawing-good = ‏‮good‬‏
drawing-loud = ‏‮too‬‏ ‏‮loud‬‏
drawing-wound = ‏‮wound‬‏
drawing-plain = ‏‮plain‬‏
drawing-curve = ‏‮curve‬‏
drawing-expected = ‏‮expected‬‏
drawing-twice-as-fast = 2× ‏‮fast‬‏
drawing-half-as-fast = ½ ‏‮as‬‏ ‏‮fast‬‏
drawing-no-beats = 0/‏‮s‬‏
drawing-milliseconds = { $ms } ‏‮ms‬‏
drawing-thousands = { $k }‏‮k‬‏
drawing-trace-empty = ‏‮Each‬‏ ‏‮strike‬‏ ‏‮lands‬‏ ‏‮here‬‏, ‏‮and‬‏ ‏‮the‬‏ ‏‮line‬‏ ‏‮follows‬‏ ‏‮the‬‏ ‏‮pin‬‏
drawing-beats-empty = ‏‮Strike‬‏ ‏‮a‬‏ ‏‮key‬‏ ‏‮to‬‏ ‏‮see‬‏ ‏‮its‬‏ ‏‮strings‬‏ ‏‮beat‬‏
drawing-beats-empty-key = ‏‮Strike‬‏ ‏‮the‬‏ ‏‮key‬‏ ‏‮again‬‏ ‏‮to‬‏ ‏‮see‬‏ ‏‮its‬‏ ‏‮beats‬‏
drawing-time-empty = ‏‮The‬‏ ‏‮time‬‏ ‏‮each‬‏ ‏‮key‬‏ ‏‮takes‬‏ ‏‮shows‬‏ ‏‮up‬‏ ‏‮here‬‏ ‏‮as‬‏ ‏‮you‬‏ ‏‮tune‬‏
drawing-earnings-empty = ‏‮Payments‬‏ ‏‮show‬‏ ‏‮up‬‏ ‏‮here‬‏, ‏‮month‬‏ ‏‮by‬‏ ‏‮month‬‏
drawing-checks-empty = ‏‮No‬‏ ‏‮checks‬‏ ‏‮yet‬‏
drawing-client-empty = ‏‮No‬‏ ‏‮strikes‬‏ ‏‮in‬‏ ‏‮this‬‏ ‏‮visit‬‏
drawing-last-empty = ‏‮Sweep‬‏ ‏‮the‬‏ ‏‮piano‬‏ ‏‮before‬‏ ‏‮you‬‏ ‏‮tune‬‏ ‏‮it‬‏
drawing-spectrum-empty = ‏‮No‬‏ ‏‮sound‬‏ ‏‮yet‬‏
drawing-partials-empty = ‏‮The‬‏ ‏‮partials‬‏ ‏‮of‬‏ ‏‮a‬‏ ‏‮strike‬‏ ‏‮show‬‏ ‏‮here‬‏
drawing-partials-none = ‏‮No‬‏ ‏‮partials‬‏ ‏‮were‬‏ ‏‮read‬‏
language-name = Test: right to left
key-names = german
syllable-c = Do
syllable-d = Re
syllable-e = Mi
syllable-f = Fa
syllable-g = Sol
syllable-a = La
syllable-b = Si
syllable-middle-octave = 4
key-names-auto = ‏‮Follow‬‏ ‏‮the‬‏ ‏‮language‬‏
key-names-row = { $c } { $d } { $e } { $f } { $g } { $a } { $b }
language-auto = ‏‮Follow‬‏ ‏‮the‬‏ ‏‮device‬‏
curve-blend = ‏‮Octave‬‏ ‏‮blend‬‏
    .inside = ‏‮octave‬‏ ‏‮blend‬‏
    .about = ‏‮Works‬‏ ‏‮outward‬‏ ‏‮from‬‏ { KEY("A4") } ‏‮in‬‏ ‏‮octaves‬‏: 6:3 ‏‮and‬‏ ‏‮wider‬‏ ‏‮in‬‏ ‏‮the‬‏ ‏‮bass‬‏, 4:2 ‏‮in‬‏ ‏‮the‬‏ ‏‮middle‬‏, ‏‮easing‬‏ ‏‮to‬‏ 2:1 ‏‮at‬‏ ‏‮the‬‏ ‏‮top‬‏.
curve-interval-weighted = ‏‮Many‬‏ ‏‮intervals‬‏ ‏‮at‬‏ ‏‮once‬‏
    .inside = ‏‮many‬‏ ‏‮intervals‬‏ ‏‮at‬‏ ‏‮once‬‏
    .about = ‏‮Finds‬‏ ‏‮the‬‏ ‏‮best‬‏ ‏‮compromise‬‏ ‏‮between‬‏ ‏‮octaves‬‏, ‏‮twelfths‬‏, ‏‮double‬‏ ‏‮octaves‬‏, ‏‮fifths‬‏ ‏‮and‬‏ ‏‮fourths‬‏ ‏‮over‬‏ ‏‮the‬‏ ‏‮whole‬‏ ‏‮piano‬‏ ‏‮at‬‏ ‏‮once‬‏.
curve-pure-twelfths = ‏‮Pure‬‏ ‏‮twelfths‬‏
    .inside = ‏‮pure‬‏ ‏‮twelfths‬‏
    .about = ‏‮Makes‬‏ ‏‮every‬‏ ‏‮octave‬‏ ‏‮and‬‏ ‏‮a‬‏ ‏‮fifth‬‏ ‏‮still‬‏. ‏‮Octaves‬‏ ‏‮come‬‏ ‏‮out‬‏ ‏‮slightly‬‏ ‏‮wide‬‏ ‏‮and‬‏ ‏‮the‬‏ ‏‮piano‬‏ ‏‮sounds‬‏ ‏‮open‬‏.
curve-register-mix = ‏‮A‬‏ ‏‮mix‬‏ ‏‮for‬‏ ‏‮each‬‏ ‏‮register‬‏
    .inside = ‏‮A‬‏ ‏‮mix‬‏ ‏‮for‬‏ ‏‮each‬‏ ‏‮register‬‏
    .about = ‏‮Sets‬‏ { KEY("A3") } ‏‮to‬‏ { KEY("A4") } ‏‮first‬‏, ‏‮then‬‏ ‏‮each‬‏ ‏‮key‬‏ ‏‮outward‬‏ ‏‮from‬‏ ‏‮two‬‏ ‏‮or‬‏ ‏‮three‬‏ ‏‮intervals‬‏, ‏‮with‬‏ ‏‮a‬‏ ‏‮different‬‏ ‏‮mix‬‏ ‏‮in‬‏ ‏‮the‬‏ ‏‮bass‬‏, ‏‮middle‬‏ ‏‮and‬‏ ‏‮treble‬‏.
curve-six-as = ‏‮Six‬‏ ‏‮A's‬‏
    .inside = ‏‮six‬‏ ‏‮A's‬‏
    .about = ‏‮Builds‬‏ ‏‮the‬‏ ‏‮tuning‬‏ ‏‮from‬‏ ‏‮the‬‏ ‏‮A's‬‏ ‏‮alone‬‏ ‏‮and‬‏ ‏‮fills‬‏ ‏‮in‬‏ ‏‮the‬‏ ‏‮keys‬‏ ‏‮between‬‏ ‏‮them‬‏. ‏‮Quick‬‏ ‏‮to‬‏ ‏‮measure‬‏, ‏‮but‬‏ ‏‮only‬‏ ‏‮as‬‏ ‏‮good‬‏ ‏‮as‬‏ ‏‮those‬‏ ‏‮few‬‏ ‏‮readings‬‏.
curve-two-intervals = ‏‮Two‬‏ ‏‮intervals‬‏
    .inside = ‏‮two‬‏ ‏‮intervals‬‏
    .about = ‏‮The‬‏ ‏‮smoothest‬‏ ‏‮curve‬‏ ‏‮that‬‏ ‏‮keeps‬‏ 6:3 ‏‮octaves‬‏ ‏‮still‬‏ ‏‮at‬‏ ‏‮the‬‏ ‏‮bottom‬‏ ‏‮and‬‏ ‏‮double‬‏ ‏‮octaves‬‏ ‏‮still‬‏ ‏‮at‬‏ ‏‮the‬‏ ‏‮top‬‏.
curve-least-roughness = ‏‮Least‬‏ ‏‮roughness‬‏
    .inside = ‏‮least‬‏ ‏‮roughness‬‏
    .about = ‏‮Makes‬‏ ‏‮each‬‏ ‏‮octave‬‏ ‏‮as‬‏ ‏‮wide‬‏ ‏‮as‬‏ ‏‮sounds‬‏ ‏‮smoothest‬‏, ‏‮going‬‏ ‏‮by‬‏ ‏‮how‬‏ ‏‮loud‬‏ ‏‮this‬‏ ‏‮piano's‬‏ ‏‮own‬‏ ‏‮partials‬‏ ‏‮are‬‏.
curve-lowest-entropy = ‏‮Tightest‬‏ ‏‮partials‬‏
    .inside = ‏‮tightest‬‏ ‏‮partials‬‏
    .about = ‏‮Moves‬‏ ‏‮every‬‏ ‏‮key‬‏ ‏‮by‬‏ ‏‮small‬‏ ‏‮steps‬‏ ‏‮until‬‏ ‏‮the‬‏ ‏‮partials‬‏ ‏‮of‬‏ ‏‮the‬‏ ‏‮whole‬‏ ‏‮piano‬‏ ‏‮line‬‏ ‏‮up‬‏ ‏‮as‬‏ ‏‮tightly‬‏ ‏‮as‬‏ ‏‮they‬‏ ‏‮can‬‏. ‏‮Takes‬‏ ‏‮a‬‏ ‏‮moment‬‏ ‏‮to‬‏ ‏‮work‬‏ ‏‮out‬‏.
curve-table-none = ‏‮Equal‬‏ ‏‮temperament‬‏, ‏‮no‬‏ ‏‮stretch‬‏
    .about = ‏‮Every‬‏ ‏‮key‬‏ ‏‮at‬‏ ‏‮its‬‏ ‏‮calculated‬‏ ‏‮pitch‬‏. ‏‮The‬‏ ‏‮same‬‏ ‏‮for‬‏ ‏‮every‬‏ ‏‮piano‬‏, ‏‮whatever‬‏ ‏‮its‬‏ ‏‮strings‬‏.
curve-table-light = ‏‮Light‬‏ ‏‮stretch‬‏ ‏‮table‬‏
    .about = ‏‮Treble‬‏ 12 ‏‮cents‬‏ ‏‮sharp‬‏ ‏‮and‬‏ ‏‮bass‬‏ 8 ‏‮cents‬‏ ‏‮flat‬‏ ‏‮at‬‏ ‏‮the‬‏ ‏‮ends‬‏. ‏‮The‬‏ ‏‮same‬‏ ‏‮for‬‏ ‏‮every‬‏ ‏‮piano‬‏.
curve-table-medium = ‏‮Medium‬‏ ‏‮stretch‬‏ ‏‮table‬‏
    .about = ‏‮Twice‬‏ ‏‮the‬‏ ‏‮light‬‏ ‏‮table‬‏. ‏‮The‬‏ ‏‮same‬‏ ‏‮for‬‏ ‏‮every‬‏ ‏‮piano‬‏.
curves-typical = ‏‮No‬‏ ‏‮targets‬‏ ‏‮from‬‏ ‏‮this‬‏ ‏‮piano‬‏ ‏‮yet‬‏, ‏‮so‬‏ ‏‮these‬‏ ‏‮are‬‏ ‏‮for‬‏ ‏‮a‬‏ ‏‮typical‬‏ ‏‮one‬‏.
curves-from =
    { $count ->
        [one] ‏‮From‬‏ { $count } ‏‮measured‬‏ ‏‮key‬‏; ‏‮the‬‏ ‏‮heavy‬‏ ‏‮line‬‏ ‏‮is‬‏ ‏‮in‬‏ ‏‮use‬‏.
       *[other] ‏‮From‬‏ { $count } ‏‮measured‬‏ ‏‮keys‬‏; ‏‮the‬‏ ‏‮heavy‬‏ ‏‮line‬‏ ‏‮is‬‏ ‏‮in‬‏ ‏‮use‬‏.
    }
curves-cannot = { $asked } ‏‮can't‬‏ ‏‮be‬‏ ‏‮worked‬‏ ‏‮out‬‏ ‏‮for‬‏ ‏‮these‬‏ ‏‮strings‬‏, ‏‮so‬‏ ‏‮the‬‏ ‏‮targets‬‏ ‏‮come‬‏ ‏‮from‬‏ ‏‮the‬‏ { $used }.
curves-differ = ‏‮The‬‏ ‏‮methods‬‏ ‏‮differ‬‏ ‏‮most‬‏ ‏‮at‬‏ { $key }, ‏‮by‬‏ { $cents } ‏‮cents‬‏.
curves-nearest = ‏‮This‬‏ ‏‮sweep‬‏ ‏‮lies‬‏ ‏‮nearest‬‏ ‏‮to‬‏ "{ $title }", { $cents } ‏‮cents‬‏ ‏‮away‬‏ ‏‮on‬‏ ‏‮average‬‏.
curves-sweep-before = { $keys } ‏‮from‬‏ ‏‮the‬‏ ‏‮before‬‏ ‏‮pass‬‏ ‏‮of‬‏ ‏‮this‬‏ ‏‮visit‬‏
curves-sweep-after = { $keys } ‏‮from‬‏ ‏‮the‬‏ ‏‮after‬‏ ‏‮pass‬‏ ‏‮of‬‏ ‏‮this‬‏ ‏‮visit‬‏
keyboard-fit-lines = ‏‮Two‬‏ ‏‮smooth‬‏ ‏‮lines‬‏
    .about = ‏‮Draws‬‏ ‏‮one‬‏ ‏‮smooth‬‏ ‏‮line‬‏ ‏‮through‬‏ ‏‮the‬‏ ‏‮wound‬‏ ‏‮strings‬‏ ‏‮and‬‏ ‏‮one‬‏ ‏‮through‬‏ ‏‮the‬‏ ‏‮plain‬‏ ‏‮strings‬‏. ‏‮Works‬‏ ‏‮from‬‏ ‏‮a‬‏ ‏‮few‬‏ ‏‮keys‬‏, ‏‮and‬‏ ‏‮one‬‏ ‏‮bad‬‏ ‏‮reading‬‏ ‏‮can't‬‏ ‏‮bend‬‏ ‏‮it‬‏ ‏‮far‬‏.
keyboard-fit-readings = ‏‮Follow‬‏ ‏‮the‬‏ ‏‮readings‬‏
    .about = ‏‮Starts‬‏ ‏‮from‬‏ ‏‮the‬‏ ‏‮two‬‏ ‏‮smooth‬‏ ‏‮lines‬‏, ‏‮then‬‏ ‏‮follows‬‏ ‏‮what‬‏ ‏‮this‬‏ ‏‮piano's‬‏ ‏‮own‬‏ ‏‮strings‬‏ ‏‮show‬‏ ‏‮on‬‏ ‏‮each‬‏ ‏‮side‬‏ ‏‮of‬‏ ‏‮the‬‏ ‏‮break‬‏. ‏‮Best‬‏ ‏‮after‬‏ ‏‮a‬‏ ‏‮full‬‏ ‏‮sweep‬‏.
keyboard-fit-own = ‏‮Each‬‏ ‏‮string‬‏ ‏‮its‬‏ ‏‮own‬‏
    .about = ‏‮Every‬‏ ‏‮key‬‏ ‏‮you‬‏ ‏‮struck‬‏ ‏‮keeps‬‏ ‏‮its‬‏ ‏‮own‬‏ ‏‮reading‬‏, ‏‮and‬‏ ‏‮the‬‏ ‏‮rest‬‏ ‏‮are‬‏ ‏‮filled‬‏ ‏‮in‬‏ ‏‮from‬‏ ‏‮their‬‏ ‏‮neighbours‬‏. ‏‮A‬‏ ‏‮bad‬‏ ‏‮reading‬‏ ‏‮stays‬‏ ‏‮in‬‏, ‏‮so‬‏ ‏‮strike‬‏ ‏‮with‬‏ ‏‮care‬‏.
fit-locked = ‏‮The‬‏ ‏‮curve‬‏ ‏‮is‬‏ ‏‮locked‬‏, ‏‮so‬‏ ‏‮this‬‏ ‏‮moves‬‏ ‏‮no‬‏ ‏‮target‬‏ ‏‮until‬‏ ‏‮you‬‏ ‏‮unlock‬‏ ‏‮it‬‏.
fit-worth-striking = ‏‮Worth‬‏ ‏‮striking‬‏, ‏‮because‬‏ ‏‮their‬‏ ‏‮neighbours‬‏ ‏‮don't‬‏ ‏‮settle‬‏ ‏‮them‬‏: { $keys }.
fit-safe-to-skip = ‏‮Safe‬‏ ‏‮to‬‏ ‏‮skip‬‏: { $keys }.
string-fit-weighted = ‏‮Weighted‬‏ ‏‮line‬‏
    .about = ‏‮Uses‬‏ ‏‮every‬‏ ‏‮partial‬‏ ‏‮it‬‏ ‏‮heard‬‏, ‏‮trusts‬‏ ‏‮the‬‏ ‏‮clear‬‏ ‏‮ones‬‏ ‏‮most‬‏ ‏‮and‬‏ ‏‮leaves‬‏ ‏‮out‬‏ ‏‮any‬‏ ‏‮that‬‏ ‏‮don't‬‏ ‏‮fit‬‏ ‏‮the‬‏ ‏‮string‬‏.
string-fit-straightest = ‏‮Straightest‬‏ ‏‮line‬‏
    .about = ‏‮Finds‬‏ ‏‮the‬‏ ‏‮string‬‏ ‏‮that‬‏ ‏‮most‬‏ ‏‮of‬‏ ‏‮the‬‏ ‏‮partials‬‏ ‏‮agree‬‏ ‏‮on‬‏, ‏‮so‬‏ ‏‮one‬‏ ‏‮or‬‏ ‏‮two‬‏ ‏‮false‬‏ ‏‮ones‬‏ ‏‮hardly‬‏ ‏‮matter‬‏.
string-fit-longer = ‏‮Longer‬‏ ‏‮listen‬‏ ‏‮at‬‏ ‏‮the‬‏ ‏‮top‬‏
    .about = ‏‮Like‬‏ ‏‮the‬‏ ‏‮weighted‬‏ ‏‮line‬‏, ‏‮but‬‏ ‏‮from‬‏ { KEY("C6") } ‏‮up‬‏ ‏‮it‬‏ ‏‮listens‬‏ ‏‮to‬‏ ‏‮more‬‏ ‏‮of‬‏ ‏‮each‬‏ ‏‮ring‬‏. ‏‮Repeat‬‏ ‏‮strikes‬‏ ‏‮of‬‏ ‏‮the‬‏ ‏‮top‬‏ ‏‮strings‬‏ ‏‮then‬‏ ‏‮agree‬‏ ‏‮better‬‏.
string-fit-pairs = ‏‮Middle‬‏ ‏‮of‬‏ ‏‮all‬‏ ‏‮pairs‬‏
    .about = ‏‮Works‬‏ ‏‮out‬‏ ‏‮the‬‏ ‏‮stiffness‬‏ ‏‮from‬‏ ‏‮every‬‏ ‏‮pair‬‏ ‏‮of‬‏ ‏‮partials‬‏ ‏‮and‬‏ ‏‮takes‬‏ ‏‮the‬‏ ‏‮middle‬‏ ‏‮answer‬‏.
recommended = { $title } (‏‮recommended‬‏)
temperament-equal = ‏‮Equal‬‏
    .music = ‏‮any‬‏, ‏‮and‬‏ ‏‮nearly‬‏ ‏‮all‬‏ ‏‮since‬‏ 1900
    .about = ‏‮Every‬‏ ‏‮key‬‏ ‏‮sounds‬‏ ‏‮alike‬‏, ‏‮as‬‏ ‏‮players‬‏ ‏‮expect‬‏. ‏‮Use‬‏ ‏‮it‬‏ ‏‮unless‬‏ ‏‮someone‬‏ ‏‮asks‬‏ ‏‮for‬‏ ‏‮another‬‏. ‏‮Experts‬‏ ‏‮date‬‏ ‏‮its‬‏ ‏‮start‬‏ ‏‮on‬‏ ‏‮pianos‬‏ ‏‮anywhere‬‏ ‏‮from‬‏ ‏‮about‬‏ 1835 ‏‮to‬‏ ‏‮after‬‏ 1900.
temperament-koval = ‏‮Koval‬‏ 1.3
    .about = ‏‮Modern‬‏, ‏‮by‬‏ ‏‮Ron‬‏ ‏‮Koval‬‏. ‏‮It‬‏ ‏‮stays‬‏ ‏‮within‬‏ 1.3 ‏‮cents‬‏ ‏‮of‬‏ ‏‮equal‬‏, ‏‮so‬‏ ‏‮most‬‏ ‏‮players‬‏ ‏‮won't‬‏ ‏‮notice‬‏ ‏‮that‬‏ ‏‮plain‬‏ ‏‮keys‬‏ ‏‮such‬‏ ‏‮as‬‏ { KEY("C") } ‏‮and‬‏ { KEY("G") } ‏‮are‬‏ ‏‮slightly‬‏ ‏‮calmer‬‏.
temperament-moore = ‏‮Moore‬‏
    .music = ‏‮about‬‏ 1850 ‏‮to‬‏ 1900
    .about = ‏‮How‬‏ ‏‮a‬‏ ‏‮tuner‬‏ ‏‮at‬‏ ‏‮Moore‬‏ ‏‮and‬‏ ‏‮Moore‬‏ ‏‮in‬‏ ‏‮London‬‏ ‏‮left‬‏ ‏‮a‬‏ ‏‮piano‬‏ ‏‮in‬‏ 1885. ‏‮Plain‬‏ ‏‮keys‬‏ ‏‮are‬‏ ‏‮a‬‏ ‏‮little‬‏ ‏‮warmer‬‏, ‏‮and‬‏ ‏‮far‬‏ ‏‮ones‬‏ ‏‮have‬‏ ‏‮a‬‏ ‏‮little‬‏ ‏‮more‬‏ ‏‮edge‬‏.
temperament-ebvt = ‏‮EBVT‬‏ ‏‮III‬‏
    .about = ‏‮Modern‬‏, ‏‮by‬‏ ‏‮Bill‬‏ ‏‮Bremmer‬‏, ‏‮in‬‏ ‏‮the‬‏ ‏‮Victorian‬‏ ‏‮style‬‏. ‏‮Thirds‬‏ ‏‮are‬‏ ‏‮calmer‬‏ ‏‮around‬‏ { KEY("C") } ‏‮and‬‏ ‏‮busier‬‏ ‏‮around‬‏ { KEY("F♯") }. ‏‮For‬‏ ‏‮players‬‏ ‏‮who‬‏ ‏‮like‬‏ ‏‮to‬‏ ‏‮hear‬‏ ‏‮keys‬‏ ‏‮differ‬‏.
temperament-coleman = ‏‮Coleman‬‏ 11
    .about = ‏‮Modern‬‏, ‏‮by‬‏ ‏‮Jim‬‏ ‏‮Coleman‬‏, ‏‮close‬‏ ‏‮to‬‏ ‏‮how‬‏ ‏‮Broadwood‬‏ ‏‮tuned‬‏ ‏‮in‬‏ 1885. ‏‮Plain‬‏ ‏‮keys‬‏ ‏‮sound‬‏ ‏‮sweeter‬‏, ‏‮and‬‏ ‏‮every‬‏ ‏‮key‬‏ ‏‮can‬‏ ‏‮be‬‏ ‏‮played‬‏. ‏‮Recorded‬‏ ‏‮with‬‏ ‏‮Grieg‬‏.
temperament-broadwood = ‏‮Broadwood's‬‏ ‏‮Best‬‏
    .music = ‏‮about‬‏ 1850 ‏‮to‬‏ 1900
    .about = ‏‮How‬‏ ‏‮one‬‏ ‏‮of‬‏ ‏‮Broadwood's‬‏ ‏‮best‬‏ ‏‮tuners‬‏ ‏‮in‬‏ ‏‮London‬‏ ‏‮left‬‏ ‏‮a‬‏ ‏‮piano‬‏ ‏‮in‬‏ 1885. ‏‮They‬‏ ‏‮called‬‏ ‏‮it‬‏ ‏‮equal‬‏, ‏‮yet‬‏ ‏‮plain‬‏ ‏‮keys‬‏ ‏‮came‬‏ ‏‮out‬‏ ‏‮warmer‬‏ ‏‮than‬‏ ‏‮far‬‏ ‏‮ones‬‏.
temperament-young-1 = ‏‮Young‬‏ ‏‮no‬‏. 1
    .music = ‏‮about‬‏ 1780 ‏‮to‬‏ 1830
    .about = ‏‮Plain‬‏ ‏‮keys‬‏ ‏‮are‬‏ ‏‮calm‬‏, ‏‮and‬‏ ‏‮keys‬‏ ‏‮with‬‏ ‏‮many‬‏ ‏‮sharps‬‏ ‏‮or‬‏ ‏‮flats‬‏ ‏‮are‬‏ ‏‮bright‬‏. ‏‮Proposed‬‏ ‏‮by‬‏ ‏‮Thomas‬‏ ‏‮Young‬‏ ‏‮in‬‏ 1799. ‏‮It‬‏ ‏‮never‬‏ ‏‮caught‬‏ ‏‮on‬‏ ‏‮then‬‏, ‏‮but‬‏ ‏‮has‬‏ ‏‮been‬‏ ‏‮recorded‬‏ ‏‮with‬‏ ‏‮Beethoven‬‏.
temperament-young-2 = ‏‮Young‬‏ ‏‮no‬‏. 2
    .music = ‏‮about‬‏ 1700 ‏‮to‬‏ 1830
    .about = ‏‮Young's‬‏ ‏‮simpler‬‏ ‏‮version‬‏, ‏‮almost‬‏ ‏‮the‬‏ ‏‮same‬‏ ‏‮as‬‏ ‏‮Vallotti‬‏. ‏‮The‬‏ ‏‮colour‬‏ ‏‮changes‬‏ ‏‮clearly‬‏ ‏‮from‬‏ ‏‮key‬‏ ‏‮to‬‏ ‏‮key‬‏, ‏‮and‬‏ ‏‮every‬‏ ‏‮key‬‏ ‏‮can‬‏ ‏‮be‬‏ ‏‮played‬‏.
temperament-vallotti = ‏‮Vallotti‬‏
    .music = ‏‮about‬‏ 1700 ‏‮to‬‏ 1800
    .about = ‏‮Calm‬‏ ‏‮around‬‏ { KEY("F") } ‏‮and‬‏ { KEY("C") }, ‏‮bright‬‏ ‏‮in‬‏ ‏‮the‬‏ ‏‮far‬‏ ‏‮keys‬‏, ‏‮and‬‏ ‏‮every‬‏ ‏‮key‬‏ ‏‮can‬‏ ‏‮be‬‏ ‏‮played‬‏. ‏‮Common‬‏ ‏‮for‬‏ ‏‮Baroque‬‏ ‏‮music‬‏ ‏‮today‬‏, ‏‮though‬‏ ‏‮few‬‏ ‏‮seem‬‏ ‏‮to‬‏ ‏‮have‬‏ ‏‮used‬‏ ‏‮it‬‏ ‏‮back‬‏ ‏‮then‬‏.
temperament-kirnberger = ‏‮Kirnberger‬‏ ‏‮III‬‏
    .music = ‏‮about‬‏ 1750 ‏‮to‬‏ 1800
    .about = { KEY("C") } ‏‮to‬‏ { KEY("E") } ‏‮is‬‏ ‏‮a‬‏ ‏‮pure‬‏ ‏‮third‬‏, ‏‮and‬‏ ‏‮the‬‏ ‏‮far‬‏ ‏‮keys‬‏ ‏‮are‬‏ ‏‮strong‬‏. ‏‮For‬‏ ‏‮music‬‏ ‏‮in‬‏ ‏‮few‬‏ ‏‮sharps‬‏ ‏‮or‬‏ ‏‮flats‬‏. ‏‮Kirnberger‬‏ ‏‮studied‬‏ ‏‮with‬‏ ‏‮Bach‬‏, ‏‮which‬‏ ‏‮doesn't‬‏ ‏‮show‬‏ ‏‮that‬‏ ‏‮Bach‬‏ ‏‮used‬‏ ‏‮it‬‏.
temperament-werckmeister = ‏‮Werckmeister‬‏ ‏‮III‬‏
    .music = ‏‮about‬‏ 1690 ‏‮to‬‏ 1750
    .about = ‏‮Plain‬‏ ‏‮keys‬‏ ‏‮are‬‏ ‏‮calm‬‏ ‏‮and‬‏ ‏‮far‬‏ ‏‮ones‬‏ ‏‮are‬‏ ‏‮harsh‬‏. ‏‮Published‬‏ ‏‮in‬‏ 1691 ‏‮for‬‏ ‏‮organs‬‏, ‏‮and‬‏ ‏‮used‬‏ ‏‮today‬‏ ‏‮for‬‏ ‏‮Bach‬‏ ‏‮and‬‏ ‏‮the‬‏ ‏‮generation‬‏ ‏‮before‬‏ ‏‮him‬‏.
temperament-meantone = ‏‮Quarter‬‏-‏‮comma‬‏ ‏‮meantone‬‏
    .music = ‏‮about‬‏ 1500 ‏‮to‬‏ 1700
    .about = ‏‮Eight‬‏ ‏‮pure‬‏ ‏‮thirds‬‏, ‏‮but‬‏ ‏‮keys‬‏ ‏‮such‬‏ ‏‮as‬‏ { KEY("F♯") } ‏‮and‬‏ { KEY("C♯") } ‏‮major‬‏ ‏‮can't‬‏ ‏‮be‬‏ ‏‮used‬‏. ‏‮For‬‏ ‏‮Renaissance‬‏ ‏‮and‬‏ ‏‮early‬‏ ‏‮Baroque‬‏ ‏‮music‬‏. ‏‮English‬‏ ‏‮organs‬‏ ‏‮kept‬‏ ‏‮it‬‏ ‏‮into‬‏ ‏‮the‬‏ 1800‏‮s‬‏.
temperament-sixth-comma = ‏‮Sixth‬‏-‏‮comma‬‏ ‏‮meantone‬‏
temperament-detail =
    ‏‮Music‬‏: { $years }
    { $about }
temperament-any-music = ‏‮any‬‏, ‏‮with‬‏ ‏‮no‬‏ ‏‮period‬‏ ‏‮of‬‏ ‏‮its‬‏ ‏‮own‬‏
temperament-text-equal = ‏‮Every‬‏ ‏‮key‬‏ ‏‮sounds‬‏ ‏‮alike‬‏. ‏‮The‬‏ ‏‮usual‬‏ ‏‮choice‬‏.
temperament-text = ‏‮Suits‬‏ ‏‮music‬‏ ‏‮of‬‏ { $years }.
temperament-text-modern = ‏‮Modern‬‏, ‏‮for‬‏ ‏‮music‬‏ ‏‮of‬‏ ‏‮any‬‏ ‏‮period‬‏.
temperament-in-use-equal = ‏‮In‬‏ ‏‮use‬‏: ‏‮Equal‬‏.
temperament-in-use = ‏‮In‬‏ ‏‮use‬‏: { $title }. ‏‮Cents‬‏ ‏‮from‬‏ ‏‮equal‬‏, ‏‮on‬‏ ‏‮top‬‏ ‏‮of‬‏ ‏‮the‬‏ ‏‮curve‬‏: { $notes }.
temperament-note = { $note } { $cents }
temperament-graph-equal = ‏‮The‬‏ ‏‮graph‬‏ ‏‮is‬‏ ‏‮this‬‏ ‏‮piano's‬‏ ‏‮tuning‬‏ ‏‮curve‬‏. ‏‮Pick‬‏ ‏‮another‬‏ ‏‮temperament‬‏ ‏‮to‬‏ ‏‮see‬‏ ‏‮which‬‏ ‏‮notes‬‏ ‏‮it‬‏ ‏‮moves‬‏.
temperament-graph = ‏‮The‬‏ ‏‮heavy‬‏ ‏‮line‬‏ ‏‮is‬‏ ‏‮this‬‏ ‏‮piano's‬‏ ‏‮tuning‬‏ ‏‮curve‬‏ ‏‮in‬‏ { $title }, ‏‮and‬‏ ‏‮the‬‏ ‏‮thin‬‏ ‏‮one‬‏ ‏‮is‬‏ ‏‮the‬‏ ‏‮same‬‏ ‏‮curve‬‏ ‏‮in‬‏ ‏‮Equal‬‏.
raise-off = ‏‮Off‬‏
    .about = ‏‮Tune‬‏ ‏‮straight‬‏ ‏‮to‬‏ ‏‮the‬‏ ‏‮target‬‏. ‏‮Fine‬‏ ‏‮for‬‏ ‏‮a‬‏ ‏‮piano‬‏ ‏‮within‬‏ ‏‮about‬‏ 10 ‏‮cents‬‏ ‏‮of‬‏ ‏‮pitch‬‏.
raise-six-below = ‏‮Six‬‏ ‏‮keys‬‏ ‏‮below‬‏
    .about = ‏‮Averages‬‏ ‏‮how‬‏ ‏‮flat‬‏ ‏‮the‬‏ ‏‮six‬‏ ‏‮keys‬‏ ‏‮below‬‏ ‏‮were‬‏, ‏‮and‬‏ ‏‮aims‬‏ ‏‮past‬‏ ‏‮by‬‏ ‏‮a‬‏ ‏‮share‬‏ ‏‮of‬‏ ‏‮that‬‏: ‏‮about‬‏ 12% ‏‮in‬‏ ‏‮the‬‏ ‏‮bass‬‏, ‏‮up‬‏ ‏‮to‬‏ 38% ‏‮in‬‏ ‏‮the‬‏ ‏‮treble‬‏.
raise-last-seven = ‏‮Last‬‏ ‏‮seven‬‏ ‏‮keys‬‏
    .about = ‏‮The‬‏ ‏‮same‬‏ ‏‮idea‬‏, ‏‮but‬‏ ‏‮this‬‏ ‏‮key‬‏ ‏‮counts‬‏ ‏‮too‬‏ ‏‮and‬‏ ‏‮the‬‏ ‏‮nearest‬‏ ‏‮count‬‏ ‏‮most‬‏. ‏‮It‬‏ ‏‮follows‬‏ ‏‮sooner‬‏ ‏‮where‬‏ ‏‮a‬‏ ‏‮piano‬‏ ‏‮is‬‏ ‏‮flat‬‏ ‏‮in‬‏ ‏‮patches‬‏.
raise-own = ‏‮Its‬‏ ‏‮own‬‏ ‏‮flatness‬‏
    .about = ‏‮Goes‬‏ ‏‮by‬‏ ‏‮this‬‏ ‏‮key‬‏ ‏‮alone‬‏: 10% ‏‮of‬‏ ‏‮how‬‏ ‏‮flat‬‏ ‏‮it‬‏ ‏‮was‬‏ ‏‮on‬‏ ‏‮wound‬‏ ‏‮strings‬‏, 30% ‏‮on‬‏ ‏‮plain‬‏ ‏‮ones‬‏, 36% ‏‮from‬‏ { KEY("F5") } ‏‮up‬‏. ‏‮One‬‏ ‏‮bad‬‏ ‏‮reading‬‏ ‏‮goes‬‏ ‏‮straight‬‏ ‏‮into‬‏ ‏‮the‬‏ ‏‮target‬‏.
raise-every-eighth = ‏‮Every‬‏ ‏‮eighth‬‏ ‏‮key‬‏
    .about = ‏‮One‬‏ ‏‮key's‬‏ ‏‮flatness‬‏ ‏‮serves‬‏ ‏‮for‬‏ ‏‮it‬‏ ‏‮and‬‏ ‏‮the‬‏ ‏‮next‬‏ ‏‮seven‬‏: ‏‮a‬‏ ‏‮quarter‬‏ ‏‮of‬‏ ‏‮it‬‏, ‏‮or‬‏ ‏‮a‬‏ ‏‮third‬‏ ‏‮just‬‏ ‏‮above‬‏ ‏‮the‬‏ ‏‮break‬‏. ‏‮Coarse‬‏, ‏‮as‬‏ ‏‮it‬‏ ‏‮misses‬‏ ‏‮how‬‏ ‏‮those‬‏ ‏‮keys‬‏ ‏‮differ‬‏.
raise-bridge = ‏‮Bridge‬‏ ‏‮model‬‏
    .about = ‏‮Works‬‏ ‏‮out‬‏ ‏‮how‬‏ ‏‮far‬‏ ‏‮the‬‏ ‏‮strings‬‏ ‏‮still‬‏ ‏‮to‬‏ ‏‮come‬‏ ‏‮will‬‏ ‏‮press‬‏ ‏‮the‬‏ ‏‮bridge‬‏ ‏‮down‬‏, ‏‮so‬‏ ‏‮it‬‏ ‏‮aims‬‏ ‏‮less‬‏ ‏‮far‬‏ ‏‮past‬‏. ‏‮Calculated‬‏ ‏‮from‬‏ ‏‮typical‬‏ ‏‮pianos‬‏, ‏‮not‬‏ ‏‮measured‬‏ ‏‮on‬‏ ‏‮yours‬‏.
raise-good-default = { $title } (‏‮good‬‏ ‏‮default‬‏)
raise-start-here =
    ‏‮Not‬‏ ‏‮sure‬‏? ‏‮Start‬‏ ‏‮here‬‏: ‏‮it‬‏ ‏‮comes‬‏ ‏‮from‬‏ ‏‮a‬‏ ‏‮CyberTuner‬‏ ‏‮patent‬‏ ‏‮of‬‏ 1998.
    { $detail }
raise-detail =
    { $order ->
        [up] ‏‮Tune‬‏: ‏‮from‬‏ { KEY("A0") } ‏‮up‬‏ ‏‮to‬‏ { KEY("C8") }, ‏‮unisons‬‏ ‏‮as‬‏ ‏‮you‬‏ ‏‮go‬‏
        [tenor] ‏‮Tune‬‏: ‏‮from‬‏ ‏‮the‬‏ ‏‮tenor‬‏ ‏‮up‬‏ ‏‮to‬‏ { KEY("C8") }, ‏‮then‬‏ ‏‮the‬‏ ‏‮bass‬‏ ‏‮downward‬‏
       *[any] ‏‮Tune‬‏: ‏‮in‬‏ ‏‮any‬‏ ‏‮order‬‏
    }
    { $about }
    ‏‮If‬‏ ‏‮all‬‏ ‏‮is‬‏ 40 ‏‮cents‬‏ ‏‮flat‬‏: { $low } ‏‮cents‬‏ ‏‮past‬‏ ‏‮at‬‏ { KEY("A1") }, { $middle } ‏‮at‬‏ { KEY("A4") }, { $high } ‏‮at‬‏ { KEY("A6") }.
raise-before = ‏‮The‬‏ ‏‮before‬‏ ‏‮pass‬‏ ‏‮is‬‏ { $middle } ‏‮in‬‏ ‏‮the‬‏ ‏‮middle‬‏. { $advice }
raise-advice-close = ‏‮Close‬‏ ‏‮to‬‏ ‏‮pitch‬‏. ‏‮Tune‬‏ ‏‮straight‬‏ ‏‮to‬‏ ‏‮the‬‏ ‏‮target‬‏.
raise-advice-one = ‏‮One‬‏ ‏‮pass‬‏, ‏‮either‬‏ ‏‮straight‬‏ ‏‮to‬‏ ‏‮the‬‏ ‏‮target‬‏ ‏‮or‬‏ ‏‮with‬‏ ‏‮a‬‏ ‏‮small‬‏ ‏‮pitch‬‏ ‏‮raise‬‏.
raise-advice-fine = ‏‮One‬‏ ‏‮pass‬‏ ‏‮with‬‏ ‏‮the‬‏ ‏‮pitch‬‏ ‏‮raise‬‏ ‏‮on‬‏, ‏‮then‬‏ ‏‮a‬‏ ‏‮fine‬‏ ‏‮pass‬‏.
raise-advice-sweep = ‏‮One‬‏ ‏‮pass‬‏ ‏‮with‬‏ ‏‮the‬‏ ‏‮pitch‬‏ ‏‮raise‬‏ ‏‮on‬‏, ‏‮then‬‏ ‏‮sweep‬‏ ‏‮again‬‏ ‏‮and‬‏ ‏‮fine‬‏ ‏‮tune‬‏.
raise-advice-rough = ‏‮More‬‏ ‏‮than‬‏ 50 ‏‮cents‬‏ ‏‮off‬‏. ‏‮Make‬‏ ‏‮a‬‏ ‏‮rough‬‏ ‏‮pass‬‏ ‏‮first‬‏, ‏‮then‬‏ ‏‮sweep‬‏ ‏‮again‬‏ ‏‮and‬‏ ‏‮tune‬‏. ‏‮Old‬‏ ‏‮or‬‏ ‏‮rusty‬‏ ‏‮strings‬‏ ‏‮can‬‏ ‏‮break‬‏.
raise-needs-sweep = ‏‮It‬‏ ‏‮needs‬‏ ‏‮a‬‏ ‏‮before‬‏ ‏‮pass‬‏ ‏‮of‬‏ ‏‮this‬‏ ‏‮visit‬‏ ‏‮to‬‏ ‏‮work‬‏ ‏‮from‬‏.
raise-not-on = ‏‮You‬‏ ‏‮tune‬‏ ‏‮straight‬‏ ‏‮to‬‏ ‏‮the‬‏ ‏‮target‬‏. ‏‮Turn‬‏ ‏‮it‬‏ ‏‮on‬‏ ‏‮for‬‏ ‏‮a‬‏ ‏‮piano‬‏ ‏‮more‬‏ ‏‮than‬‏ ‏‮about‬‏ 10 ‏‮cents‬‏ ‏‮from‬‏ ‏‮pitch‬‏.
raise-graph = ‏‮The‬‏ ‏‮thin‬‏ ‏‮line‬‏ ‏‮is‬‏ ‏‮the‬‏ ‏‮target‬‏ ‏‮and‬‏ ‏‮the‬‏ ‏‮heavy‬‏ ‏‮one‬‏ ‏‮is‬‏ ‏‮where‬‏ ‏‮to‬‏ ‏‮aim‬‏. ‏‮The‬‏ ‏‮faint‬‏ ‏‮ones‬‏ ‏‮are‬‏ ‏‮the‬‏ ‏‮other‬‏ ‏‮ways‬‏ ‏‮to‬‏ ‏‮guess‬‏.
raise-graph-example = ‏‮The‬‏ ‏‮thin‬‏ ‏‮line‬‏ ‏‮is‬‏ ‏‮the‬‏ ‏‮target‬‏ ‏‮and‬‏ ‏‮the‬‏ ‏‮heavy‬‏ ‏‮one‬‏ ‏‮is‬‏ ‏‮where‬‏ ‏‮to‬‏ ‏‮aim‬‏, ‏‮on‬‏ ‏‮a‬‏ ‏‮piano‬‏ 40 ‏‮cents‬‏ ‏‮flat‬‏ ‏‮until‬‏ ‏‮this‬‏ ‏‮visit‬‏ ‏‮has‬‏ ‏‮a‬‏ ‏‮before‬‏ ‏‮pass‬‏.
raise-graph-off = ‏‮The‬‏ ‏‮heavy‬‏ ‏‮line‬‏ ‏‮is‬‏ ‏‮the‬‏ ‏‮target‬‏. ‏‮The‬‏ ‏‮faint‬‏ ‏‮ones‬‏ ‏‮are‬‏ ‏‮where‬‏ ‏‮each‬‏ ‏‮way‬‏ ‏‮to‬‏ ‏‮guess‬‏ ‏‮would‬‏ ‏‮aim‬‏.
raise-graph-off-example = ‏‮The‬‏ ‏‮heavy‬‏ ‏‮line‬‏ ‏‮is‬‏ ‏‮the‬‏ ‏‮target‬‏. ‏‮The‬‏ ‏‮faint‬‏ ‏‮ones‬‏ ‏‮are‬‏ ‏‮where‬‏ ‏‮each‬‏ ‏‮way‬‏ ‏‮to‬‏ ‏‮guess‬‏ ‏‮would‬‏ ‏‮aim‬‏ ‏‮on‬‏ ‏‮a‬‏ ‏‮piano‬‏ 40 ‏‮cents‬‏ ‏‮flat‬‏, ‏‮until‬‏ ‏‮this‬‏ ‏‮visit‬‏ ‏‮has‬‏ ‏‮a‬‏ ‏‮before‬‏ ‏‮pass‬‏.
raise-other-order = ‏‮This‬‏ ‏‮pitch‬‏ ‏‮raise‬‏ ‏‮was‬‏ ‏‮made‬‏ ‏‮for‬‏ ‏‮the‬‏ ‏‮order‬‏ "{ $order }". ‏‮In‬‏ ‏‮another‬‏ ‏‮order‬‏ ‏‮its‬‏ ‏‮amounts‬‏ ‏‮are‬‏ ‏‮off‬‏.
order-free = ‏‮My‬‏ ‏‮own‬‏ ‏‮order‬‏
    .about = ‏‮No‬‏ ‏‮guide‬‏. ‏‮Strike‬‏ ‏‮any‬‏ ‏‮key‬‏.
order-up = { KEY("A0") } ‏‮up‬‏ ‏‮to‬‏ { KEY("C8") }
    .about = ‏‮Every‬‏ ‏‮key‬‏ ‏‮in‬‏ ‏‮turn‬‏, ‏‮with‬‏ ‏‮its‬‏ ‏‮unisons‬‏. ‏‮Most‬‏ ‏‮pitch‬‏ ‏‮raise‬‏ ‏‮methods‬‏ ‏‮expect‬‏ ‏‮this‬‏ ‏‮order‬‏.
order-tenor = ‏‮Tenor‬‏ ‏‮up‬‏, ‏‮then‬‏ ‏‮bass‬‏ ‏‮down‬‏
    .about = ‏‮From‬‏ ‏‮the‬‏ ‏‮lowest‬‏ ‏‮plain‬‏ ‏‮string‬‏ ‏‮up‬‏ ‏‮to‬‏ { KEY("C8") }, ‏‮then‬‏ ‏‮from‬‏ ‏‮the‬‏ ‏‮top‬‏ ‏‮of‬‏ ‏‮the‬‏ ‏‮wound‬‏ ‏‮strings‬‏ ‏‮down‬‏ ‏‮to‬‏ { KEY("A0") }.
order-thirds = ‏‮Temperament‬‏ ‏‮in‬‏ ‏‮thirds‬‏
    .about = ‏‮Splits‬‏ ‏‮the‬‏ ‏‮octaves‬‏ ‏‮between‬‏ { KEY("A2") } ‏‮and‬‏ { KEY("A4") } ‏‮into‬‏ ‏‮thirds‬‏, ‏‮then‬‏ ‏‮fills‬‏ ‏‮in‬‏ ‏‮with‬‏ ‏‮fourths‬‏. ‏‮Any‬‏ ‏‮error‬‏ ‏‮shows‬‏ ‏‮up‬‏ ‏‮at‬‏ ‏‮the‬‏ ‏‮last‬‏ ‏‮step‬‏, ‏‮where‬‏ ‏‮you‬‏ ‏‮share‬‏ ‏‮it‬‏ ‏‮out‬‏.
order-windows = ‏‮Beat‬‏ ‏‮windows‬‏
    .about = ‏‮Each‬‏ ‏‮new‬‏ ‏‮key‬‏ ‏‮must‬‏ ‏‮beat‬‏ ‏‮faster‬‏ ‏‮than‬‏ ‏‮one‬‏ ‏‮interval‬‏ ‏‮and‬‏ ‏‮slower‬‏ ‏‮than‬‏ ‏‮another‬‏, ‏‮so‬‏ ‏‮every‬‏ ‏‮step‬‏ ‏‮is‬‏ ‏‮a‬‏ ‏‮yes‬‏ ‏‮or‬‏ ‏‮no‬‏.
order-circle = ‏‮Fourths‬‏ ‏‮and‬‏ ‏‮fifths‬‏
    .about = ‏‮Goes‬‏ ‏‮around‬‏ ‏‮by‬‏ ‏‮fourths‬‏ ‏‮and‬‏ ‏‮fifths‬‏ ‏‮from‬‏ { KEY("A3") } ‏‮and‬‏ ‏‮ends‬‏ ‏‮where‬‏ ‏‮it‬‏ ‏‮began‬‏.
step-now = ‏‮Step‬‏ { $n } ‏‮of‬‏ { $of }, { $key }
step-now-do = ‏‮Step‬‏ { $n } ‏‮of‬‏ { $of }, { $key }: { $what }
step-title = { $n }. { $key }
step-both = { $a }; { $b }
step-fork =
    { $at ->
        [start] ‏‮Set‬‏ ‏‮it‬‏ ‏‮to‬‏ ‏‮your‬‏ ‏‮fork‬‏, ‏‮or‬‏ ‏‮to‬‏ ‏‮its‬‏ ‏‮target‬‏
       *[middle] ‏‮set‬‏ ‏‮it‬‏ ‏‮to‬‏ ‏‮your‬‏ ‏‮fork‬‏, ‏‮or‬‏ ‏‮to‬‏ ‏‮its‬‏ ‏‮target‬‏
    }
step-from =
    { $at ->
        [start]
            { $interval ->
                [minor-third] ‏‮Minor‬‏ ‏‮third‬‏
                [third] ‏‮Third‬‏
                [fourth] ‏‮Fourth‬‏
                [fifth] ‏‮Fifth‬‏
                [sixth] ‏‮Sixth‬‏
               *[octave] ‏‮Octave‬‏
            }
       *[middle]
            { $interval ->
                [minor-third] ‏‮minor‬‏ ‏‮third‬‏
                [third] ‏‮third‬‏
                [fourth] ‏‮fourth‬‏
                [fifth] ‏‮fifth‬‏
                [sixth] ‏‮sixth‬‏
               *[octave] ‏‮octave‬‏
            }
    } { $way ->
        [up] ‏‮up‬‏
       *[down] ‏‮down‬‏
    } ‏‮from‬‏ { $from }
step-wide-4-2 = { $step }, ‏‮a‬‏ ‏‮cent‬‏ ‏‮wide‬‏ ‏‮as‬‏ ‏‮a‬‏ 4:2 ‏‮octave‬‏
step-wide-6-3 = { $step }, ‏‮a‬‏ ‏‮cent‬‏ ‏‮wide‬‏ ‏‮as‬‏ ‏‮a‬‏ 6:3 ‏‮octave‬‏
step-share-out = { $step }. ‏‮Then‬‏ ‏‮check‬‏ { $low }–{ $high }: ‏‮a‬‏ ‏‮quarter‬‏ ‏‮of‬‏ ‏‮its‬‏ ‏‮error‬‏ ‏‮belongs‬‏ ‏‮to‬‏ ‏‮each‬‏ ‏‮of‬‏ ‏‮the‬‏ ‏‮last‬‏ ‏‮four‬‏ ‏‮fourths‬‏
step-no-beat = { $step }, ‏‮with‬‏ ‏‮no‬‏ ‏‮beat‬‏
step-even = { $step }. ‏‮The‬‏ ‏‮thirds‬‏ ‏‮speed‬‏ ‏‮up‬‏ ‏‮evenly‬‏ ‏‮from‬‏ ‏‮here‬‏
step-circle = { $step }. ‏‮Then‬‏ ‏‮check‬‏ { $low }–{ $high }, ‏‮where‬‏ ‏‮the‬‏ ‏‮circle‬‏ ‏‮closes‬‏
step-check = { $lower } ‏‮with‬‏ { $upper } { $beats }
step-check-between = { $lower } ‏‮with‬‏ { $upper } { $beats }, ‏‮faster‬‏ ‏‮than‬‏ { $slow-lower } ‏‮with‬‏ { $slow-upper } ‏‮at‬‏ { $slow-beats } ‏‮and‬‏ ‏‮slower‬‏ ‏‮than‬‏ { $fast-lower } ‏‮with‬‏ { $fast-upper } ‏‮at‬‏ { $fast-beats }
last-is =
    { $family ->
        [equal] ‏‮Equal‬‏ ‏‮temperament‬‏, ‏‮or‬‏ ‏‮very‬‏ ‏‮close‬‏ ‏‮to‬‏ ‏‮it‬‏
        [mild] ‏‮A‬‏ ‏‮mildly‬‏ ‏‮unequal‬‏ ‏‮temperament‬‏
        [strong] ‏‮A‬‏ ‏‮strongly‬‏ ‏‮unequal‬‏ ‏‮temperament‬‏
       *[meantone] ‏‮A‬‏ ‏‮meantone‬‏ ‏‮temperament‬‏
    }
last-is-probably =
    { $family ->
        [equal] ‏‮Probably‬‏ ‏‮equal‬‏ ‏‮temperament‬‏, ‏‮or‬‏ ‏‮very‬‏ ‏‮close‬‏ ‏‮to‬‏ ‏‮it‬‏
        [mild] ‏‮Probably‬‏ ‏‮a‬‏ ‏‮mildly‬‏ ‏‮unequal‬‏ ‏‮temperament‬‏
        [strong] ‏‮Probably‬‏ ‏‮a‬‏ ‏‮strongly‬‏ ‏‮unequal‬‏ ‏‮temperament‬‏
       *[meantone] ‏‮Probably‬‏ ‏‮a‬‏ ‏‮meantone‬‏ ‏‮temperament‬‏
    }
last-unknown = ‏‮Can't‬‏ ‏‮tell‬‏ ‏‮which‬‏ ‏‮temperament‬‏
last-from = ‏‮From‬‏ { $keys } ‏‮of‬‏ ‏‮the‬‏ ‏‮before‬‏ ‏‮pass‬‏ ‏‮on‬‏ { $date }.
last-uneven = ‏‮The‬‏ ‏‮keys‬‏ ‏‮have‬‏ ‏‮drifted‬‏ ‏‮too‬‏ ‏‮unevenly‬‏, ‏‮about‬‏ { $cents } ‏‮cents‬‏ ‏‮each‬‏, ‏‮for‬‏ ‏‮any‬‏ ‏‮pattern‬‏ ‏‮to‬‏ ‏‮be‬‏ ‏‮trusted‬‏.
last-drifted = ‏‮The‬‏ ‏‮keys‬‏ ‏‮have‬‏ ‏‮drifted‬‏ ‏‮about‬‏ { $cents } ‏‮cents‬‏ ‏‮each‬‏ ‏‮on‬‏ ‏‮their‬‏ ‏‮own‬‏, ‏‮as‬‏ ‏‮much‬‏ ‏‮as‬‏ ‏‮the‬‏ ‏‮temperaments‬‏ ‏‮differ‬‏.
last-stretched = ‏‮The‬‏ ‏‮octaves‬‏ ‏‮were‬‏ ‏‮stretched‬‏, ‏‮as‬‏ ‏‮a‬‏ ‏‮tuner‬‏ ‏‮or‬‏ ‏‮a‬‏ ‏‮tuning‬‏ ‏‮app‬‏ ‏‮does‬‏ ‏‮it‬‏.
last-not-stretched = ‏‮The‬‏ ‏‮octaves‬‏ ‏‮weren't‬‏ ‏‮stretched‬‏, ‏‮as‬‏ ‏‮with‬‏ ‏‮a‬‏ ‏‮plain‬‏ ‏‮chromatic‬‏ ‏‮tuner‬‏.
last-pitch =
    { $way ->
        [flat] ‏‮The‬‏ ‏‮middle‬‏ ‏‮now‬‏ ‏‮sits‬‏ { $cents } ‏‮cents‬‏ ‏‮flat‬‏ ‏‮of‬‏ ‏‮A‬‏440, ‏‮so‬‏ ‏‮the‬‏ ‏‮last‬‏ { KEY("A4") } ‏‮was‬‏ ‏‮somewhere‬‏ ‏‮from‬‏ { $low } ‏‮to‬‏ { $high } ‏‮Hz‬‏.
        [sharp] ‏‮The‬‏ ‏‮middle‬‏ ‏‮now‬‏ ‏‮sits‬‏ { $cents } ‏‮cents‬‏ ‏‮sharp‬‏ ‏‮of‬‏ ‏‮A‬‏440, ‏‮so‬‏ ‏‮the‬‏ ‏‮last‬‏ { KEY("A4") } ‏‮was‬‏ ‏‮somewhere‬‏ ‏‮from‬‏ { $low } ‏‮to‬‏ { $high } ‏‮Hz‬‏.
       *[level] ‏‮The‬‏ ‏‮middle‬‏ ‏‮now‬‏ ‏‮sits‬‏ ‏‮at‬‏ ‏‮A‬‏440, ‏‮so‬‏ ‏‮the‬‏ ‏‮last‬‏ { KEY("A4") } ‏‮was‬‏ ‏‮somewhere‬‏ ‏‮from‬‏ { $low } ‏‮to‬‏ { $high } ‏‮Hz‬‏.
    }
last-wetter = ‏‮The‬‏ ‏‮room‬‏ ‏‮is‬‏ ‏‮probably‬‏ ‏‮wetter‬‏ ‏‮than‬‏ ‏‮it‬‏ ‏‮was‬‏ ‏‮then‬‏: ‏‮the‬‏ ‏‮notes‬‏ ‏‮just‬‏ ‏‮above‬‏ ‏‮the‬‏ ‏‮bass‬‏ ‏‮strings‬‏ ‏‮went‬‏ ‏‮sharp‬‏ ‏‮of‬‏ ‏‮the‬‏ ‏‮rest‬‏.
last-drier = ‏‮The‬‏ ‏‮room‬‏ ‏‮is‬‏ ‏‮probably‬‏ ‏‮drier‬‏ ‏‮than‬‏ ‏‮it‬‏ ‏‮was‬‏ ‏‮then‬‏: ‏‮the‬‏ ‏‮notes‬‏ ‏‮just‬‏ ‏‮above‬‏ ‏‮the‬‏ ‏‮bass‬‏ ‏‮strings‬‏ ‏‮went‬‏ ‏‮flat‬‏ ‏‮of‬‏ ‏‮the‬‏ ‏‮rest‬‏.
last-out-of-line = ‏‮Out‬‏ ‏‮of‬‏ ‏‮line‬‏ ‏‮with‬‏ ‏‮their‬‏ ‏‮neighbours‬‏: { $keys }.
last-more = { $count } ‏‮more‬‏
last-family =
    { $family ->
        [equal] ‏‮Equal‬‏, ‏‮or‬‏ ‏‮nearly‬‏
        [mild] ‏‮Mildly‬‏ ‏‮unequal‬‏
        [strong] ‏‮Strongly‬‏ ‏‮unequal‬‏
       *[meantone] ‏‮Meantone‬‏
    }
last-nearest = ‏‮Nearest‬‏: { $first }, ‏‮then‬‏ { $second }
last-other = ‏‮None‬‏ ‏‮of‬‏ ‏‮these‬‏
cents = { $cents } ‏‮cents‬‏
cents-size = { $cents } ‏‮cents‬‏
cents-short = { $cents } ‏‮c‬‏
give-or-take = ± { $cents } ‏‮cents‬‏
strings-apart = { $cents } ‏‮cents‬‏ ‏‮apart‬‏
beats = { $rate }/‏‮s‬‏
beats-long = { $rate } ‏‮a‬‏ ‏‮second‬‏
beats-none = ‏‮no‬‏ ‏‮beat‬‏
seconds = { $seconds } ‏‮s‬‏
clock = { $minutes }:{ $seconds }
minutes-and-seconds = { $minutes } ‏‮min‬‏ { $seconds } ‏‮s‬‏
percent = { $n }%
part-of = { $n } ‏‮of‬‏ { $of }
key-range = { $from } ‏‮to‬‏ { $to }
day-range = { $from } ‏‮to‬‏ { $to }
key-and-cents = { $key } { $cents }
two-facts = { $a }, { $b }
two-sentences = { $a } { $b }
strikes =
    { $count ->
        [one] { $count } ‏‮strike‬‏
       *[other] { $count } ‏‮strikes‬‏
    }
keys =
    { $count ->
        [one] { $count } ‏‮key‬‏
       *[other] { $count } ‏‮keys‬‏
    }
partials =
    { $count ->
        [one] { $count } ‏‮partial‬‏
       *[other] { $count } ‏‮partials‬‏
    }
strings =
    { $count ->
        [one] { $count } ‏‮string‬‏
       *[other] { $count } ‏‮strings‬‏
    }
flat-or-sharp =
    { $way ->
        [flat] { $cents } ‏‮cents‬‏ ‏‮flat‬‏
        [sharp] { $cents } ‏‮cents‬‏ ‏‮sharp‬‏
       *[level] ‏‮on‬‏ ‏‮pitch‬‏
    }
megabytes = { $size } ‏‮MB‬‏
megabytes-few = ‏‮under‬‏ 1 ‏‮MB‬‏
piano-practice = ‏‮Practice‬‏ ‏‮piano‬‏
piano-numbered = ‏‮Piano‬‏ { $n }
piano-visit = ‏‮Visit‬‏ { $n }, { $day }
piano-summary = { $visits }, { $strikes }
piano-summary-locked = { $visits }, { $strikes }, ‏‮curve‬‏ ‏‮locked‬‏
visits =
    { $count ->
        [one] { $count } ‏‮visit‬‏
       *[other] { $count } ‏‮visits‬‏
    }
piano-of-client = { $client }'‏‮s‬‏ ‏‮piano‬‏
piano-plain-low-auto = ‏‮Find‬‏ ‏‮it‬‏
piano-plain-low-unknown = ‏‮Not‬‏ ‏‮sure‬‏
piano-visit-info = ‏‮Visit‬‏ { $n } ‏‮began‬‏ ‏‮on‬‏ { $day } ‏‮and‬‏ ‏‮has‬‏ { $strikes }.
piano-locked = ‏‮Curve‬‏ ‏‮locked‬‏ ‏‮on‬‏ { $day } ‏‮from‬‏ { $keys }.
piano-not-measured = ‏‮No‬‏ ‏‮keys‬‏ ‏‮measured‬‏ ‏‮yet‬‏, ‏‮so‬‏ ‏‮targets‬‏ ‏‮are‬‏ ‏‮those‬‏ ‏‮of‬‏ ‏‮a‬‏ ‏‮typical‬‏ ‏‮piano‬‏.
piano-measured-unlocked = { $keys } ‏‮measured‬‏. ‏‮Lock‬‏ ‏‮the‬‏ ‏‮curve‬‏ ‏‮on‬‏ ‏‮Sweep‬‏ ‏‮to‬‏ ‏‮tune‬‏ ‏‮to‬‏ ‏‮it‬‏.
piano-measured = { $keys } ‏‮measured‬‏.
piano-lowest-plain = ‏‮The‬‏ ‏‮lowest‬‏ ‏‮plain‬‏ ‏‮string‬‏ ‏‮is‬‏ { $key }.
wrong-piano = ‏‮This‬‏ ‏‮may‬‏ ‏‮not‬‏ ‏‮be‬‏ { $piano }. ‏‮Its‬‏ ‏‮saved‬‏ ‏‮strings‬‏ ‏‮don't‬‏ ‏‮match‬‏ ‏‮these‬‏.
wrong-piano-fits = ‏‮This‬‏ ‏‮may‬‏ ‏‮not‬‏ ‏‮be‬‏ { $piano }. ‏‮Its‬‏ ‏‮saved‬‏ ‏‮strings‬‏ ‏‮don't‬‏ ‏‮match‬‏ ‏‮these‬‏, ‏‮but‬‏ ‏‮those‬‏ ‏‮of‬‏ { $other } ‏‮do‬‏.
wrong-piano-mixed = ‏‮Some‬‏ ‏‮strikes‬‏ ‏‮saved‬‏ ‏‮under‬‏ { $piano }, ‏‮from‬‏ { $days }, ‏‮may‬‏ ‏‮be‬‏ ‏‮another‬‏ ‏‮piano's‬‏.
move-why-other = ‏‮Too‬‏ ‏‮many‬‏ ‏‮of‬‏ ‏‮these‬‏ ‏‮strings‬‏ ‏‮differ‬‏ ‏‮from‬‏ ‏‮the‬‏ ‏‮ones‬‏ ‏‮saved‬‏ ‏‮for‬‏ { $piano }. ‏‮Pitch‬‏ ‏‮isn't‬‏ ‏‮counted‬‏, ‏‮so‬‏ ‏‮drift‬‏ ‏‮or‬‏ ‏‮a‬‏ ‏‮pitch‬‏ ‏‮raise‬‏ ‏‮doesn't‬‏ ‏‮cause‬‏ ‏‮this‬‏. ‏‮New‬‏ ‏‮strings‬‏ ‏‮can‬‏.
move-why-mixed = ‏‮The‬‏ ‏‮strikes‬‏ ‏‮just‬‏ ‏‮made‬‏ ‏‮match‬‏ ‏‮some‬‏ ‏‮of‬‏ ‏‮those‬‏ ‏‮saved‬‏ ‏‮for‬‏ { $piano }, ‏‮but‬‏ ‏‮not‬‏ ‏‮the‬‏ ‏‮ones‬‏ ‏‮ticked‬‏ ‏‮here‬‏.
move-why = ‏‮Readings‬‏ ‏‮and‬‏ ‏‮sound‬‏ ‏‮move‬‏ ‏‮together‬‏, ‏‮and‬‏ ‏‮nothing‬‏ ‏‮is‬‏ ‏‮lost‬‏: ‏‮they‬‏ ‏‮can‬‏ ‏‮be‬‏ ‏‮moved‬‏ ‏‮back‬‏ ‏‮the‬‏ ‏‮same‬‏ ‏‮way‬‏.
moved = { $strikes } ‏‮moved‬‏ ‏‮to‬‏ { $piano }.
moved-open = ‏‮That‬‏ ‏‮piano‬‏ ‏‮is‬‏ ‏‮open‬‏ ‏‮now‬‏.
moved-locked = { $piano }'‏‮s‬‏ ‏‮curve‬‏ ‏‮was‬‏ ‏‮locked‬‏ ‏‮with‬‏ ‏‮them‬‏ ‏‮in‬‏ ‏‮it‬‏: ‏‮unlock‬‏ ‏‮it‬‏ ‏‮on‬‏ ‏‮Sweep‬‏ ‏‮and‬‏ ‏‮lock‬‏ ‏‮it‬‏ ‏‮again‬‏.
move-group = { $days }, { $strikes }
move-latest = ‏‮Latest‬‏
move-new = ‏‮A‬‏ ‏‮new‬‏ ‏‮piano‬‏
settings-storage = { $pianos } ‏‮and‬‏ { $strikes }, { $size }
settings-new-pianos-now = { $pitch } ‏‮Hz‬‏, { $curve }
pianos =
    { $count ->
        [one] { $count } ‏‮piano‬‏
       *[other] { $count } ‏‮pianos‬‏
    }
settings-screens-own = ‏‮The‬‏ ‏‮screens‬‏ ‏‮this‬‏ ‏‮version‬‏ ‏‮came‬‏ ‏‮with‬‏.
settings-screens-newer = ‏‮Newer‬‏ ‏‮screens‬‏, ‏‮from‬‏ { $day }.
news-new = ‏‮New‬‏
news-version = ‏‮Version‬‏ { $version }
news-about =
    { $n ->
        [one] { $day }, { $n } ‏‮change‬‏
       *[other] { $day }, { $n } ‏‮changes‬‏
    }
news-fixed = ‏‮Fixed‬‏
news-faster = ‏‮Faster‬‏
news-taken-back = ‏‮Taken‬‏ ‏‮back‬‏
app-stop = ‏‮Stop‬‏
app-listen = ‏‮Listen‬‏
app-no-mic = ‏‮The‬‏ ‏‮microphone‬‏ ‏‮is‬‏ ‏‮off‬‏ ‏‮for‬‏ ‏‮this‬‏ ‏‮app‬‏. ‏‮Turn‬‏ ‏‮it‬‏ ‏‮on‬‏ ‏‮in‬‏ ‏‮the‬‏ ‏‮device's‬‏ ‏‮settings‬‏.
recording-sweep = ‏‮Every‬‏ ‏‮key‬‏ ‏‮once‬‏
    .about = ‏‮The‬‏ ‏‮most‬‏ ‏‮useful‬‏ ‏‮part‬‏, ‏‮best‬‏ ‏‮before‬‏ ‏‮a‬‏ ‏‮tuning‬‏.
recording-room = ‏‮The‬‏ ‏‮room‬‏
    .about = ‏‮What‬‏ ‏‮the‬‏ ‏‮room‬‏ ‏‮sounds‬‏ ‏‮like‬‏ ‏‮with‬‏ ‏‮nothing‬‏ ‏‮playing‬‏.
recording-ends = ‏‮Bottom‬‏ ‏‮and‬‏ ‏‮top‬‏, ‏‮soft‬‏ ‏‮and‬‏ ‏‮loud‬‏
    .about = ‏‮The‬‏ ‏‮keys‬‏ ‏‮that‬‏ ‏‮are‬‏ ‏‮hardest‬‏ ‏‮to‬‏ ‏‮hear‬‏.
recording-octaves = ‏‮Octaves‬‏ ‏‮together‬‏
    .about = ‏‮Two‬‏ ‏‮keys‬‏ ‏‮at‬‏ ‏‮once‬‏, ‏‮up‬‏ ‏‮the‬‏ ‏‮keyboard‬‏.
recording-release = ‏‮Hold‬‏, ‏‮then‬‏ ‏‮let‬‏ ‏‮go‬‏
    .about = ‏‮What‬‏ ‏‮the‬‏ ‏‮dampers‬‏ ‏‮do‬‏ ‏‮to‬‏ ‏‮the‬‏ ‏‮reading‬‏.
recording-noise = ‏‮Room‬‏ ‏‮sounds‬‏ ‏‮over‬‏ ‏‮a‬‏ ‏‮note‬‏
    .about = ‏‮Talking‬‏, ‏‮clapping‬‏ ‏‮and‬‏ ‏‮knocking‬‏ ‏‮while‬‏ ‏‮a‬‏ ‏‮key‬‏ ‏‮rings‬‏.
recording-checks = ‏‮Check‬‏ ‏‮intervals‬‏
    .about = ‏‮Real‬‏ ‏‮beats‬‏, ‏‮to‬‏ ‏‮time‬‏ ‏‮against‬‏ ‏‮the‬‏ ‏‮expected‬‏ ‏‮ones‬‏.
recording-unisons = ‏‮One‬‏ ‏‮string‬‏, ‏‮then‬‏ ‏‮all‬‏
    .about = ‏‮Needs‬‏ ‏‮a‬‏ ‏‮mute‬‏ ‏‮strip‬‏.
recording-pins = ‏‮Turning‬‏ ‏‮a‬‏ ‏‮pin‬‏
    .about = ‏‮While‬‏ ‏‮you‬‏ ‏‮tune‬‏, ‏‮on‬‏ ‏‮four‬‏ ‏‮keys‬‏.
recording-part-seconds =
    { $count ->
        [one] { $count } ‏‮second‬‏. { $about }
       *[other] { $count } ‏‮seconds‬‏. { $about }
    }
recording-part-minutes =
    { $count ->
        [one] { $count } ‏‮minute‬‏. { $about }
       *[other] { $count } ‏‮minutes‬‏. { $about }
    }
recording-part-done = ‏‮Done‬‏
recording-all = { $part }: ‏‮all‬‏ ‏‮recorded‬‏.
recording-quiet = ‏‮Quiet‬‏
recording-talk = ‏‮Talk‬‏
recording-do-quiet = ‏‮Keep‬‏ ‏‮the‬‏ ‏‮room‬‏ ‏‮quiet‬‏ ‏‮and‬‏ ‏‮don't‬‏ ‏‮touch‬‏ ‏‮the‬‏ ‏‮piano‬‏.
recording-do-talk = ‏‮Talk‬‏ ‏‮in‬‏ ‏‮a‬‏ ‏‮normal‬‏ ‏‮voice‬‏, ‏‮without‬‏ ‏‮playing‬‏.
recording-do-one-string = ‏‮Mute‬‏ ‏‮all‬‏ ‏‮strings‬‏ ‏‮of‬‏ { $key } ‏‮but‬‏ ‏‮one‬‏, ‏‮tap‬‏ ‏‮Ready‬‏, ‏‮then‬‏ ‏‮play‬‏ ‏‮it‬‏ ‏‮once‬‏ ‏‮and‬‏ ‏‮let‬‏ ‏‮it‬‏ ‏‮ring‬‏.
recording-do-all-strings = ‏‮Take‬‏ ‏‮the‬‏ ‏‮mute‬‏ ‏‮out‬‏, ‏‮tap‬‏ ‏‮Ready‬‏, ‏‮then‬‏ ‏‮play‬‏ { $key } ‏‮once‬‏ ‏‮and‬‏ ‏‮let‬‏ ‏‮it‬‏ ‏‮ring‬‏.
recording-do-strike =
    { $how ->
        [softly] ‏‮Play‬‏ ‏‮it‬‏ ‏‮once‬‏, ‏‮softly‬‏, ‏‮and‬‏ ‏‮let‬‏ ‏‮it‬‏ ‏‮ring‬‏.
        [loudly] ‏‮Play‬‏ ‏‮it‬‏ ‏‮once‬‏, ‏‮loudly‬‏, ‏‮and‬‏ ‏‮let‬‏ ‏‮it‬‏ ‏‮ring‬‏.
       *[medium] ‏‮Play‬‏ ‏‮it‬‏ ‏‮once‬‏, ‏‮at‬‏ ‏‮a‬‏ ‏‮medium‬‏ ‏‮level‬‏, ‏‮and‬‏ ‏‮let‬‏ ‏‮it‬‏ ‏‮ring‬‏.
    }
recording-do-pair =
    { $interval ->
        [octave] ‏‮Play‬‏ ‏‮both‬‏ ‏‮together‬‏, ‏‮an‬‏ ‏‮octave‬‏, ‏‮and‬‏ ‏‮hold‬‏ ‏‮them‬‏ ‏‮for‬‏ 2 ‏‮seconds‬‏.
        [third] ‏‮Play‬‏ ‏‮both‬‏ ‏‮together‬‏, ‏‮a‬‏ ‏‮major‬‏ ‏‮third‬‏, ‏‮and‬‏ ‏‮hold‬‏ ‏‮them‬‏ ‏‮for‬‏ 2 ‏‮seconds‬‏.
        [fourth] ‏‮Play‬‏ ‏‮both‬‏ ‏‮together‬‏, ‏‮a‬‏ ‏‮fourth‬‏, ‏‮and‬‏ ‏‮hold‬‏ ‏‮them‬‏ ‏‮for‬‏ 2 ‏‮seconds‬‏.
        [fifth] ‏‮Play‬‏ ‏‮both‬‏ ‏‮together‬‏, ‏‮a‬‏ ‏‮fifth‬‏, ‏‮and‬‏ ‏‮hold‬‏ ‏‮them‬‏ ‏‮for‬‏ 2 ‏‮seconds‬‏.
        [sixth] ‏‮Play‬‏ ‏‮both‬‏ ‏‮together‬‏, ‏‮a‬‏ ‏‮major‬‏ ‏‮sixth‬‏, ‏‮and‬‏ ‏‮hold‬‏ ‏‮them‬‏ ‏‮for‬‏ 2 ‏‮seconds‬‏.
        [tenth] ‏‮Play‬‏ ‏‮both‬‏ ‏‮together‬‏, ‏‮a‬‏ ‏‮major‬‏ ‏‮tenth‬‏, ‏‮and‬‏ ‏‮hold‬‏ ‏‮them‬‏ ‏‮for‬‏ 2 ‏‮seconds‬‏.
       *[seventeenth] ‏‮Play‬‏ ‏‮both‬‏ ‏‮together‬‏, ‏‮a‬‏ ‏‮major‬‏ ‏‮seventeenth‬‏, ‏‮and‬‏ ‏‮hold‬‏ ‏‮them‬‏ ‏‮for‬‏ 2 ‏‮seconds‬‏.
    }
recording-do-release = ‏‮Play‬‏ ‏‮it‬‏ ‏‮and‬‏ ‏‮keep‬‏ ‏‮the‬‏ ‏‮key‬‏ ‏‮down‬‏ ‏‮until‬‏ ‏‮it‬‏ ‏‮says‬‏ ‏‮to‬‏ ‏‮let‬‏ ‏‮go‬‏.
recording-do-hold = ‏‮Keep‬‏ ‏‮holding‬‏.
recording-do-let-go = ‏‮Let‬‏ ‏‮go‬‏ ‏‮now‬‏.
recording-do-noise =
    { $noise ->
        [talk] ‏‮Play‬‏ ‏‮it‬‏, ‏‮and‬‏ ‏‮as‬‏ ‏‮soon‬‏ ‏‮as‬‏ ‏‮it‬‏ ‏‮sounds‬‏, ‏‮talk‬‏ ‏‮in‬‏ ‏‮a‬‏ ‏‮normal‬‏ ‏‮voice‬‏.
        [clap] ‏‮Play‬‏ ‏‮it‬‏, ‏‮and‬‏ ‏‮as‬‏ ‏‮soon‬‏ ‏‮as‬‏ ‏‮it‬‏ ‏‮sounds‬‏, ‏‮clap‬‏ ‏‮your‬‏ ‏‮hands‬‏ ‏‮twice‬‏.
        [knock] ‏‮Play‬‏ ‏‮it‬‏, ‏‮and‬‏ ‏‮as‬‏ ‏‮soon‬‏ ‏‮as‬‏ ‏‮it‬‏ ‏‮sounds‬‏, ‏‮knock‬‏ ‏‮on‬‏ ‏‮the‬‏ ‏‮case‬‏.
       *[rustle] ‏‮Play‬‏ ‏‮it‬‏, ‏‮and‬‏ ‏‮as‬‏ ‏‮soon‬‏ ‏‮as‬‏ ‏‮it‬‏ ‏‮sounds‬‏, ‏‮rustle‬‏ ‏‮paper‬‏ ‏‮or‬‏ ‏‮jingle‬‏ ‏‮keys‬‏.
    }
recording-do-noise-now =
    { $noise ->
        [talk] ‏‮Now‬‏ ‏‮talk‬‏ ‏‮in‬‏ ‏‮a‬‏ ‏‮normal‬‏ ‏‮voice‬‏ ‏‮while‬‏ ‏‮it‬‏ ‏‮rings‬‏.
        [clap] ‏‮Now‬‏ ‏‮clap‬‏ ‏‮your‬‏ ‏‮hands‬‏ ‏‮twice‬‏ ‏‮while‬‏ ‏‮it‬‏ ‏‮rings‬‏.
        [knock] ‏‮Now‬‏ ‏‮knock‬‏ ‏‮on‬‏ ‏‮the‬‏ ‏‮case‬‏ ‏‮while‬‏ ‏‮it‬‏ ‏‮rings‬‏.
       *[rustle] ‏‮Now‬‏ ‏‮rustle‬‏ ‏‮paper‬‏ ‏‮or‬‏ ‏‮jingle‬‏ ‏‮keys‬‏ ‏‮while‬‏ ‏‮it‬‏ ‏‮rings‬‏.
    }
recording-do-pin-ready = ‏‮Put‬‏ ‏‮the‬‏ ‏‮lever‬‏ ‏‮on‬‏ ‏‮a‬‏ ‏‮pin‬‏ ‏‮of‬‏ { $key } ‏‮and‬‏ ‏‮tap‬‏ ‏‮Ready‬‏. ‏‮Then‬‏ ‏‮strike‬‏ ‏‮and‬‏ ‏‮turn‬‏ ‏‮as‬‏ ‏‮you‬‏ ‏‮normally‬‏ ‏‮tune‬‏.
recording-do-pin = ‏‮Strike‬‏ ‏‮and‬‏ ‏‮turn‬‏ ‏‮as‬‏ ‏‮you‬‏ ‏‮normally‬‏ ‏‮do‬‏. ‏‮Tap‬‏ ‏‮Done‬‏ ‏‮when‬‏ ‏‮it's‬‏ ‏‮in‬‏ ‏‮tune‬‏.
recording-listen = ‏‮Tap‬‏ ‏‮Listen‬‏ ‏‮first‬‏.
recording-no-dampers = ‏‮The‬‏ ‏‮dampers‬‏ ‏‮weren't‬‏ ‏‮heard‬‏. ‏‮Hold‬‏ ‏‮the‬‏ ‏‮key‬‏ ‏‮until‬‏ ‏‮it‬‏ ‏‮says‬‏ ‏‮to‬‏ ‏‮let‬‏ ‏‮go‬‏.
recording-too-loud = ‏‮Too‬‏ ‏‮loud‬‏ ‏‮for‬‏ ‏‮the‬‏ ‏‮microphone‬‏. ‏‮Play‬‏ ‏‮it‬‏ ‏‮softer‬‏, ‏‮or‬‏ ‏‮move‬‏ ‏‮further‬‏ ‏‮away‬‏.
recording-too-quiet = ‏‮Too‬‏ ‏‮quiet‬‏ ‏‮to‬‏ ‏‮measure‬‏. ‏‮Play‬‏ ‏‮it‬‏ ‏‮firmer‬‏, ‏‮or‬‏ ‏‮move‬‏ ‏‮closer‬‏.
recording-not-clear = { $keys } ‏‮didn't‬‏ ‏‮read‬‏ ‏‮clearly‬‏. ‏‮Play‬‏ ‏‮it‬‏ ‏‮again‬‏ ‏‮and‬‏ ‏‮let‬‏ ‏‮it‬‏ ‏‮ring‬‏.
recording-other-key = ‏‮That‬‏ ‏‮sounded‬‏ ‏‮like‬‏ { $heard }. ‏‮Play‬‏ { $keys }.
recording-got = ‏‮Got‬‏ { $keys }.
recording-got-unsure = ‏‮Got‬‏ { $keys }, ‏‮marked‬‏ ‏‮as‬‏ ‏‮not‬‏ ‏‮sure‬‏.
recording-no-session = ‏‮No‬‏ ‏‮session‬‏ ‏‮yet‬‏
recording-session = ‏‮Session‬‏ { $day }, { $n } ‏‮of‬‏ { $of } ‏‮parts‬‏ ‏‮done‬‏
recording-start = ‏‮Starting‬‏ ‏‮a‬‏ ‏‮part‬‏ ‏‮starts‬‏ ‏‮a‬‏ ‏‮session‬‏. ‏‮Each‬‏ ‏‮part‬‏ ‏‮is‬‏ ‏‮saved‬‏ ‏‮as‬‏ ‏‮you‬‏ ‏‮go‬‏, ‏‮so‬‏ ‏‮you‬‏ ‏‮can‬‏ ‏‮stop‬‏ ‏‮and‬‏ ‏‮come‬‏ ‏‮back‬‏.
takes =
    { $count ->
        [one] { $count } ‏‮take‬‏
       *[other] { $count } ‏‮takes‬‏
    }
recording-left-seconds = { $part }, { $n } ‏‮of‬‏ { $of }, ‏‮about‬‏ { $seconds } ‏‮s‬‏ ‏‮left‬‏
recording-left-minutes = { $part }, { $n } ‏‮of‬‏ { $of }, ‏‮about‬‏ { $minutes } ‏‮min‬‏ ‏‮left‬‏
recording-countdown = { $seconds } ‏‮s‬‏
tab-today = ‏‮Today‬‏
tab-sweep = ‏‮Sweep‬‏
tab-tune = ‏‮Tune‬‏
tab-check = ‏‮Check‬‏
tab-octave = ‏‮Octave‬‏
tab-client = ‏‮Client‬‏
tuning-leave = ‏‮Leave‬‏ ‏‮the‬‏ ‏‮tuning‬‏
today-go-on = ‏‮Go‬‏ ‏‮on‬‏ ‏‮tuning‬‏
today-visit = ‏‮Notes‬‏, ‏‮photos‬‏ ‏‮and‬‏ ‏‮invoice‬‏
today-start = ‏‮Start‬‏ ‏‮tuning‬‏
today-all-due = ‏‮Everyone‬‏ ‏‮who‬‏ ‏‮is‬‏ ‏‮due‬‏
today-unpaid = ‏‮Waiting‬‏ ‏‮for‬‏ ‏‮payment‬‏
today-lately = ‏‮Lately‬‏
today-all-activity = ‏‮Everything‬‏ ‏‮you‬‏ ‏‮did‬‏
shared-test-piano = ‏‮Test‬‏ ‏‮piano‬‏
shared-settings = ‏‮Settings‬‏
shared-tuning-plan = ‏‮Tuning‬‏ ‏‮plan‬‏
shared-key-down = ‏‮Key‬‏ ‏‮down‬‏
shared-key-up = ‏‮Key‬‏ ‏‮up‬‏
shared-ok = ‏‮OK‬‏
shared-check = ‏‮Check‬‏
shared-done = ‏‮Done‬‏
shared-usual-settings = ‏‮Usual‬‏ ‏‮settings‬‏
shared-advanced = ‏‮Advanced‬‏
shared-grand = ‏‮Grand‬‏
shared-upright = ‏‮Upright‬‏
shared-a4 = { KEY("A4") }
shared-hertz = ‏‮Hz‬‏
sweep-methods = ‏‮Methods‬‏
sweep-restart = ‏‮Restart‬‏
sweep-skip = ‏‮Skip‬‏ ‏‮key‬‏
sweep-before = ‏‮Before‬‏ ‏‮tuning‬‏
sweep-after = ‏‮After‬‏ ‏‮tuning‬‏
sweep-this-key = ‏‮Strike‬‏ ‏‮this‬‏ ‏‮key‬‏
sweep-tries = ‏‮Tries‬‏
sweep-partials = ‏‮Partials‬‏
sweep-stiffness-label = ‏‮Stiffness‬‏
sweep-last-key = ‏‮Last‬‏ ‏‮key‬‏
sweep-level = ‏‮How‬‏ ‏‮loud‬‏ ‏‮the‬‏ ‏‮microphone‬‏ ‏‮hears‬‏ ‏‮the‬‏ ‏‮room‬‏
sweep-keys = ‏‮Keys‬‏
sweep-keys-drawing = ‏‮Keys‬‏ ‏‮read‬‏ ‏‮in‬‏ ‏‮this‬‏ ‏‮pass‬‏. ‏‮Tap‬‏ ‏‮a‬‏ ‏‮key‬‏ ‏‮to‬‏ ‏‮go‬‏ ‏‮to‬‏ ‏‮it‬‏, ‏‮or‬‏ ‏‮slide‬‏ ‏‮along‬‏ ‏‮to‬‏ ‏‮the‬‏ ‏‮one‬‏ ‏‮you‬‏ ‏‮want‬‏
sweep-time = ‏‮Time‬‏
sweep-strikes-per-key = ‏‮Strikes‬‏ ‏‮per‬‏ ‏‮key‬‏
sweep-redo-weak = ‏‮Redo‬‏ ‏‮weak‬‏ ‏‮keys‬‏
sweep-stiffness-title = ‏‮Stiffness‬‏ ‏‮of‬‏ ‏‮each‬‏ ‏‮string‬‏
sweep-stiffness-drawing = ‏‮Measured‬‏ ‏‮stiffness‬‏ ‏‮of‬‏ ‏‮each‬‏ ‏‮string‬‏ ‏‮and‬‏ ‏‮the‬‏ ‏‮line‬‏ ‏‮through‬‏ ‏‮them‬‏
sweep-curve = ‏‮Tuning‬‏ ‏‮curve‬‏
sweep-curve-drawing = ‏‮The‬‏ ‏‮tuning‬‏ ‏‮curve‬‏ ‏‮worked‬‏ ‏‮out‬‏ ‏‮from‬‏ ‏‮this‬‏ ‏‮piano‬‏ ‏‮so‬‏ ‏‮far‬‏
sweep-lock = ‏‮Lock‬‏ ‏‮curve‬‏
sweep-unlock = ‏‮Unlock‬‏
tune-sweep-first = ‏‮Sweep‬‏ ‏‮the‬‏ ‏‮piano‬‏ ‏‮first‬‏
tune-skip-sweep = ‏‮Tune‬‏ ‏‮without‬‏ ‏‮it‬‏ ‏‮this‬‏ ‏‮visit‬‏
tune-previous-step = ‏‮Previous‬‏ ‏‮step‬‏
tune-next-step = ‏‮Next‬‏ ‏‮step‬‏
tune-stop-following = ‏‮Stop‬‏ ‏‮following‬‏
tune-dial = ‏‮How‬‏ ‏‮far‬‏ ‏‮off‬‏ ‏‮the‬‏ ‏‮note‬‏ ‏‮is‬‏, ‏‮from‬‏ ‏‮flat‬‏ ‏‮on‬‏ ‏‮the‬‏ ‏‮left‬‏ ‏‮to‬‏ ‏‮sharp‬‏ ‏‮on‬‏ ‏‮the‬‏ ‏‮right‬‏
tune-show-trace = ‏‮Trace‬‏
tune-show-beats = ‏‮Beats‬‏
tune-trace-small = ‏‮Cents‬‏ ‏‮of‬‏ ‏‮this‬‏ ‏‮key‬‏ ‏‮over‬‏ ‏‮the‬‏ ‏‮last‬‏ ‏‮six‬‏ ‏‮seconds‬‏. ‏‮Tap‬‏ ‏‮to‬‏ ‏‮enlarge‬‏
tune-beats-small = ‏‮The‬‏ ‏‮strings‬‏ ‏‮of‬‏ ‏‮this‬‏ ‏‮key‬‏ ‏‮beating‬‏ ‏‮against‬‏ ‏‮each‬‏ ‏‮other‬‏. ‏‮Tap‬‏ ‏‮to‬‏ ‏‮enlarge‬‏
tune-unison = ‏‮Unison‬‏
tune-target = ‏‮Target‬‏
tune-ring = ‏‮Ring‬‏
tune-visit = ‏‮This‬‏ ‏‮visit‬‏
tune-keyboard = ‏‮The‬‏ ‏‮keyboard‬‏, ‏‮each‬‏ ‏‮key‬‏ ‏‮coloured‬‏ ‏‮by‬‏ ‏‮how‬‏ ‏‮close‬‏ ‏‮it‬‏ ‏‮is‬‏. ‏‮Tap‬‏ ‏‮a‬‏ ‏‮key‬‏ ‏‮to‬‏ ‏‮pick‬‏ ‏‮it‬‏, ‏‮or‬‏ ‏‮slide‬‏ ‏‮along‬‏ ‏‮to‬‏ ‏‮the‬‏ ‏‮one‬‏ ‏‮you‬‏ ‏‮want‬‏
tune-graph-curve = ‏‮Curve‬‏
tune-graph-curve-drawing = ‏‮Each‬‏ ‏‮key's‬‏ ‏‮latest‬‏ ‏‮reading‬‏ ‏‮against‬‏ ‏‮this‬‏ ‏‮piano's‬‏ ‏‮curve‬‏
tune-graph-key = ‏‮Key‬‏
tune-graph-key-empty = ‏‮No‬‏ ‏‮strikes‬‏ ‏‮of‬‏ ‏‮this‬‏ ‏‮key‬‏ ‏‮yet‬‏
tune-graph-time = ‏‮Time‬‏
tune-graph-time-drawing = ‏‮How‬‏ ‏‮long‬‏ ‏‮each‬‏ ‏‮key‬‏ ‏‮took‬‏
tune-graph-spectrum = ‏‮Spectrum‬‏
tune-graph-spectrum-drawing = ‏‮How‬‏ ‏‮loud‬‏ ‏‮the‬‏ ‏‮sound‬‏ ‏‮is‬‏ ‏‮at‬‏ ‏‮each‬‏ ‏‮pitch‬‏, ‏‮with‬‏ ‏‮this‬‏ ‏‮key's‬‏ ‏‮partials‬‏ ‏‮marked‬‏
tune-graph-spectrogram = ‏‮Spectrogram‬‏
tune-graph-spectrogram-detail = ‏‮The‬‏ ‏‮last‬‏ ‏‮six‬‏ ‏‮seconds‬‏
tune-graph-spectrogram-drawing = ‏‮The‬‏ ‏‮sound‬‏ ‏‮of‬‏ ‏‮the‬‏ ‏‮last‬‏ ‏‮seconds‬‏ ‏‮by‬‏ ‏‮pitch‬‏, ‏‮beside‬‏ ‏‮a‬‏ ‏‮keyboard‬‏
tune-graph-partials = ‏‮Partials‬‏
tune-graph-partials-drawing = ‏‮The‬‏ ‏‮last‬‏ ‏‮strike's‬‏ ‏‮partials‬‏: ‏‮how‬‏ ‏‮loud‬‏ ‏‮each‬‏ ‏‮is‬‏, ‏‮and‬‏ ‏‮how‬‏ ‏‮far‬‏ ‏‮above‬‏ ‏‮its‬‏ ‏‮harmonic‬‏
tune-graph-stiffness = ‏‮Stiffness‬‏
tune-graph-stiffness-drawing = ‏‮Stiffness‬‏ ‏‮of‬‏ ‏‮each‬‏ ‏‮string‬‏, ‏‮and‬‏ ‏‮in‬‏ ‏‮dashes‬‏ ‏‮the‬‏ ‏‮tuning‬‏ ‏‮curve‬‏ ‏‮it‬‏ ‏‮leads‬‏ ‏‮to‬‏
tune-graph-sound = ‏‮Sound‬‏
tune-graph-sound-drawing = ‏‮The‬‏ ‏‮sound‬‏ ‏‮the‬‏ ‏‮microphone‬‏ ‏‮hears‬‏ ‏‮now‬‏
tune-graph-filtered = ‏‮One‬‏ ‏‮partial‬‏
tune-graph-filtered-drawing = ‏‮The‬‏ ‏‮sound‬‏ ‏‮around‬‏ ‏‮the‬‏ ‏‮partial‬‏ ‏‮being‬‏ ‏‮read‬‏, ‏‮all‬‏ ‏‮else‬‏ ‏‮left‬‏ ‏‮out‬‏
tune-graph-rises = ‏‮Strikes‬‏
tune-graph-rises-drawing = ‏‮How‬‏ ‏‮sharply‬‏ ‏‮the‬‏ ‏‮sound‬‏ ‏‮rises‬‏, ‏‮and‬‏ ‏‮in‬‏ ‏‮dashes‬‏ ‏‮the‬‏ ‏‮bar‬‏ ‏‮that‬‏ ‏‮counts‬‏ ‏‮as‬‏ ‏‮a‬‏ ‏‮strike‬‏
tune-graph-decisions = ‏‮Decisions‬‏
tune-graph-decisions-empty = ‏‮Nothing‬‏ ‏‮decided‬‏ ‏‮yet‬‏
tune-graph-trace = ‏‮Trace‬‏
tune-graph-trace-drawing = ‏‮Cents‬‏ ‏‮of‬‏ ‏‮this‬‏ ‏‮key‬‏ ‏‮over‬‏ ‏‮the‬‏ ‏‮last‬‏ ‏‮six‬‏ ‏‮seconds‬‏
tune-graph-beats = ‏‮Beats‬‏
tune-graph-beats-drawing = ‏‮The‬‏ ‏‮strings‬‏ ‏‮of‬‏ ‏‮this‬‏ ‏‮key‬‏ ‏‮beating‬‏ ‏‮against‬‏ ‏‮each‬‏ ‏‮other‬‏
check-upper = ‏‮Upper‬‏ ‏‮key‬‏
check-upper-drawing = ‏‮The‬‏ ‏‮two‬‏ ‏‮keys‬‏ ‏‮of‬‏ ‏‮this‬‏ ‏‮check‬‏. ‏‮Tap‬‏ ‏‮a‬‏ ‏‮key‬‏ ‏‮to‬‏ ‏‮make‬‏ ‏‮it‬‏ ‏‮the‬‏ ‏‮upper‬‏ ‏‮one‬‏, ‏‮or‬‏ ‏‮slide‬‏ ‏‮along‬‏ ‏‮to‬‏ ‏‮the‬‏ ‏‮one‬‏ ‏‮you‬‏ ‏‮want‬‏
check-interval-title = ‏‮Interval‬‏
check-interval-detail = ‏‮Strike‬‏ ‏‮both‬‏ ‏‮keys‬‏ ‏‮together‬‏
check-expected = ‏‮Expected‬‏
check-heard = ‏‮Heard‬‏
check-sure = ‏‮Sure‬‏
check-beating-drawing = ‏‮The‬‏ ‏‮shared‬‏ ‏‮partial‬‏ ‏‮of‬‏ ‏‮the‬‏ ‏‮two‬‏ ‏‮keys‬‏ ‏‮beating‬‏
check-gauge-drawing = ‏‮Heard‬‏ ‏‮beats‬‏ ‏‮against‬‏ ‏‮expected‬‏ ‏‮beats‬‏
check-visit = ‏‮Checks‬‏ ‏‮this‬‏ ‏‮visit‬‏
check-visit-detail = ‏‮Heard‬‏ ‏‮against‬‏ ‏‮expected‬‏
check-visit-drawing = ‏‮Every‬‏ ‏‮check‬‏ ‏‮of‬‏ ‏‮this‬‏ ‏‮visit‬‏
check-saved = ‏‮Saved‬‏ ‏‮checks‬‏
check-saved-why = ‏‮Every‬‏ ‏‮check‬‏ ‏‮is‬‏ ‏‮saved‬‏. ‏‮Tap‬‏ ‏‮one‬‏ ‏‮to‬‏ ‏‮hear‬‏ ‏‮it‬‏.
check-saved-empty = ‏‮No‬‏ ‏‮checks‬‏ ‏‮yet‬‏. ‏‮Strike‬‏ ‏‮two‬‏ ‏‮keys‬‏ ‏‮together‬‏ ‏‮here‬‏ ‏‮or‬‏ ‏‮on‬‏ ‏‮Tune‬‏.
octave-question = ‏‮Is‬‏ ‏‮an‬‏ ‏‮octave‬‏ ‏‮wide‬‏ ‏‮enough‬‏?
octave-how = ‏‮Strike‬‏ ‏‮two‬‏ ‏‮keys‬‏ ‏‮an‬‏ ‏‮octave‬‏ ‏‮apart‬‏, ‏‮both‬‏ ‏‮at‬‏ ‏‮once‬‏, ‏‮and‬‏ ‏‮let‬‏ ‏‮them‬‏ ‏‮ring‬‏. ‏‮The‬‏ ‏‮app‬‏ ‏‮hears‬‏ ‏‮which‬‏ ‏‮octave‬‏ ‏‮it‬‏ ‏‮is‬‏, ‏‮so‬‏ ‏‮there‬‏ ‏‮is‬‏ ‏‮nothing‬‏ ‏‮to‬‏ ‏‮pick‬‏ ‏‮first‬‏.
octave-start-drawing = ‏‮A‬‏ ‏‮keyboard‬‏ ‏‮with‬‏ { KEY("A3") } ‏‮and‬‏ { KEY("A4") } ‏‮lit‬‏, ‏‮an‬‏ ‏‮octave‬‏ ‏‮to‬‏ ‏‮start‬‏ ‏‮with‬‏
octave-start = { KEY("A3") } ‏‮with‬‏ { KEY("A4") } ‏‮is‬‏ ‏‮a‬‏ ‏‮good‬‏ ‏‮one‬‏ ‏‮to‬‏ ‏‮start‬‏ ‏‮with‬‏.
octave-what = ‏‮What‬‏ ‏‮you'll‬‏ ‏‮see‬‏
octave-on-tune = ‏‮On‬‏ ‏‮Tune‬‏ ‏‮it‬‏ ‏‮works‬‏ ‏‮too‬‏: ‏‮strike‬‏ ‏‮an‬‏ ‏‮octave‬‏ ‏‮there‬‏ ‏‮and‬‏ ‏‮this‬‏ ‏‮page‬‏ ‏‮opens‬‏ ‏‮by‬‏ ‏‮itself‬‏.
octave-width-label = ‏‮Width‬‏
octave-types-drawing = ‏‮Where‬‏ ‏‮this‬‏ ‏‮octave‬‏ ‏‮sits‬‏ ‏‮between‬‏ ‏‮the‬‏ ‏‮pure‬‏ ‏‮octave‬‏ ‏‮types‬‏
octave-pairs = ‏‮Matching‬‏ ‏‮partials‬‏
octave-beats = ‏‮Beats‬‏
octave-beats-drawing = ‏‮The‬‏ ‏‮octave‬‏ ‏‮beating‬‏
octave-session = ‏‮Octaves‬‏ ‏‮this‬‏ ‏‮session‬‏
octave-session-empty = ‏‮None‬‏ ‏‮yet‬‏
client-self-check = ‏‮Self‬‏-‏‮check‬‏
client-show = ‏‮Show‬‏ ‏‮the‬‏ ‏‮client‬‏
client-empty = ‏‮Nothing‬‏ ‏‮to‬‏ ‏‮show‬‏ ‏‮yet‬‏
client-empty-why = ‏‮Sweep‬‏ ‏‮the‬‏ ‏‮piano‬‏ ‏‮before‬‏ ‏‮and‬‏ ‏‮after‬‏ ‏‮tuning‬‏ ‏‮to‬‏ ‏‮see‬‏ ‏‮the‬‏ ‏‮difference‬‏ ‏‮here‬‏.
client-before = ‏‮Before‬‏
client-after = ‏‮After‬‏
client-both = ‏‮Both‬‏
client-visit = ‏‮Visit‬‏
client-curve = ‏‮Each‬‏ ‏‮key‬‏ ‏‮against‬‏ ‏‮this‬‏ ‏‮piano's‬‏ ‏‮own‬‏ ‏‮curve‬‏
client-curve-drawing = ‏‮How‬‏ ‏‮far‬‏ ‏‮each‬‏ ‏‮key‬‏ ‏‮was‬‏ ‏‮from‬‏ ‏‮the‬‏ ‏‮curve‬‏ ‏‮before‬‏ ‏‮and‬‏ ‏‮after‬‏ ‏‮tuning‬‏
client-keyboard = ‏‮Tap‬‏ ‏‮a‬‏ ‏‮key‬‏ ‏‮to‬‏ ‏‮hear‬‏ ‏‮it‬‏ ‏‮before‬‏ ‏‮and‬‏ ‏‮after‬‏
client-in-tune = ‏‮In‬‏ ‏‮tune‬‏
client-clean-unisons = ‏‮Clean‬‏ ‏‮unisons‬‏
self-check-stop = ‏‮Stop‬‏
self-check-drawing = ‏‮Where‬‏ ‏‮the‬‏ ‏‮key‬‏ ‏‮is‬‏ ‏‮on‬‏ ‏‮the‬‏ ‏‮piano‬‏
self-check-skip = ‏‮Skip‬‏ ‏‮this‬‏ ‏‮key‬‏
self-check-results = ‏‮Results‬‏
self-check-results-empty = ‏‮No‬‏ ‏‮results‬‏
self-check-send = ‏‮Send‬‏ ‏‮it‬‏ ‏‮to‬‏ ‏‮your‬‏ ‏‮tuner‬‏
self-check-send-why = ‏‮This‬‏ ‏‮makes‬‏ ‏‮a‬‏ ‏‮file‬‏ ‏‮with‬‏ ‏‮the‬‏ ‏‮results‬‏ ‏‮and‬‏ ‏‮the‬‏ ‏‮sound‬‏ ‏‮of‬‏ ‏‮each‬‏ ‏‮key‬‏, ‏‮to‬‏ ‏‮send‬‏ ‏‮by‬‏ ‏‮mail‬‏ ‏‮or‬‏ ‏‮in‬‏ ‏‮a‬‏ ‏‮chat‬‏.
pianos-title = ‏‮Pianos‬‏
pianos-new = ‏‮New‬‏ ‏‮piano‬‏
pianos-new-visit = ‏‮Start‬‏ ‏‮a‬‏ ‏‮new‬‏ ‏‮visit‬‏
pianos-new-visit-why = ‏‮Before‬‏ ‏‮and‬‏ ‏‮after‬‏ ‏‮begin‬‏ ‏‮again‬‏. ‏‮The‬‏ ‏‮tuning‬‏ ‏‮curve‬‏ ‏‮carries‬‏ ‏‮over‬‏.
pianos-start-visit = ‏‮Start‬‏ ‏‮the‬‏ ‏‮visit‬‏
pianos-keep-visit = ‏‮Keep‬‏ ‏‮this‬‏ ‏‮visit‬‏
pianos-go-on = ‏‮Go‬‏ ‏‮on‬‏ ‏‮with‬‏ ‏‮the‬‏ ‏‮last‬‏ ‏‮visit‬‏ ‏‮instead‬‏
pianos-visit = ‏‮This‬‏ ‏‮visit‬‏
pianos-settings = ‏‮Piano‬‏ ‏‮settings‬‏
pianos-find = ‏‮Find‬‏
pianos-find-example = ‏‮Piano‬‏ ‏‮or‬‏ ‏‮client‬‏
pianos-self-check = ‏‮Open‬‏ ‏‮a‬‏ ‏‮client's‬‏ ‏‮self‬‏-‏‮check‬‏
pianos-open = ‏‮Open‬‏ ‏‮another‬‏ ‏‮piano‬‏
pianos-empty = ‏‮No‬‏ ‏‮other‬‏ ‏‮pianos‬‏ ‏‮yet‬‏
pianos-not-found = ‏‮No‬‏ ‏‮piano‬‏ ‏‮by‬‏ ‏‮that‬‏ ‏‮name‬‏
new-piano-title = ‏‮New‬‏ ‏‮piano‬‏
new-piano-plain = ‏‮The‬‏ ‏‮lowest‬‏ ‏‮string‬‏ ‏‮of‬‏ ‏‮bare‬‏ ‏‮wire‬‏, ‏‮just‬‏ ‏‮above‬‏ ‏‮the‬‏ ‏‮copper‬‏-‏‮wound‬‏ ‏‮ones‬‏. ‏‮If‬‏ ‏‮you‬‏ ‏‮aren't‬‏ ‏‮sure‬‏, ‏‮the‬‏ ‏‮app‬‏ ‏‮finds‬‏ ‏‮it‬‏ ‏‮when‬‏ ‏‮you‬‏ ‏‮sweep‬‏ ‏‮the‬‏ ‏‮piano‬‏.
new-piano-name = ‏‮Name‬‏
new-piano-name-example = ‏‮Client‬‏, ‏‮room‬‏, ‏‮model‬‏
new-piano-client = ‏‮Client‬‏
new-piano-add = ‏‮Add‬‏ ‏‮piano‬‏
clients-title = ‏‮Clients‬‏
clients-new = ‏‮New‬‏ ‏‮client‬‏
clients-empty = ‏‮No‬‏ ‏‮clients‬‏ ‏‮yet‬‏
clients-empty-why = ‏‮Add‬‏ ‏‮one‬‏ ‏‮with‬‏ ‏‮the‬‏ ‏‮plus‬‏. ‏‮Their‬‏ ‏‮pianos‬‏, ‏‮visits‬‏ ‏‮and‬‏ ‏‮notes‬‏ ‏‮then‬‏ ‏‮stay‬‏ ‏‮together‬‏ ‏‮here‬‏.
clients-find = ‏‮Find‬‏
clients-find-example = ‏‮Name‬‏, ‏‮address‬‏ ‏‮or‬‏ ‏‮piano‬‏
clients-not-found = ‏‮Nobody‬‏ ‏‮by‬‏ ‏‮that‬‏ ‏‮name‬‏
client-info-edit = ‏‮Edit‬‏
client-info-no-ways = ‏‮No‬‏ ‏‮phone‬‏ ‏‮number‬‏, ‏‮email‬‏ ‏‮or‬‏ ‏‮address‬‏ ‏‮yet‬‏
client-info-pianos = ‏‮Pianos‬‏
client-info-no-pianos = ‏‮No‬‏ ‏‮pianos‬‏ ‏‮yet‬‏
client-info-add-piano = ‏‮Add‬‏ ‏‮a‬‏ ‏‮piano‬‏
client-info-visits = ‏‮Visits‬‏ ‏‮and‬‏ ‏‮notes‬‏
client-info-no-visits = ‏‮No‬‏ ‏‮visits‬‏ ‏‮yet‬‏
client-edit-name = ‏‮Name‬‏
client-edit-phone = ‏‮Phone‬‏
client-edit-email = ‏‮Email‬‏
client-edit-address = ‏‮Address‬‏
client-edit-note = ‏‮Notes‬‏
client-edit-note-example = ‏‮Door‬‏ ‏‮code‬‏, ‏‮parking‬‏, ‏‮pets‬‏
client-edit-add = ‏‮Add‬‏ ‏‮client‬‏
client-edit-delete = ‏‮Delete‬‏ ‏‮this‬‏ ‏‮client‬‏
client-edit-delete-why = ‏‮Their‬‏ ‏‮details‬‏ ‏‮go‬‏ ‏‮from‬‏ ‏‮all‬‏ ‏‮your‬‏ ‏‮devices‬‏. ‏‮Their‬‏ ‏‮pianos‬‏ ‏‮stay‬‏, ‏‮with‬‏ ‏‮every‬‏ ‏‮visit‬‏ ‏‮and‬‏ ‏‮strike‬‏, ‏‮and‬‏ ‏‮belong‬‏ ‏‮to‬‏ ‏‮nobody‬‏ ‏‮then‬‏. ‏‮Their‬‏ ‏‮invoices‬‏ ‏‮stay‬‏ ‏‮too‬‏.
client-edit-delete-yes = ‏‮Delete‬‏ ‏‮the‬‏ ‏‮client‬‏
client-edit-keep = ‏‮Keep‬‏
card-look = ‏‮Open‬‏ ‏‮it‬‏ ‏‮without‬‏ ‏‮a‬‏ ‏‮new‬‏ ‏‮visit‬‏
card-client = ‏‮Client‬‏
card-whose = ‏‮Client‬‏
card-open-client = ‏‮Open‬‏ ‏‮this‬‏ ‏‮client‬‏
card-new-client = ‏‮New‬‏ ‏‮client‬‏
card-visits = ‏‮Visits‬‏ ‏‮and‬‏ ‏‮notes‬‏
card-photos = ‏‮Photos‬‏
card-next = ‏‮Next‬‏ ‏‮tuning‬‏
card-next-why = ‏‮Without‬‏ ‏‮a‬‏ ‏‮day‬‏ ‏‮of‬‏ ‏‮its‬‏ ‏‮own‬‏, ‏‮the‬‏ ‏‮next‬‏ ‏‮tuning‬‏ ‏‮is‬‏ ‏‮due‬‏ ‏‮that‬‏ ‏‮many‬‏ ‏‮months‬‏ ‏‮after‬‏ ‏‮the‬‏ ‏‮last‬‏ ‏‮one‬‏.
card-every = ‏‮Tune‬‏
card-tuned-before = ‏‮Last‬‏ ‏‮tuned‬‏ ‏‮before‬‏ ‏‮this‬‏ ‏‮app‬‏
card-no-day = ‏‮Not‬‏ ‏‮known‬‏
card-next-day = ‏‮Next‬‏ ‏‮tuning‬‏ ‏‮on‬‏
card-next-by-months = ‏‮Goes‬‏ ‏‮by‬‏ ‏‮the‬‏ ‏‮months‬‏
card-piano = ‏‮Piano‬‏
card-maker = ‏‮Make‬‏ ‏‮and‬‏ ‏‮model‬‏
card-maker-example = ‏‮Yamaha‬‏ ‏‮U‬‏1
card-serial = ‏‮Serial‬‏ ‏‮number‬‏
card-year = ‏‮Year‬‏ ‏‮built‬‏
card-place = ‏‮Where‬‏ ‏‮it‬‏ ‏‮stands‬‏
card-place-example = ‏‮Living‬‏ ‏‮room‬‏
visit-note = ‏‮Service‬‏ ‏‮notes‬‏
visit-note-example = ‏‮What‬‏ ‏‮you‬‏ ‏‮found‬‏ ‏‮and‬‏ ‏‮what‬‏ ‏‮you‬‏ ‏‮did‬‏
visit-tuned = ‏‮Counts‬‏ ‏‮as‬‏ ‏‮a‬‏ ‏‮tuning‬‏
visit-tuned-why = ‏‮Decided‬‏ ‏‮by‬‏ ‏‮how‬‏ ‏‮many‬‏ ‏‮keys‬‏ ‏‮you‬‏ ‏‮struck‬‏, ‏‮until‬‏ ‏‮you‬‏ ‏‮say‬‏ ‏‮so‬‏ ‏‮yourself‬‏. ‏‮The‬‏ ‏‮next‬‏ ‏‮tuning‬‏ ‏‮is‬‏ ‏‮counted‬‏ ‏‮from‬‏ ‏‮here‬‏.
visit-parts-label = ‏‮The‬‏ ‏‮parts‬‏ ‏‮of‬‏ ‏‮the‬‏ ‏‮piano‬‏. ‏‮Tap‬‏ ‏‮one‬‏ ‏‮to‬‏ ‏‮say‬‏ ‏‮how‬‏ ‏‮you‬‏ ‏‮found‬‏ ‏‮it‬‏.
visit-parts-why = ‏‮Tap‬‏ ‏‮a‬‏ ‏‮part‬‏ ‏‮to‬‏ ‏‮say‬‏ ‏‮how‬‏ ‏‮you‬‏ ‏‮found‬‏ ‏‮it‬‏, ‏‮or‬‏ ‏‮to‬‏ ‏‮add‬‏ ‏‮a‬‏ ‏‮photo‬‏.
visit-checklist = ‏‮Checklist‬‏
visit-photos = ‏‮Photos‬‏
visit-photos-none = ‏‮No‬‏ ‏‮photos‬‏ ‏‮from‬‏ ‏‮this‬‏ ‏‮visit‬‏ ‏‮yet‬‏
inspection-title = ‏‮Inspection‬‏
inspection-measured = ‏‮What‬‏ ‏‮the‬‏ ‏‮strikes‬‏ ‏‮say‬‏
inspection-measured-none = ‏‮Pitch‬‏, ‏‮unisons‬‏ ‏‮and‬‏ ‏‮tuning‬‏ ‏‮pins‬‏ ‏‮are‬‏ ‏‮checked‬‏ ‏‮by‬‏ ‏‮themselves‬‏ ‏‮once‬‏ ‏‮you‬‏ ‏‮have‬‏ ‏‮struck‬‏ ‏‮a‬‏ ‏‮few‬‏ ‏‮keys‬‏ ‏‮at‬‏ ‏‮this‬‏ ‏‮visit‬‏.
inspection-parts = ‏‮Part‬‏ ‏‮by‬‏ ‏‮part‬‏
part-note = ‏‮Note‬‏
part-note-example = ‏‮What‬‏ ‏‮you‬‏ ‏‮found‬‏, ‏‮and‬‏ ‏‮what‬‏ ‏‮to‬‏ ‏‮do‬‏ ‏‮about‬‏ ‏‮it‬‏
part-photos = ‏‮Photos‬‏
part-photos-none = ‏‮No‬‏ ‏‮photos‬‏ ‏‮yet‬‏
photo-take = ‏‮Take‬‏ ‏‮a‬‏ ‏‮photo‬‏
photo-choose = ‏‮Choose‬‏ ‏‮photos‬‏
photo-of = ‏‮What‬‏ ‏‮it‬‏ ‏‮shows‬‏
photo-note = ‏‮Note‬‏
photo-delete = ‏‮Delete‬‏ ‏‮photo‬‏
photo-delete-why = ‏‮It‬‏ ‏‮goes‬‏ ‏‮from‬‏ ‏‮all‬‏ ‏‮your‬‏ ‏‮devices‬‏, ‏‮and‬‏ ‏‮can't‬‏ ‏‮be‬‏ ‏‮brought‬‏ ‏‮back‬‏.
photo-delete-yes = ‏‮Delete‬‏ ‏‮photo‬‏
photo-keep = ‏‮Keep‬‏ ‏‮it‬‏
due-title = ‏‮Due‬‏ ‏‮for‬‏ ‏‮a‬‏ ‏‮tuning‬‏
due-empty = ‏‮Nobody‬‏ ‏‮is‬‏ ‏‮due‬‏ ‏‮yet‬‏
due-empty-why = ‏‮Clients‬‏ ‏‮show‬‏ ‏‮up‬‏ ‏‮here‬‏ ‏‮when‬‏ ‏‮it‬‏ ‏‮is‬‏ ‏‮time‬‏ ‏‮to‬‏ ‏‮tune‬‏ ‏‮their‬‏ ‏‮pianos‬‏ ‏‮again‬‏.
due-now = ‏‮Due‬‏ ‏‮now‬‏
due-none-now = ‏‮Nobody‬‏
due-soon = ‏‮In‬‏ ‏‮the‬‏ ‏‮next‬‏ ‏‮two‬‏ ‏‮months‬‏
due-none-soon = ‏‮Nobody‬‏
due-remind = ‏‮Remind‬‏ ‏‮me‬‏ ‏‮on‬‏ ‏‮this‬‏ ‏‮device‬‏
due-remind-why = ‏‮At‬‏ 9 ‏‮in‬‏ ‏‮the‬‏ ‏‮morning‬‏ ‏‮of‬‏ ‏‮the‬‏ ‏‮day‬‏ ‏‮a‬‏ ‏‮client‬‏ ‏‮is‬‏ ‏‮due‬‏, ‏‮also‬‏ ‏‮when‬‏ ‏‮the‬‏ ‏‮app‬‏ ‏‮is‬‏ ‏‮closed‬‏.
due-remind-refused = ‏‮Open‬‏ ‏‮Piano‬‏ ‏‮Tuner‬‏ ‏‮isn't‬‏ ‏‮allowed‬‏ ‏‮to‬‏ ‏‮show‬‏ ‏‮notifications‬‏. ‏‮Allow‬‏ ‏‮them‬‏ ‏‮in‬‏ ‏‮your‬‏ ‏‮device's‬‏ ‏‮settings‬‏, ‏‮then‬‏ ‏‮turn‬‏ ‏‮this‬‏ ‏‮on‬‏ ‏‮again‬‏.
due-usual = ‏‮Usual‬‏ ‏‮time‬‏ ‏‮between‬‏ ‏‮tunings‬‏
due-usual-why = ‏‮A‬‏ ‏‮piano‬‏ ‏‮can‬‏ ‏‮have‬‏ ‏‮another‬‏ ‏‮time‬‏, ‏‮set‬‏ ‏‮on‬‏ ‏‮its‬‏ ‏‮own‬‏ ‏‮page‬‏.
reminder-letter = ‏‮Message‬‏
reminder-no-ways = ‏‮No‬‏ ‏‮phone‬‏ ‏‮number‬‏ ‏‮or‬‏ ‏‮email‬‏ ‏‮for‬‏ ‏‮this‬‏ ‏‮client‬‏ ‏‮yet‬‏
reminder-later = ‏‮Remind‬‏ ‏‮me‬‏ ‏‮later‬‏
reminder-card = ‏‮Open‬‏ ‏‮this‬‏ ‏‮piano's‬‏ ‏‮page‬‏
activity-title = ‏‮Activity‬‏
activity-empty = ‏‮Nothing‬‏ ‏‮yet‬‏
piano-settings-title = ‏‮Piano‬‏ ‏‮settings‬‏
piano-settings-this = ‏‮This‬‏ ‏‮piano‬‏
piano-settings-name = ‏‮Name‬‏
piano-settings-kind = ‏‮Kind‬‏
piano-settings-lowest-plain = ‏‮Lowest‬‏ ‏‮plain‬‏ ‏‮string‬‏
piano-settings-tuning = ‏‮Tuning‬‏
piano-settings-methods = ‏‮Tuning‬‏ ‏‮methods‬‏
piano-settings-plan = ‏‮Tuning‬‏ ‏‮plan‬‏
piano-settings-last-tuning = ‏‮What‬‏ ‏‮the‬‏ ‏‮last‬‏ ‏‮tuner‬‏ ‏‮used‬‏
piano-settings-strikes = ‏‮Its‬‏ ‏‮strikes‬‏
piano-settings-export = ‏‮Export‬‏ ‏‮this‬‏ ‏‮piano‬‏
piano-settings-move = ‏‮Move‬‏ ‏‮strikes‬‏ ‏‮to‬‏ ‏‮another‬‏ ‏‮piano‬‏
move-strikes-title = ‏‮Move‬‏ ‏‮strikes‬‏
move-strikes-empty = ‏‮Nothing‬‏ ‏‮to‬‏ ‏‮move‬‏
move-strikes-stay = ‏‮They‬‏ ‏‮belong‬‏ ‏‮to‬‏ ‏‮this‬‏ ‏‮piano‬‏
move-strikes-to = ‏‮Move‬‏ ‏‮them‬‏ ‏‮to‬‏
move-strikes-piano = ‏‮Piano‬‏
move-strikes-move = ‏‮Move‬‏ ‏‮strikes‬‏
methods-title = ‏‮Tuning‬‏ ‏‮methods‬‏
methods-drawing = ‏‮Every‬‏ ‏‮tuning‬‏ ‏‮curve‬‏ ‏‮to‬‏ ‏‮choose‬‏ ‏‮from‬‏, ‏‮the‬‏ ‏‮chosen‬‏ ‏‮one‬‏ ‏‮heavy‬‏
methods-curve = ‏‮Tuning‬‏ ‏‮curve‬‏
methods-curve-why = ‏‮Where‬‏ ‏‮every‬‏ ‏‮key‬‏ ‏‮should‬‏ ‏‮be‬‏. ‏‮The‬‏ ‏‮methods‬‏ ‏‮all‬‏ ‏‮read‬‏ ‏‮the‬‏ ‏‮same‬‏ ‏‮saved‬‏ ‏‮strikes‬‏, ‏‮so‬‏ ‏‮switching‬‏ ‏‮changes‬‏ ‏‮no‬‏ ‏‮measurement‬‏ ‏‮and‬‏ ‏‮needs‬‏ ‏‮no‬‏ ‏‮new‬‏ ‏‮sweep‬‏.
methods-show-sweep = ‏‮Show‬‏ ‏‮this‬‏ ‏‮sweep‬‏
stiffness-title = ‏‮String‬‏ ‏‮stiffness‬‏
stiffness-keyboard = ‏‮Over‬‏ ‏‮the‬‏ ‏‮keyboard‬‏
stiffness-string = ‏‮Of‬‏ ‏‮one‬‏ ‏‮string‬‏
stiffness-fit = ‏‮Fit‬‏
plan-pitch-raise = ‏‮Pitch‬‏ ‏‮raise‬‏
plan-order = ‏‮Tuning‬‏ ‏‮order‬‏
plan-temperament = ‏‮Temperament‬‏
steps-empty = ‏‮Pick‬‏ ‏‮a‬‏ ‏‮tuning‬‏ ‏‮order‬‏ ‏‮first‬‏, ‏‮in‬‏ ‏‮the‬‏ ‏‮tuning‬‏ ‏‮plan‬‏ ‏‮at‬‏ ‏‮the‬‏ ‏‮top‬‏ ‏‮of‬‏ ‏‮Tune‬‏
pitch-raise-title = ‏‮Pitch‬‏ ‏‮raise‬‏
pitch-raise-drawing = ‏‮Where‬‏ ‏‮every‬‏ ‏‮pitch‬‏ ‏‮raise‬‏ ‏‮would‬‏ ‏‮aim‬‏, ‏‮the‬‏ ‏‮one‬‏ ‏‮in‬‏ ‏‮use‬‏ ‏‮heavy‬‏, ‏‮over‬‏ ‏‮the‬‏ ‏‮targets‬‏
pitch-raise-why = ‏‮Why‬‏ ‏‮pull‬‏ ‏‮past‬‏ ‏‮the‬‏ ‏‮target‬‏
pitch-raise-why-text = ‏‮Each‬‏ ‏‮string‬‏ ‏‮you‬‏ ‏‮pull‬‏ ‏‮up‬‏ ‏‮adds‬‏ ‏‮tension‬‏ ‏‮to‬‏ ‏‮the‬‏ ‏‮whole‬‏ ‏‮piano‬‏, ‏‮so‬‏ ‏‮the‬‏ ‏‮strings‬‏ ‏‮you‬‏ ‏‮tuned‬‏ ‏‮before‬‏ ‏‮it‬‏ ‏‮sink‬‏ ‏‮again‬‏. ‏‮A‬‏ ‏‮pitch‬‏ ‏‮raise‬‏ ‏‮aims‬‏ ‏‮each‬‏ ‏‮string‬‏ ‏‮a‬‏ ‏‮little‬‏ ‏‮past‬‏ ‏‮its‬‏ ‏‮target‬‏, ‏‮so‬‏ ‏‮that‬‏ ‏‮it‬‏ ‏‮sinks‬‏ ‏‮to‬‏ ‏‮the‬‏ ‏‮right‬‏ ‏‮place‬‏.
pitch-raise-guess = ‏‮How‬‏ ‏‮to‬‏ ‏‮guess‬‏ ‏‮how‬‏ ‏‮far‬‏
pitch-raise-guess-why = ‏‮Six‬‏ ‏‮keys‬‏ ‏‮below‬‏ ‏‮is‬‏ ‏‮a‬‏ ‏‮place‬‏ ‏‮to‬‏ ‏‮start‬‏, ‏‮not‬‏ ‏‮a‬‏ ‏‮proven‬‏ ‏‮best‬‏: ‏‮we‬‏ ‏‮know‬‏ ‏‮of‬‏ ‏‮no‬‏ ‏‮published‬‏ ‏‮test‬‏ ‏‮that‬‏ ‏‮compares‬‏ ‏‮these‬‏. ‏‮Pick‬‏ ‏‮another‬‏ ‏‮if‬‏ ‏‮it‬‏ ‏‮fits‬‏ ‏‮how‬‏ ‏‮you‬‏ ‏‮like‬‏ ‏‮to‬‏ ‏‮tune‬‏. ‏‮In‬‏ ‏‮this‬‏ ‏‮order‬‏, ‏‮they‬‏ ‏‮come‬‏ ‏‮from‬‏ ‏‮a‬‏ ‏‮CyberTuner‬‏ ‏‮patent‬‏ ‏‮of‬‏ 1998, ‏‮the‬‏ ‏‮manuals‬‏ ‏‮of‬‏ ‏‮TuneLab‬‏, ‏‮Verituner‬‏ ‏‮and‬‏ ‏‮Accu‬‏-‏‮Tuner‬‏, ‏‮and‬‏ ‏‮a‬‏ ‏‮model‬‏ ‏‮by‬‏ ‏‮Hinrichsen‬‏ ‏‮and‬‏ ‏‮Wick‬‏.
pitch-raise-limits = ‏‮Limits‬‏
pitch-raise-limits-why = ‏‮The‬‏ ‏‮limit‬‏ ‏‮holds‬‏ ‏‮for‬‏ ‏‮every‬‏ ‏‮string‬‏, ‏‮whatever‬‏ ‏‮the‬‏ ‏‮guess‬‏ ‏‮says‬‏. ‏‮Pick‬‏ ‏‮the‬‏ ‏‮lower‬‏ ‏‮one‬‏ ‏‮for‬‏ ‏‮old‬‏ ‏‮or‬‏ ‏‮rusty‬‏ ‏‮strings‬‏, ‏‮which‬‏ ‏‮break‬‏ ‏‮more‬‏ ‏‮easily‬‏.
pitch-raise-most = ‏‮Largest‬‏ ‏‮pull‬‏ ‏‮past‬‏ ‏‮the‬‏ ‏‮target‬‏
pitch-raise-most-usual = 20 ‏‮cents‬‏ ‏‮wound‬‏, 35 ‏‮plain‬‏
pitch-raise-most-careful = 10 ‏‮cents‬‏ ‏‮wound‬‏, 20 ‏‮plain‬‏
pitch-raise-kind = ‏‮Kind‬‏ ‏‮of‬‏ ‏‮piano‬‏
temperament-title = ‏‮Temperament‬‏
temperament-drawing = ‏‮This‬‏ ‏‮piano's‬‏ ‏‮tuning‬‏ ‏‮curve‬‏ ‏‮in‬‏ ‏‮the‬‏ ‏‮temperament‬‏ ‏‮in‬‏ ‏‮use‬‏, ‏‮over‬‏ ‏‮the‬‏ ‏‮same‬‏ ‏‮curve‬‏ ‏‮in‬‏ ‏‮Equal‬‏
temperament-what = ‏‮What‬‏ ‏‮it‬‏ ‏‮changes‬‏
temperament-what-text = ‏‮Twelve‬‏ ‏‮pure‬‏ ‏‮fifths‬‏ ‏‮don't‬‏ ‏‮quite‬‏ ‏‮fit‬‏ ‏‮seven‬‏ ‏‮octaves‬‏, ‏‮so‬‏ ‏‮some‬‏ ‏‮intervals‬‏ ‏‮have‬‏ ‏‮to‬‏ ‏‮give‬‏. ‏‮Equal‬‏ ‏‮spreads‬‏ ‏‮that‬‏ ‏‮evenly‬‏. ‏‮The‬‏ ‏‮others‬‏ ‏‮keep‬‏ ‏‮the‬‏ ‏‮plain‬‏ ‏‮keys‬‏ ‏‮calmer‬‏, ‏‮and‬‏ ‏‮give‬‏ ‏‮keys‬‏ ‏‮with‬‏ ‏‮many‬‏ ‏‮sharps‬‏ ‏‮or‬‏ ‏‮flats‬‏ ‏‮more‬‏ ‏‮edge‬‏.
temperament-years = ‏‮Roughly‬‏ ‏‮from‬‏ ‏‮the‬‏ ‏‮mildest‬‏ ‏‮to‬‏ ‏‮the‬‏ ‏‮strongest‬‏. ‏‮The‬‏ ‏‮years‬‏ ‏‮are‬‏ ‏‮those‬‏ ‏‮of‬‏ ‏‮the‬‏ ‏‮music‬‏ ‏‮it‬‏ ‏‮suits‬‏, ‏‮not‬‏ ‏‮when‬‏ ‏‮it‬‏ ‏‮was‬‏ ‏‮made‬‏, ‏‮and‬‏ ‏‮they‬‏ ‏‮are‬‏ ‏‮a‬‏ ‏‮guide‬‏: ‏‮experts‬‏ ‏‮disagree‬‏ ‏‮about‬‏ ‏‮what‬‏ ‏‮was‬‏ ‏‮used‬‏ ‏‮when‬‏.
last-tuning-title = ‏‮Last‬‏ ‏‮tuning‬‏
last-tuning-empty = ‏‮Sweep‬‏ ‏‮the‬‏ ‏‮piano‬‏ ‏‮before‬‏ ‏‮you‬‏ ‏‮tune‬‏ ‏‮it‬‏
last-tuning-empty-why = ‏‮With‬‏ 40 ‏‮or‬‏ ‏‮more‬‏ ‏‮keys‬‏ ‏‮read‬‏, ‏‮the‬‏ ‏‮app‬‏ ‏‮can‬‏ ‏‮tell‬‏ ‏‮how‬‏ ‏‮the‬‏ ‏‮last‬‏ ‏‮tuner‬‏ ‏‮most‬‏ ‏‮likely‬‏ ‏‮tuned‬‏ ‏‮it‬‏.
last-tuning-drawing = ‏‮How‬‏ ‏‮far‬‏ ‏‮each‬‏ ‏‮key‬‏ ‏‮was‬‏ ‏‮from‬‏ ‏‮an‬‏ ‏‮even‬‏, ‏‮stretched‬‏ ‏‮tuning‬‏
last-tuning-likely = ‏‮How‬‏ ‏‮likely‬‏ ‏‮each‬‏ ‏‮temperament‬‏ ‏‮is‬‏
settings-pianos = ‏‮Pianos‬‏
settings-this-piano = ‏‮Current‬‏ ‏‮piano‬‏
settings-new-pianos = ‏‮New‬‏ ‏‮pianos‬‏
settings-new-pianos-why = ‏‮What‬‏ ‏‮a‬‏ ‏‮piano‬‏ ‏‮starts‬‏ ‏‮with‬‏ ‏‮when‬‏ ‏‮you‬‏ ‏‮add‬‏ ‏‮it‬‏. ‏‮The‬‏ ‏‮pianos‬‏ ‏‮you‬‏ ‏‮already‬‏ ‏‮have‬‏ ‏‮keep‬‏ ‏‮their‬‏ ‏‮own‬‏ ‏‮settings‬‏.
settings-curve = ‏‮Tuning‬‏ ‏‮curve‬‏
settings-temperament = ‏‮Temperament‬‏
settings-look = ‏‮Display‬‏
settings-theme = ‏‮Theme‬‏
settings-theme-device = ‏‮Follow‬‏ ‏‮the‬‏ ‏‮device‬‏
settings-theme-light = ‏‮Light‬‏
settings-theme-dark = ‏‮Dark‬‏
settings-language = ‏‮Language‬‏
settings-key-names = ‏‮Key‬‏ ‏‮names‬‏
settings-news = ‏‮What's‬‏ ‏‮new‬‏
account-title = ‏‮Account‬‏
account-server = ‏‮Server‬‏ ‏‮address‬‏
account-server-example = ‏‮tuning‬‏.‏‮example‬‏.‏‮com‬‏
account-sign-in = ‏‮Sign‬‏ ‏‮in‬‏
account-sync = ‏‮Sync‬‏ ‏‮now‬‏
account-here = ‏‮On‬‏ ‏‮this‬‏ ‏‮device‬‏
account-what-goes = ‏‮This‬‏ ‏‮device‬‏ ‏‮keeps‬‏ ‏‮what‬‏ ‏‮you‬‏ ‏‮make‬‏ ‏‮here‬‏ ‏‮and‬‏ ‏‮what‬‏ ‏‮you‬‏ ‏‮open‬‏, ‏‮so‬‏ ‏‮all‬‏ ‏‮of‬‏ ‏‮it‬‏ ‏‮works‬‏ ‏‮offline‬‏. ‏‮An‬‏ ‏‮account‬‏ ‏‮keeps‬‏ ‏‮it‬‏ ‏‮on‬‏ ‏‮your‬‏ ‏‮server‬‏ ‏‮too‬‏, ‏‮settings‬‏ ‏‮and‬‏ ‏‮recordings‬‏ ‏‮included‬‏, ‏‮for‬‏ ‏‮your‬‏ ‏‮other‬‏ ‏‮devices‬‏.
account-files = ‏‮Sounds‬‏ ‏‮and‬‏ ‏‮photos‬‏
account-mobile-data = ‏‮Send‬‏ ‏‮over‬‏ ‏‮mobile‬‏ ‏‮data‬‏
account-sign-out = ‏‮Sign‬‏ ‏‮out‬‏
account-sign-out-why = ‏‮Your‬‏ ‏‮pianos‬‏ ‏‮stay‬‏ ‏‮on‬‏ ‏‮this‬‏ ‏‮device‬‏.
advanced-detector = ‏‮New‬‏ ‏‮strike‬‏ ‏‮detector‬‏
advanced-detector-why = ‏‮Hears‬‏ ‏‮more‬‏ ‏‮soft‬‏ ‏‮strikes‬‏ ‏‮and‬‏ ‏‮more‬‏ ‏‮of‬‏ ‏‮the‬‏ ‏‮top‬‏ ‏‮keys‬‏ ‏‮than‬‏ ‏‮the‬‏ ‏‮old‬‏ ‏‮one‬‏, ‏‮and‬‏ ‏‮takes‬‏ ‏‮humming‬‏ ‏‮for‬‏ ‏‮a‬‏ ‏‮strike‬‏ ‏‮less‬‏ ‏‮often‬‏. ‏‮Turn‬‏ ‏‮it‬‏ ‏‮off‬‏ ‏‮if‬‏ ‏‮it‬‏ ‏‮misses‬‏ ‏‮keys‬‏ ‏‮on‬‏ ‏‮your‬‏ ‏‮piano‬‏.
advanced-test-piano-why = ‏‮Adds‬‏ ‏‮a‬‏ ‏‮button‬‏ ‏‮that‬‏ ‏‮plays‬‏ ‏‮made‬‏-‏‮up‬‏ ‏‮strikes‬‏, ‏‮so‬‏ ‏‮you‬‏ ‏‮can‬‏ ‏‮try‬‏ ‏‮the‬‏ ‏‮app‬‏ ‏‮without‬‏ ‏‮a‬‏ ‏‮piano‬‏.
advanced-record = ‏‮Record‬‏ ‏‮for‬‏ ‏‮training‬‏
advanced-record-why = ‏‮Records‬‏ ‏‮your‬‏ ‏‮piano‬‏ ‏‮key‬‏ ‏‮by‬‏ ‏‮key‬‏, ‏‮to‬‏ ‏‮teach‬‏ ‏‮the‬‏ ‏‮strike‬‏ ‏‮detector‬‏. ‏‮You‬‏ ‏‮send‬‏ ‏‮the‬‏ ‏‮recordings‬‏ ‏‮yourself‬‏.
advanced-version = ‏‮Version‬‏
news-title = ‏‮What's‬‏ ‏‮new‬‏
news-empty = ‏‮This‬‏ ‏‮version‬‏ ‏‮was‬‏ ‏‮not‬‏ ‏‮made‬‏ ‏‮by‬‏ ‏‮a‬‏ ‏‮release‬‏, ‏‮so‬‏ ‏‮nobody‬‏ ‏‮wrote‬‏ ‏‮down‬‏ ‏‮what‬‏ ‏‮is‬‏ ‏‮new‬‏ ‏‮in‬‏ ‏‮it‬‏.
recording-title = ‏‮Training‬‏ ‏‮recordings‬‏
recording-tuned = ‏‮Piano‬‏ ‏‮right‬‏ ‏‮now‬‏
recording-tuned-unknown = ‏‮Not‬‏ ‏‮sure‬‏
recording-tuned-before = ‏‮Before‬‏ ‏‮tuning‬‏
recording-tuned-after = ‏‮Just‬‏ ‏‮tuned‬‏
recording-new = ‏‮New‬‏ ‏‮session‬‏
recording-export = ‏‮Export‬‏ ‏‮recordings‬‏
recording-parts = ‏‮Parts‬‏
recording-level = ‏‮How‬‏ ‏‮loud‬‏ ‏‮the‬‏ ‏‮microphone‬‏ ‏‮hears‬‏ ‏‮the‬‏ ‏‮piano‬‏
recording-ready = ‏‮Ready‬‏
recording-skip = ‏‮Skip‬‏
recording-pause = ‏‮Pause‬‏
test-piano-why = ‏‮Made‬‏-‏‮up‬‏ ‏‮strikes‬‏ ‏‮go‬‏ ‏‮through‬‏ ‏‮the‬‏ ‏‮same‬‏ ‏‮path‬‏ ‏‮as‬‏ ‏‮the‬‏ ‏‮microphone‬‏.
test-piano-key = ‏‮Key‬‏
test-piano-strike = ‏‮Strike‬‏
test-piano-closer = ‏‮Closer‬‏
test-piano-next = ‏‮Next‬‏ ‏‮key‬‏
test-piano-tuned = ‏‮How‬‏ ‏‮it‬‏ ‏‮is‬‏ ‏‮tuned‬‏
test-piano-strings = ‏‮Strings‬‏
test-piano-one = 1
test-piano-two = 2
test-piano-three = 3
test-piano-off = ‏‮Off‬‏ ‏‮by‬‏
test-piano-spread = ‏‮Unison‬‏ ‏‮spread‬‏
test-piano-together = ‏‮Two‬‏ ‏‮keys‬‏ ‏‮together‬‏
test-piano-upper-off = ‏‮Upper‬‏ ‏‮key‬‏ ‏‮off‬‏ ‏‮by‬‏
test-piano-strike-check = ‏‮Strike‬‏ ‏‮the‬‏ ‏‮check‬‏
test-piano-octave-from = ‏‮Octave‬‏ ‏‮from‬‏
test-piano-octave-width = ‏‮Octave‬‏ ‏‮width‬‏
test-piano-strike-octave = ‏‮Strike‬‏ ‏‮the‬‏ ‏‮octave‬‏
test-piano-sounds = ‏‮Sounds‬‏ ‏‮that‬‏ ‏‮aren't‬‏ ‏‮a‬‏ ‏‮piano‬‏
test-piano-sounds-why = ‏‮The‬‏ ‏‮app‬‏ ‏‮should‬‏ ‏‮ignore‬‏ ‏‮all‬‏ ‏‮of‬‏ ‏‮these‬‏.
test-piano-hum = ‏‮Hum‬‏
test-piano-whistle = ‏‮Whistle‬‏
test-piano-knock = ‏‮Knock‬‏
test-piano-voice = ‏‮Voice‬‏
test-piano-quiet = ‏‮Stop‬‏ ‏‮all‬‏ ‏‮sound‬‏
client-info-invoices = ‏‮Invoices‬‏
client-info-no-invoices = ‏‮No‬‏ ‏‮invoices‬‏ ‏‮yet‬‏
client-info-new-invoice = ‏‮New‬‏ ‏‮invoice‬‏
visit-invoice = ‏‮Invoice‬‏
visit-make-invoice = ‏‮Make‬‏ ‏‮an‬‏ ‏‮invoice‬‏
earnings-title = ‏‮Earnings‬‏
earnings-empty = ‏‮No‬‏ ‏‮invoices‬‏ ‏‮yet‬‏
earnings-empty-why = ‏‮Make‬‏ ‏‮one‬‏ ‏‮from‬‏ ‏‮a‬‏ ‏‮visit‬‏, ‏‮or‬‏ ‏‮here‬‏. ‏‮What‬‏ ‏‮was‬‏ ‏‮paid‬‏ ‏‮shows‬‏ ‏‮up‬‏ ‏‮month‬‏ ‏‮by‬‏ ‏‮month‬‏.
earnings-month = ‏‮This‬‏ ‏‮month‬‏
earnings-owed-now = ‏‮Unpaid‬‏
earnings-chart = ‏‮What‬‏ ‏‮came‬‏ ‏‮in‬‏ ‏‮each‬‏ ‏‮month‬‏
earnings-chart-why = ‏‮Tap‬‏ ‏‮a‬‏ ‏‮month‬‏ ‏‮for‬‏ ‏‮its‬‏ ‏‮report‬‏.
earnings-invoices = ‏‮Invoices‬‏
earnings-open = ‏‮Unpaid‬‏
earnings-drafts = ‏‮Not‬‏ ‏‮sent‬‏
earnings-paid = ‏‮Paid‬‏
earnings-all = ‏‮All‬‏
earnings-search = ‏‮Client‬‏ ‏‮or‬‏ ‏‮number‬‏
earnings-export = ‏‮Export‬‏ ‏‮payments‬‏
earnings-export-why = ‏‮A‬‏ ‏‮table‬‏ ‏‮of‬‏ ‏‮every‬‏ ‏‮payment‬‏ ‏‮in‬‏ ‏‮this‬‏ ‏‮time‬‏, ‏‮for‬‏ ‏‮a‬‏ ‏‮spreadsheet‬‏ ‏‮or‬‏ ‏‮whoever‬‏ ‏‮does‬‏ ‏‮your‬‏ ‏‮taxes‬‏.
earnings-remind = ‏‮Remind‬‏ ‏‮me‬‏ ‏‮of‬‏ ‏‮invoices‬‏
earnings-remind-why = ‏‮On‬‏ ‏‮this‬‏ ‏‮device‬‏, ‏‮on‬‏ ‏‮the‬‏ ‏‮morning‬‏ ‏‮after‬‏ ‏‮the‬‏ ‏‮last‬‏ ‏‮day‬‏ ‏‮to‬‏ ‏‮pay‬‏, ‏‮and‬‏ ‏‮when‬‏ ‏‮a‬‏ ‏‮repeating‬‏ ‏‮one‬‏ ‏‮is‬‏ ‏‮ready‬‏.
earnings-remind-refused = ‏‮This‬‏ ‏‮app‬‏ ‏‮isn't‬‏ ‏‮allowed‬‏ ‏‮to‬‏ ‏‮remind‬‏ ‏‮you‬‏. ‏‮Turn‬‏ ‏‮on‬‏ ‏‮notifications‬‏ ‏‮for‬‏ ‏‮it‬‏ ‏‮in‬‏ ‏‮the‬‏ ‏‮device's‬‏ ‏‮settings‬‏.
estimates-title = ‏‮Estimates‬‏
estimate-new = ‏‮New‬‏ ‏‮estimate‬‏
estimates-empty = ‏‮No‬‏ ‏‮estimates‬‏ ‏‮yet‬‏
estimates-empty-why = ‏‮Say‬‏ ‏‮what‬‏ ‏‮some‬‏ ‏‮work‬‏ ‏‮would‬‏ ‏‮cost‬‏ ‏‮before‬‏ ‏‮you‬‏ ‏‮do‬‏ ‏‮it‬‏. ‏‮When‬‏ ‏‮your‬‏ ‏‮client‬‏ ‏‮says‬‏ ‏‮yes‬‏, ‏‮one‬‏ ‏‮tap‬‏ ‏‮makes‬‏ ‏‮the‬‏ ‏‮invoice‬‏.
estimates-none-open = ‏‮No‬‏ ‏‮open‬‏ ‏‮estimates‬‏
estimates-over = ‏‮Done‬‏ ‏‮with‬‏
estimate-send = ‏‮Send‬‏
estimate-send-again = ‏‮Send‬‏ ‏‮again‬‏
estimate-total = ‏‮Total‬‏
estimate-until-title = ‏‮Good‬‏ ‏‮until‬‏
estimate-yes = ‏‮Client‬‏ ‏‮said‬‏ ‏‮yes‬‏
estimate-no = ‏‮Client‬‏ ‏‮said‬‏ ‏‮no‬‏
estimate-reopen = ‏‮Take‬‏ ‏‮the‬‏ ‏‮answer‬‏ ‏‮back‬‏
estimate-make-invoice = ‏‮Make‬‏ ‏‮the‬‏ ‏‮invoice‬‏
estimate-note = ‏‮Note‬‏ ‏‮on‬‏ ‏‮the‬‏ ‏‮estimate‬‏
estimate-note-example = ‏‮What‬‏ ‏‮is‬‏ ‏‮part‬‏ ‏‮of‬‏ ‏‮it‬‏, ‏‮and‬‏ ‏‮what‬‏ ‏‮could‬‏ ‏‮come‬‏ ‏‮on‬‏ ‏‮top‬‏
estimate-copy = ‏‮New‬‏ ‏‮estimate‬‏ ‏‮like‬‏ ‏‮this‬‏ ‏‮one‬‏
estimate-delete = ‏‮Delete‬‏ ‏‮estimate‬‏
estimate-delete-yes = ‏‮Delete‬‏ ‏‮estimate‬‏
visit-make-estimate = ‏‮Make‬‏ ‏‮an‬‏ ‏‮estimate‬‏
repeats-title = ‏‮Repeating‬‏ ‏‮invoices‬‏
repeat-new = ‏‮New‬‏ ‏‮repeating‬‏ ‏‮invoice‬‏
repeats-empty = ‏‮No‬‏ ‏‮repeating‬‏ ‏‮invoices‬‏ ‏‮yet‬‏
repeats-empty-why = ‏‮For‬‏ ‏‮work‬‏ ‏‮that‬‏ ‏‮comes‬‏ ‏‮again‬‏ ‏‮and‬‏ ‏‮again‬‏, ‏‮like‬‏ ‏‮a‬‏ ‏‮school's‬‏ ‏‮pianos‬‏ ‏‮every‬‏ ‏‮month‬‏. ‏‮Each‬‏ ‏‮invoice‬‏ ‏‮waits‬‏ ‏‮for‬‏ ‏‮you‬‏ ‏‮here‬‏ ‏‮on‬‏ ‏‮its‬‏ ‏‮day‬‏.
repeats-ready = ‏‮Ready‬‏ ‏‮to‬‏ ‏‮send‬‏
repeats-ready-why = ‏‮Tap‬‏ ‏‮one‬‏ ‏‮to‬‏ ‏‮make‬‏ ‏‮its‬‏ ‏‮invoice‬‏, ‏‮then‬‏ ‏‮send‬‏ ‏‮it‬‏.
repeats-all = ‏‮All‬‏ ‏‮of‬‏ ‏‮them‬‏
repeat-title = ‏‮Repeating‬‏ ‏‮invoice‬‏
repeat-total = ‏‮Each‬‏ ‏‮time‬‏
repeat-why = ‏‮Nothing‬‏ ‏‮goes‬‏ ‏‮out‬‏ ‏‮by‬‏ ‏‮itself‬‏. ‏‮On‬‏ ‏‮its‬‏ ‏‮day‬‏ ‏‮the‬‏ ‏‮invoice‬‏ ‏‮waits‬‏ ‏‮for‬‏ ‏‮you‬‏ ‏‮under‬‏ ‏‮Earnings‬‏.
repeat-make = ‏‮Make‬‏ ‏‮the‬‏ ‏‮invoice‬‏
repeat-make-early = ‏‮Make‬‏ ‏‮the‬‏ ‏‮next‬‏ ‏‮one‬‏ ‏‮now‬‏
repeat-skip = ‏‮Skip‬‏ ‏‮this‬‏ ‏‮one‬‏
repeat-go-on = ‏‮Start‬‏ ‏‮it‬‏ ‏‮again‬‏
repeat-stop = ‏‮Stop‬‏ ‏‮it‬‏
repeat-when = ‏‮When‬‏
repeat-how-often = ‏‮How‬‏ ‏‮often‬‏
repeat-next-title = ‏‮Next‬‏ ‏‮one‬‏
repeat-until = ‏‮Last‬‏ ‏‮day‬‏
repeat-no-end = ‏‮No‬‏ ‏‮end‬‏
repeat-made = ‏‮Made‬‏ ‏‮so‬‏ ‏‮far‬‏
repeat-delete = ‏‮Delete‬‏ ‏‮repeating‬‏ ‏‮invoice‬‏
repeat-delete-why = ‏‮The‬‏ ‏‮invoices‬‏ ‏‮made‬‏ ‏‮from‬‏ ‏‮it‬‏ ‏‮stay‬‏.
repeat-delete-yes = ‏‮Delete‬‏ ‏‮repeating‬‏ ‏‮invoice‬‏
payplan-heading = ‏‮Payment‬‏ ‏‮plan‬‏
payplan-at-once = ‏‮At‬‏ ‏‮once‬‏
payplan-why = ‏‮Each‬‏ ‏‮part‬‏ ‏‮has‬‏ ‏‮a‬‏ ‏‮day‬‏ ‏‮of‬‏ ‏‮its‬‏ ‏‮own‬‏, ‏‮and‬‏ ‏‮you‬‏ ‏‮are‬‏ ‏‮told‬‏ ‏‮when‬‏ ‏‮one‬‏ ‏‮is‬‏ ‏‮late‬‏.
payplan-parts = ‏‮Parts‬‏
payplan-parts-why = ‏‮Tap‬‏ ‏‮one‬‏ ‏‮to‬‏ ‏‮change‬‏ ‏‮it‬‏. ‏‮The‬‏ ‏‮last‬‏ ‏‮one‬‏ ‏‮is‬‏ ‏‮always‬‏ ‏‮what‬‏ ‏‮is‬‏ ‏‮left‬‏.
payplan-estimate-why = ‏‮On‬‏ ‏‮an‬‏ ‏‮estimate‬‏ ‏‮the‬‏ ‏‮days‬‏ ‏‮are‬‏ ‏‮counted‬‏ ‏‮from‬‏ ‏‮your‬‏ ‏‮client's‬‏ ‏‮yes‬‏. ‏‮They‬‏ ‏‮move‬‏ ‏‮to‬‏ ‏‮the‬‏ ‏‮day‬‏ ‏‮you‬‏ ‏‮make‬‏ ‏‮the‬‏ ‏‮invoice‬‏.
payplan-over = ‏‮The‬‏ ‏‮parts‬‏ ‏‮come‬‏ ‏‮to‬‏ ‏‮more‬‏ ‏‮than‬‏ ‏‮the‬‏ ‏‮total‬‏.
payplan-add = ‏‮Add‬‏ ‏‮a‬‏ ‏‮part‬‏
payplan-how-much = ‏‮How‬‏ ‏‮much‬‏
payplan-share = ‏‮Share‬‏ ‏‮of‬‏ ‏‮the‬‏ ‏‮total‬‏
payplan-rest-why = ‏‮The‬‏ ‏‮last‬‏ ‏‮part‬‏ ‏‮is‬‏ ‏‮whatever‬‏ ‏‮the‬‏ ‏‮others‬‏ ‏‮leave‬‏.
payplan-remove = ‏‮Remove‬‏ ‏‮this‬‏ ‏‮part‬‏
report-title = ‏‮Report‬‏
report-period-title = ‏‮Time‬‏
report-taken = ‏‮Came‬‏ ‏‮in‬‏
report-ways = ‏‮How‬‏ ‏‮clients‬‏ ‏‮paid‬‏
report-items = ‏‮What‬‏ ‏‮you‬‏ ‏‮invoiced‬‏
report-nothing = ‏‮Nothing‬‏ ‏‮came‬‏ ‏‮in‬‏
invoice-nameless = ‏‮Your‬‏ ‏‮own‬‏ ‏‮name‬‏ ‏‮and‬‏ ‏‮address‬‏ ‏‮aren't‬‏ ‏‮on‬‏ ‏‮it‬‏ ‏‮yet‬‏.
invoice-nameless-button = ‏‮Add‬‏ ‏‮them‬‏
invoice-changed = ‏‮It‬‏ ‏‮has‬‏ ‏‮changed‬‏ ‏‮since‬‏ ‏‮you‬‏ ‏‮sent‬‏ ‏‮it‬‏. ‏‮Send‬‏ ‏‮it‬‏ ‏‮again‬‏.
invoice-work = ‏‮Work‬‏
invoice-no-lines = ‏‮Nothing‬‏ ‏‮on‬‏ ‏‮it‬‏ ‏‮yet‬‏
invoice-payments = ‏‮Payments‬‏
invoice-paid-why = ‏‮Tap‬‏ ‏‮a‬‏ ‏‮payment‬‏ ‏‮to‬‏ ‏‮correct‬‏ ‏‮it‬‏ ‏‮or‬‏ ‏‮to‬‏ ‏‮give‬‏ ‏‮money‬‏ ‏‮back‬‏.
invoice-details = ‏‮Details‬‏
invoice-page-title = ‏‮As‬‏ ‏‮your‬‏ ‏‮client‬‏ ‏‮gets‬‏ ‏‮it‬‏
invoice-client = ‏‮Client‬‏
invoice-number-title = ‏‮Number‬‏
invoice-on = ‏‮Date‬‏
invoice-due-title = ‏‮Pay‬‏ ‏‮by‬‏
invoice-no-day = ‏‮No‬‏ ‏‮day‬‏
invoice-note-title = ‏‮Note‬‏ ‏‮on‬‏ ‏‮the‬‏ ‏‮invoice‬‏
invoice-note-example = ‏‮Thank‬‏ ‏‮you‬‏. ‏‮See‬‏ ‏‮you‬‏ ‏‮next‬‏ ‏‮year‬‏.
invoice-copy = ‏‮New‬‏ ‏‮invoice‬‏ ‏‮like‬‏ ‏‮this‬‏ ‏‮one‬‏
invoice-cancel = ‏‮Cancel‬‏ ‏‮invoice‬‏
invoice-cancel-why = ‏‮Nobody‬‏ ‏‮owes‬‏ ‏‮anything‬‏ ‏‮for‬‏ ‏‮it‬‏ ‏‮any‬‏ ‏‮more‬‏. ‏‮It‬‏ ‏‮stays‬‏ ‏‮in‬‏ ‏‮your‬‏ ‏‮list‬‏ ‏‮with‬‏ ‏‮its‬‏ ‏‮number‬‏ ‏‮and‬‏ ‏‮its‬‏ ‏‮payments‬‏.
invoice-cancel-yes = ‏‮Cancel‬‏ ‏‮invoice‬‏
invoice-restore = ‏‮It‬‏ ‏‮counts‬‏ ‏‮after‬‏ ‏‮all‬‏
invoice-delete = ‏‮Delete‬‏ ‏‮invoice‬‏
invoice-delete-why = ‏‮It‬‏ ‏‮goes‬‏ ‏‮from‬‏ ‏‮all‬‏ ‏‮your‬‏ ‏‮devices‬‏, ‏‮and‬‏ ‏‮can't‬‏ ‏‮be‬‏ ‏‮brought‬‏ ‏‮back‬‏.
invoice-delete-yes = ‏‮Delete‬‏ ‏‮invoice‬‏
invoice-keep = ‏‮Keep‬‏ ‏‮it‬‏
items-search = ‏‮Find‬‏
items-own = ‏‮Something‬‏ ‏‮else‬‏
items-off = ‏‮Discount‬‏
line-comes-to = ‏‮Comes‬‏ ‏‮to‬‏
line-text = ‏‮What‬‏ ‏‮it‬‏ ‏‮is‬‏ ‏‮for‬‏
line-text-example = ‏‮Piano‬‏ ‏‮tuning‬‏
line-each = ‏‮Price‬‏
line-count = ‏‮How‬‏ ‏‮many‬‏
line-amount = ‏‮Amount‬‏
line-off-kind = ‏‮Take‬‏ ‏‮off‬‏
line-off = ‏‮Discount‬‏
line-taxed = ‏‮Taxed‬‏
line-keep = ‏‮Add‬‏ ‏‮to‬‏ ‏‮your‬‏ ‏‮prices‬‏
line-remove = ‏‮Take‬‏ ‏‮it‬‏ ‏‮off‬‏
nudge-title = ‏‮Ask‬‏ ‏‮for‬‏ ‏‮the‬‏ ‏‮payment‬‏
nudge-share = ‏‮Send‬‏ ‏‮it‬‏ ‏‮with‬‏ ‏‮the‬‏ ‏‮invoice‬‏
pay-title = ‏‮Take‬‏ ‏‮payment‬‏
pay-what = ‏‮What‬‏ ‏‮for‬‏
pay-open-invoices = ‏‮Or‬‏ ‏‮for‬‏ ‏‮one‬‏ ‏‮of‬‏ ‏‮these‬‏
pay-total = ‏‮To‬‏ ‏‮pay‬‏
pay-now = ‏‮Paying‬‏ ‏‮now‬‏
pay-tip = ‏‮Tip‬‏
pay-way = ‏‮Paid‬‏ ‏‮by‬‏
pay-note = ‏‮Note‬‏, ‏‮like‬‏ ‏‮the‬‏ ‏‮check's‬‏ ‏‮number‬‏
pay-given = ‏‮Cash‬‏ ‏‮you‬‏ ‏‮were‬‏ ‏‮given‬‏
pay-code = ‏‮Code‬‏ ‏‮that‬‏ ‏‮opens‬‏ ‏‮Venmo‬‏ ‏‮with‬‏ ‏‮the‬‏ ‏‮amount‬‏ ‏‮filled‬‏ ‏‮in‬‏
pay-code-how = ‏‮Your‬‏ ‏‮client‬‏ ‏‮points‬‏ ‏‮their‬‏ ‏‮phone's‬‏ ‏‮camera‬‏ ‏‮at‬‏ ‏‮this‬‏. ‏‮Venmo‬‏ ‏‮opens‬‏ ‏‮with‬‏ ‏‮the‬‏ ‏‮amount‬‏ ‏‮filled‬‏ ‏‮in‬‏.
pay-venmo-why = ‏‮This‬‏ ‏‮app‬‏ ‏‮can't‬‏ ‏‮see‬‏ ‏‮your‬‏ ‏‮Venmo‬‏ ‏‮account‬‏. ‏‮Look‬‏ ‏‮there‬‏ ‏‮that‬‏ ‏‮the‬‏ ‏‮money‬‏ ‏‮has‬‏ ‏‮come‬‏ ‏‮before‬‏ ‏‮you‬‏ ‏‮mark‬‏ ‏‮it‬‏ ‏‮as‬‏ ‏‮paid‬‏.
pay-send-link = ‏‮Send‬‏ ‏‮a‬‏ ‏‮link‬‏ ‏‮instead‬‏
pay-undo = ‏‮Undo‬‏
pay-receipt = ‏‮Send‬‏ ‏‮receipt‬‏
pay-close = ‏‮Done‬‏
payment-fee = ‏‮Fee‬‏
payment-fee-why = ‏‮What‬‏ ‏‮Venmo‬‏ ‏‮or‬‏ ‏‮your‬‏ ‏‮card‬‏ ‏‮reader‬‏ ‏‮kept‬‏ ‏‮of‬‏ ‏‮it‬‏, ‏‮for‬‏ ‏‮your‬‏ ‏‮reports‬‏.
payment-remove = ‏‮Remove‬‏ ‏‮this‬‏ ‏‮payment‬‏
payment-remove-why = ‏‮Remove‬‏ ‏‮one‬‏ ‏‮that‬‏ ‏‮never‬‏ ‏‮came‬‏, ‏‮like‬‏ ‏‮a‬‏ ‏‮check‬‏ ‏‮that‬‏ ‏‮wasn't‬‏ ‏‮good‬‏. ‏‮The‬‏ ‏‮invoice‬‏ ‏‮is‬‏ ‏‮unpaid‬‏ ‏‮again‬‏.
refund-title = ‏‮Give‬‏ ‏‮money‬‏ ‏‮back‬‏
refund-way = ‏‮Given‬‏ ‏‮back‬‏ ‏‮by‬‏
refund-why = ‏‮This‬‏ ‏‮only‬‏ ‏‮notes‬‏ ‏‮it‬‏. ‏‮Hand‬‏ ‏‮the‬‏ ‏‮money‬‏ ‏‮back‬‏ ‏‮yourself‬‏, ‏‮or‬‏ ‏‮send‬‏ ‏‮it‬‏ ‏‮in‬‏ ‏‮the‬‏ ‏‮app‬‏ ‏‮it‬‏ ‏‮came‬‏ ‏‮through‬‏.
refund-note = ‏‮Why‬‏
refund-note-example = ‏‮The‬‏ ‏‮string‬‏ ‏‮broke‬‏ ‏‮again‬‏
prices-title = ‏‮Your‬‏ ‏‮prices‬‏
prices-why = ‏‮One‬‏ ‏‮tap‬‏ ‏‮puts‬‏ ‏‮them‬‏ ‏‮on‬‏ ‏‮an‬‏ ‏‮invoice‬‏.
paying-title = ‏‮Getting‬‏ ‏‮paid‬‏
shop-title = ‏‮Your‬‏ ‏‮business‬‏
shop-no-prices = ‏‮No‬‏ ‏‮prices‬‏ ‏‮yet‬‏
shop-add-price = ‏‮Add‬‏ ‏‮a‬‏ ‏‮price‬‏
shop-currency = ‏‮Currency‬‏
shop-you = ‏‮On‬‏ ‏‮your‬‏ ‏‮invoices‬‏
shop-you-why = ‏‮This‬‏ ‏‮stands‬‏ ‏‮at‬‏ ‏‮the‬‏ ‏‮top‬‏ ‏‮of‬‏ ‏‮each‬‏ ‏‮invoice‬‏.
shop-name = ‏‮Name‬‏
shop-address = ‏‮Address‬‏
shop-phone = ‏‮Phone‬‏
shop-email = ‏‮Email‬‏
shop-venmo-title = ‏‮Venmo‬‏
shop-venmo = ‏‮Your‬‏ ‏‮name‬‏ ‏‮on‬‏ ‏‮Venmo‬‏
shop-venmo-example = @‏‮your‬‏-‏‮piano‬‏-‏‮service‬‏
shop-venmo-why = ‏‮Your‬‏ ‏‮invoices‬‏ ‏‮get‬‏ ‏‮a‬‏ ‏‮code‬‏ ‏‮and‬‏ ‏‮a‬‏ ‏‮link‬‏ ‏‮that‬‏ ‏‮open‬‏ ‏‮Venmo‬‏ ‏‮with‬‏ ‏‮the‬‏ ‏‮amount‬‏ ‏‮filled‬‏ ‏‮in‬‏. ‏‮Venmo‬‏ ‏‮keeps‬‏ ‏‮a‬‏ ‏‮fee‬‏ ‏‮from‬‏ ‏‮payments‬‏ ‏‮for‬‏ ‏‮work‬‏.
shop-venmo-wrong = ‏‮Names‬‏ ‏‮on‬‏ ‏‮Venmo‬‏ ‏‮have‬‏ ‏‮only‬‏ ‏‮letters‬‏, ‏‮digits‬‏, ‏‮hyphens‬‏ ‏‮and‬‏ ‏‮underscores‬‏.
shop-venmo-business = ‏‮This‬‏ ‏‮is‬‏ ‏‮a‬‏ ‏‮business‬‏ ‏‮profile‬‏
shop-venmo-business-why = ‏‮Venmo‬‏ ‏‮takes‬‏ ‏‮payments‬‏ ‏‮for‬‏ ‏‮work‬‏ ‏‮on‬‏ ‏‮a‬‏ ‏‮business‬‏ ‏‮profile‬‏. ‏‮On‬‏ ‏‮a‬‏ ‏‮personal‬‏ ‏‮one‬‏ ‏‮your‬‏ ‏‮client‬‏ ‏‮has‬‏ ‏‮to‬‏ ‏‮mark‬‏ ‏‮it‬‏ ‏‮as‬‏ ‏‮a‬‏ ‏‮purchase‬‏, ‏‮so‬‏ ‏‮your‬‏ ‏‮invoices‬‏ ‏‮ask‬‏ ‏‮them‬‏ ‏‮to‬‏.
shop-venmo-try = ‏‮See‬‏ ‏‮that‬‏ ‏‮it‬‏ ‏‮opens‬‏ ‏‮your‬‏ ‏‮profile‬‏
shop-tips-title = ‏‮Tips‬‏
shop-tips = ‏‮Offer‬‏
shop-tips-why = ‏‮Shown‬‏ ‏‮when‬‏ ‏‮you‬‏ ‏‮take‬‏ ‏‮a‬‏ ‏‮payment‬‏. ‏‮They‬‏ ‏‮are‬‏ ‏‮worked‬‏ ‏‮out‬‏ ‏‮before‬‏ ‏‮tax‬‏, ‏‮and‬‏ ‏‮aren't‬‏ ‏‮part‬‏ ‏‮of‬‏ ‏‮the‬‏ ‏‮invoice‬‏.
shop-paying = ‏‮On‬‏ ‏‮your‬‏ ‏‮invoices‬‏
shop-terms = ‏‮Time‬‏ ‏‮to‬‏ ‏‮pay‬‏
shop-how-to-pay = ‏‮Other‬‏ ‏‮ways‬‏ ‏‮to‬‏ ‏‮pay‬‏
shop-how-to-pay-example = ‏‮By‬‏ ‏‮check‬‏ ‏‮to‬‏ ‏‮my‬‏ ‏‮name‬‏, ‏‮or‬‏ ‏‮cash‬‏ ‏‮at‬‏ ‏‮the‬‏ ‏‮visit‬‏
shop-how-to-pay-why = ‏‮Stands‬‏ ‏‮on‬‏ ‏‮each‬‏ ‏‮invoice‬‏ ‏‮in‬‏ ‏‮your‬‏ ‏‮own‬‏ ‏‮words‬‏.
shop-tax = ‏‮Tax‬‏
shop-tax-why = ‏‮Leave‬‏ ‏‮it‬‏ ‏‮at‬‏ 0 ‏‮if‬‏ ‏‮you‬‏ ‏‮don't‬‏ ‏‮charge‬‏ ‏‮tax‬‏. ‏‮It‬‏ ‏‮is‬‏ ‏‮added‬‏ ‏‮to‬‏ ‏‮your‬‏ ‏‮prices‬‏, ‏‮and‬‏ ‏‮a‬‏ ‏‮change‬‏ ‏‮counts‬‏ ‏‮for‬‏ ‏‮new‬‏ ‏‮invoices‬‏.
shop-tax-rate = ‏‮Rate‬‏
shop-percent = %
shop-tax-name = ‏‮What‬‏ ‏‮it‬‏ ‏‮is‬‏ ‏‮called‬‏
shop-tax-name-example = ‏‮Sales‬‏ ‏‮tax‬‏
shop-tax-number = ‏‮Your‬‏ ‏‮tax‬‏ ‏‮number‬‏
price-title = ‏‮Price‬‏
price-usual = ‏‮This‬‏ ‏‮is‬‏ ‏‮what‬‏ ‏‮a‬‏ ‏‮tuning‬‏ ‏‮costs‬‏
price-usual-why = ‏‮The‬‏ ‏‮invoice‬‏ ‏‮of‬‏ ‏‮a‬‏ ‏‮tuning‬‏ ‏‮starts‬‏ ‏‮with‬‏ ‏‮it‬‏.
price-remove = ‏‮Remove‬‏ ‏‮this‬‏ ‏‮price‬‏
address-lists-title = ‏‮Address‬‏ ‏‮suggestions‬‏
address-lists-why = ‏‮Pick‬‏ ‏‮the‬‏ ‏‮states‬‏ ‏‮you‬‏ ‏‮work‬‏ ‏‮in‬‏. ‏‮Their‬‏ ‏‮addresses‬‏ ‏‮are‬‏ ‏‮kept‬‏ ‏‮on‬‏ ‏‮this‬‏ ‏‮device‬‏, ‏‮so‬‏ ‏‮suggestions‬‏ ‏‮work‬‏ ‏‮without‬‏ ‏‮a‬‏ ‏‮connection‬‏ ‏‮and‬‏ ‏‮nobody‬‏ ‏‮sees‬‏ ‏‮what‬‏ ‏‮you‬‏ ‏‮type‬‏. ‏‮Tap‬‏ ‏‮a‬‏ ‏‮state‬‏ ‏‮again‬‏ ‏‮to‬‏ ‏‮take‬‏ ‏‮it‬‏ ‏‮off‬‏.
address-lists-sources = ‏‮Public‬‏ ‏‮address‬‏ ‏‮data‬‏ ‏‮from‬‏ ‏‮Overture‬‏ ‏‮Maps‬‏, ‏‮the‬‏ ‏‮National‬‏ ‏‮Address‬‏ ‏‮Database‬‏ ‏‮and‬‏ ‏‮OpenAddresses‬‏. ‏‮New‬‏ ‏‮houses‬‏ ‏‮can‬‏ ‏‮be‬‏ ‏‮missing‬‏.
past-title = ‏‮Add‬‏ ‏‮past‬‏ ‏‮visits‬‏
past-why = ‏‮Do‬‏ ‏‮you‬‏ ‏‮have‬‏ ‏‮a‬‏ ‏‮list‬‏ ‏‮of‬‏ ‏‮earlier‬‏ ‏‮work‬‏, ‏‮in‬‏ ‏‮a‬‏ ‏‮spreadsheet‬‏ ‏‮or‬‏ ‏‮your‬‏ ‏‮notes‬‏? ‏‮Copy‬‏ ‏‮it‬‏ ‏‮with‬‏ ‏‮its‬‏ ‏‮headings‬‏ ‏‮and‬‏ ‏‮paste‬‏ ‏‮it‬‏ ‏‮here‬‏. ‏‮You‬‏ ‏‮see‬‏ ‏‮what‬‏ ‏‮it‬‏ ‏‮becomes‬‏ ‏‮before‬‏ ‏‮anything‬‏ ‏‮is‬‏ ‏‮added‬‏.
past-text = ‏‮Your‬‏ ‏‮list‬‏
past-text-example = ‏‮Date‬‏, ‏‮Client‬‏, ‏‮Charge‬‏, ‏‮Notes‬‏
past-file = ‏‮Open‬‏ ‏‮a‬‏ ‏‮CSV‬‏ ‏‮file‬‏
past-found = ‏‮What‬‏ ‏‮will‬‏ ‏‮be‬‏ ‏‮added‬‏
past-found-why = ‏‮Each‬‏ ‏‮charge‬‏ ‏‮counts‬‏ ‏‮as‬‏ ‏‮paid‬‏ ‏‮on‬‏ ‏‮its‬‏ ‏‮day‬‏, ‏‮with‬‏ ‏‮an‬‏ ‏‮invoice‬‏ ‏‮that‬‏ ‏‮nobody‬‏ ‏‮is‬‏ ‏‮sent‬‏. ‏‮A‬‏ ‏‮client‬‏ ‏‮without‬‏ ‏‮a‬‏ ‏‮piano‬‏ ‏‮gets‬‏ ‏‮one‬‏, ‏‮so‬‏ ‏‮that‬‏ ‏‮the‬‏ ‏‮visit‬‏ ‏‮has‬‏ ‏‮a‬‏ ‏‮place‬‏.
past-change = ‏‮Change‬‏ ‏‮the‬‏ ‏‮list‬‏
past-trouble = ‏‮Can't‬‏ ‏‮be‬‏ ‏‮added‬‏
past-before = ‏‮Added‬‏ ‏‮from‬‏ ‏‮a‬‏ ‏‮list‬‏
past-before-why = ‏‮Tap‬‏ ‏‮one‬‏ ‏‮to‬‏ ‏‮take‬‏ ‏‮it‬‏ ‏‮out‬‏ ‏‮again‬‏.
past-undo = ‏‮Take‬‏ ‏‮it‬‏ ‏‮out‬‏
past-keep = ‏‮Keep‬‏ ‏‮it‬‏
sweep-first = ‏‮Strike‬‏ ‏‮each‬‏ ‏‮key‬‏ ‏‮once‬‏ ‏‮from‬‏ { KEY("A0") } ‏‮up‬‏, ‏‮firmly‬‏, ‏‮and‬‏ ‏‮let‬‏ ‏‮it‬‏ ‏‮ring‬‏ ‏‮about‬‏ 2 ‏‮seconds‬‏.
sweep-first-after = ‏‮Strike‬‏ ‏‮each‬‏ ‏‮key‬‏ ‏‮once‬‏ ‏‮more‬‏ ‏‮from‬‏ { KEY("A0") } ‏‮up‬‏, ‏‮now‬‏ ‏‮that‬‏ ‏‮it‬‏ ‏‮is‬‏ ‏‮tuned‬‏.
sweep-go-on = ‏‮Go‬‏ ‏‮on‬‏ ‏‮with‬‏ { $key }.
sweep-pass-done = ‏‮This‬‏ ‏‮pass‬‏ ‏‮is‬‏ ‏‮done‬‏.
sweep-strike = ‏‮Strike‬‏ { $key }.
sweep-skipped = { $key } ‏‮skipped‬‏.
sweep-redo = ‏‮Weak‬‏ ‏‮and‬‏ ‏‮skipped‬‏ ‏‮keys‬‏ ‏‮once‬‏ ‏‮more‬‏, ‏‮from‬‏ { $key }.
sweep-next = { $said } ‏‮Next‬‏ { $key }.
sweep-done = ‏‮Done‬‏ ‏‮in‬‏ { $time }: { $keys }. ‏‮Lock‬‏ ‏‮the‬‏ ‏‮curve‬‏, ‏‮then‬‏ ‏‮tune‬‏.
sweep-done-after = ‏‮Done‬‏ ‏‮in‬‏ { $time }: { $keys }. ‏‮The‬‏ ‏‮Client‬‏ ‏‮screen‬‏ ‏‮shows‬‏ ‏‮what‬‏ ‏‮changed‬‏.
sweep-count-good = { $count } ‏‮good‬‏
sweep-count-weak = { $count } ‏‮weak‬‏
sweep-count-pitch-only = { $count } ‏‮pitch‬‏ ‏‮only‬‏
sweep-count-skipped = { $count } ‏‮skipped‬‏
sweep-no-strike = ‏‮No‬‏ ‏‮clear‬‏ ‏‮strike‬‏ ‏‮there‬‏. ‏‮Strike‬‏ { $key }.
sweep-waiting-for = ‏‮waiting‬‏ ‏‮for‬‏ { $key }
sweep-other-key = ‏‮That‬‏ ‏‮sounded‬‏ ‏‮like‬‏ { $heard }, ‏‮not‬‏ { $wanted }. ‏‮Strike‬‏ { $wanted }, ‏‮or‬‏ ‏‮tap‬‏ { $heard } ‏‮on‬‏ ‏‮the‬‏ ‏‮keyboard‬‏ ‏‮to‬‏ ‏‮go‬‏ ‏‮there‬‏.
sweep-not-clear = ‏‮That‬‏ ‏‮wasn't‬‏ ‏‮clear‬‏. ‏‮Strike‬‏ { $key } ‏‮again‬‏.
sweep-not = ‏‮Not‬‏ { $key }
sweep-heard = ‏‮heard‬‏ { $key }, ‏‮sure‬‏ { $sure }
sweep-weak = { $key } ‏‮is‬‏ ‏‮still‬‏ ‏‮loose‬‏ ‏‮after‬‏ { $count } ‏‮strikes‬‏, ‏‮so‬‏ ‏‮it‬‏ ‏‮is‬‏ ‏‮marked‬‏ ‏‮weak‬‏.
sweep-pitch-only = { $key } ‏‮read‬‏, ‏‮but‬‏ ‏‮it‬‏ ‏‮has‬‏ ‏‮too‬‏ ‏‮few‬‏ ‏‮partials‬‏ ‏‮to‬‏ ‏‮measure‬‏ ‏‮its‬‏ ‏‮stiffness‬‏.
sweep-read = { $key } ‏‮read‬‏.
sweep-again-partials = ‏‮Strike‬‏ { $key } ‏‮again‬‏: ‏‮too‬‏ ‏‮few‬‏ ‏‮partials‬‏ ‏‮came‬‏ ‏‮through‬‏.
sweep-again-loose = ‏‮Strike‬‏ { $key } ‏‮again‬‏: ‏‮its‬‏ ‏‮strikes‬‏ ‏‮don't‬‏ ‏‮agree‬‏ ‏‮well‬‏ ‏‮enough‬‏ ‏‮yet‬‏.
sweep-locked = ‏‮Curve‬‏ ‏‮locked‬‏ ‏‮on‬‏ { $keys }. ‏‮Targets‬‏ ‏‮on‬‏ ‏‮Tune‬‏ ‏‮come‬‏ ‏‮from‬‏ ‏‮it‬‏ ‏‮now‬‏.
sweep-unlocked = ‏‮Curve‬‏ ‏‮unlocked‬‏. ‏‮Targets‬‏ ‏‮follow‬‏ ‏‮the‬‏ ‏‮strikes‬‏ ‏‮so‬‏ ‏‮far‬‏.
sweep-state-ring = ‏‮Let‬‏ ‏‮it‬‏ ‏‮ring‬‏
sweep-state-again = ‏‮Once‬‏ ‏‮more‬‏
sweep-state-all = ‏‮All‬‏ ‏‮read‬‏
sweep-state-listen = ‏‮Tap‬‏ ‏‮Listen‬‏, ‏‮then‬‏ ‏‮strike‬‏ ‏‮it‬‏
sweep-state-waiting = ‏‮Waiting‬‏ ‏‮for‬‏ ‏‮a‬‏ ‏‮strike‬‏
sweep-stiffness = { $cents } ± { $give } ‏‮cents‬‏
sweep-fit =
    { $quality ->
        [good] { $key }, ‏‮good‬‏
        [weak] { $key }, ‏‮weak‬‏
        [pitch-only] { $key }, ‏‮pitch‬‏ ‏‮only‬‏
       *[again] { $key }, ‏‮again‬‏
    }
sweep-measured-none = ‏‮Nothing‬‏ ‏‮measured‬‏ ‏‮yet‬‏
sweep-measured = { $strings } ‏‮measured‬‏
sweep-curve-locked = ‏‮Locked‬‏ { $date }
sweep-curve-settled = ‏‮Settled‬‏
sweep-curve-settling-by = ‏‮Settling‬‏, ‏‮last‬‏ ‏‮change‬‏ { $cents } ‏‮cents‬‏
sweep-curve-settling = ‏‮Settling‬‏
sweep-curve-typical = ‏‮A‬‏ ‏‮typical‬‏ ‏‮piano‬‏ ‏‮until‬‏ ‏‮keys‬‏ ‏‮are‬‏ ‏‮read‬‏
sweep-lock-state = ‏‮Locked‬‏ ‏‮on‬‏ { $keys }
sweep-lock-state-none = ‏‮Not‬‏ ‏‮locked‬‏
tune-sweep-why = ‏‮No‬‏ ‏‮two‬‏ ‏‮pianos‬‏ ‏‮have‬‏ ‏‮the‬‏ ‏‮same‬‏ ‏‮strings‬‏. ‏‮The‬‏ ‏‮app‬‏ ‏‮measures‬‏ ‏‮yours‬‏ ‏‮first‬‏ ‏‮and‬‏ ‏‮works‬‏ ‏‮out‬‏ ‏‮from‬‏ ‏‮them‬‏ ‏‮where‬‏ ‏‮each‬‏ ‏‮key‬‏ ‏‮belongs‬‏. ‏‮That‬‏ ‏‮takes‬‏ ‏‮about‬‏ ‏‮four‬‏ ‏‮minutes‬‏.
tune-sweep-why-some = { $keys } ‏‮measured‬‏ ‏‮so‬‏ ‏‮far‬‏. ‏‮Go‬‏ ‏‮on‬‏ ‏‮until‬‏ ‏‮the‬‏ ‏‮curve‬‏ ‏‮has‬‏ ‏‮settled‬‏, ‏‮then‬‏ ‏‮lock‬‏ ‏‮it‬‏, ‏‮and‬‏ ‏‮the‬‏ ‏‮targets‬‏ ‏‮here‬‏ ‏‮come‬‏ ‏‮from‬‏ ‏‮it‬‏.
tune-sweep-start = ‏‮Start‬‏ ‏‮the‬‏ ‏‮sweep‬‏
tune-sweep-go-on = ‏‮Go‬‏ ‏‮on‬‏ ‏‮with‬‏ ‏‮the‬‏ ‏‮sweep‬‏
tune-ready = ‏‮Ready‬‏
tune-ready-why = ‏‮tap‬‏ ‏‮Listen‬‏ ‏‮to‬‏ ‏‮start‬‏
tune-ready-why-test = ‏‮tap‬‏ ‏‮Listen‬‏, ‏‮or‬‏ ‏‮try‬‏ ‏‮the‬‏ ‏‮test‬‏ ‏‮piano‬‏
tune-listening = ‏‮Listening‬‏
tune-listening-why = ‏‮strike‬‏ ‏‮a‬‏ ‏‮key‬‏ ‏‮and‬‏ ‏‮let‬‏ ‏‮it‬‏ ‏‮ring‬‏
tune-listening-for = ‏‮Listening‬‏ ‏‮for‬‏ { $key }
tune-listening-for-why = ‏‮every‬‏ ‏‮strike‬‏ ‏‮is‬‏ ‏‮read‬‏ ‏‮as‬‏ ‏‮this‬‏ ‏‮key‬‏
tune-measuring = ‏‮Measuring‬‏
tune-measuring-ring = ‏‮let‬‏ ‏‮it‬‏ ‏‮ring‬‏
tune-measuring-rest = ‏‮listening‬‏ ‏‮to‬‏ ‏‮the‬‏ ‏‮rest‬‏ ‏‮of‬‏ ‏‮the‬‏ ‏‮ring‬‏
tune-measuring-unsure = ‏‮could‬‏ ‏‮be‬‏ { $key }, ‏‮waiting‬‏ ‏‮for‬‏ ‏‮the‬‏ ‏‮whole‬‏ ‏‮ring‬‏
tune-again = ‏‮Strike‬‏ ‏‮again‬‏
tune-ignored = ‏‮Ignored‬‏
tune-settled = ‏‮Settled‬‏
tune-settled-first = ‏‮first‬‏ ‏‮look‬‏, ‏‮sure‬‏ { $sure }, { $give }
tune-settled-first-only = ‏‮first‬‏ ‏‮look‬‏, ‏‮sure‬‏ { $sure }
tune-settled-full = ‏‮full‬‏ ‏‮ring‬‏ { $ring }, ‏‮sure‬‏ { $sure }, { $give }
tune-settled-full-only = ‏‮full‬‏ ‏‮ring‬‏ { $ring }, ‏‮sure‬‏ { $sure }
tune-strings-apart = ‏‮Strings‬‏ ‏‮apart‬‏
tune-strings-apart-why = ‏‮by‬‏ { $cents } ‏‮cents‬‏, ‏‮tune‬‏ ‏‮the‬‏ ‏‮unison‬‏ ‏‮first‬‏
tune-following = ‏‮Following‬‏ { $key }
tune-following-live = ‏‮the‬‏ ‏‮number‬‏ ‏‮moves‬‏ ‏‮with‬‏ ‏‮the‬‏ ‏‮pin‬‏
tune-following-wait = ‏‮strike‬‏ ‏‮it‬‏, ‏‮or‬‏ ‏‮turn‬‏ ‏‮the‬‏ ‏‮pin‬‏ ‏‮while‬‏ ‏‮it‬‏ ‏‮rings‬‏
tune-following-strike = ‏‮last‬‏ ‏‮strike‬‏ { $cents } { $give }, ‏‮read‬‏ ‏‮in‬‏ { $seconds } ‏‮s‬‏
slow-times = { $key } ‏‮took‬‏ { $times }× ‏‮as‬‏ ‏‮long‬‏ ‏‮as‬‏ ‏‮most‬‏ ‏‮last‬‏ ‏‮time‬‏
slow-goes =
    { $times ->
        [one] ‏‮went‬‏ ‏‮back‬‏ ‏‮to‬‏ { $key } ‏‮once‬‏ ‏‮last‬‏ ‏‮time‬‏
       *[other] ‏‮went‬‏ ‏‮back‬‏ ‏‮to‬‏ { $key } { $times } ‏‮times‬‏ ‏‮last‬‏ ‏‮time‬‏
    }
slow-left = { $key } ‏‮was‬‏ ‏‮left‬‏ { $off } ‏‮last‬‏ ‏‮time‬‏
tune-check-with = ‏‮Check‬‏ ‏‮with‬‏ { $key }
tune-checking = ‏‮Checking‬‏
tune-checking-why = { $lower } ‏‮with‬‏ { $upper }, ‏‮let‬‏ ‏‮them‬‏ ‏‮ring‬‏
tune-checked =
    { $verdict ->
        [right] ‏‮Right‬‏ ‏‮with‬‏ { $key }
        [fast] ‏‮Fast‬‏ ‏‮with‬‏ { $key }
        [slow] ‏‮Slow‬‏ ‏‮with‬‏ { $key }
        [none] ‏‮No‬‏ ‏‮beat‬‏ ‏‮with‬‏ { $key }
       *[short] ‏‮Too‬‏ ‏‮short‬‏
    }
tune-checked-why = { interval-inside } ‏‮beats‬‏ { $heard }, { $expected } ‏‮expected‬‏
tune-checked-slow = ‏‮the‬‏ { interval-inside } ‏‮hardly‬‏ ‏‮beats‬‏, ‏‮and‬‏ ‏‮hardly‬‏ ‏‮any‬‏ ‏‮beat‬‏ ‏‮was‬‏ ‏‮expected‬‏
tune-checked-again = ‏‮strike‬‏ ‏‮both‬‏ ‏‮again‬‏, ‏‮equally‬‏ ‏‮loud‬‏, ‏‮and‬‏ ‏‮let‬‏ ‏‮them‬‏ ‏‮ring‬‏
tune-probably = ‏‮Probably‬‏ { $key }, { $sure }% ‏‮sure‬‏. ‏‮Strike‬‏ ‏‮it‬‏ ‏‮again‬‏.
tune-pitch-moved = ‏‮The‬‏ ‏‮pitch‬‏ ‏‮moved‬‏ { $cents } ‏‮cents‬‏ ‏‮since‬‏ ‏‮the‬‏ ‏‮last‬‏ ‏‮strike‬‏. ‏‮Strike‬‏ { $key } ‏‮again‬‏.
refused-no-partials = ‏‮it‬‏ ‏‮doesn't‬‏ ‏‮sound‬‏ ‏‮like‬‏ ‏‮a‬‏ ‏‮string‬‏
refused-started-later = ‏‮the‬‏ ‏‮note‬‏ ‏‮began‬‏ ‏‮after‬‏ ‏‮this‬‏ ‏‮sound‬‏
refused-ringing = ‏‮the‬‏ ‏‮note‬‏ ‏‮was‬‏ ‏‮already‬‏ ‏‮ringing‬‏
refused-no-attack = ‏‮it‬‏ ‏‮began‬‏ ‏‮too‬‏ ‏‮softly‬‏ ‏‮for‬‏ ‏‮a‬‏ ‏‮strike‬‏
refused-few-partials = ‏‮too‬‏ ‏‮little‬‏ ‏‮of‬‏ ‏‮a‬‏ ‏‮piano‬‏ ‏‮in‬‏ ‏‮it‬‏
refused-too-short = ‏‮it‬‏ ‏‮was‬‏ ‏‮cut‬‏ ‏‮short‬‏
refused-dies-fast = ‏‮it‬‏ ‏‮died‬‏ ‏‮away‬‏ ‏‮too‬‏ ‏‮fast‬‏ ‏‮for‬‏ ‏‮a‬‏ ‏‮piano‬‏
refused-held = ‏‮it‬‏ ‏‮holds‬‏ ‏‮instead‬‏ ‏‮of‬‏ ‏‮fading‬‏
refused-slides = ‏‮its‬‏ ‏‮pitch‬‏ ‏‮slides‬‏, ‏‮like‬‏ ‏‮a‬‏ ‏‮voice‬‏
refused-no-strike = ‏‮it‬‏ ‏‮doesn't‬‏ ‏‮sound‬‏ ‏‮like‬‏ ‏‮a‬‏ ‏‮piano‬‏ ‏‮strike‬‏
refused-not-sure = ‏‮not‬‏ ‏‮sure‬‏ ‏‮that‬‏ ‏‮was‬‏ ‏‮a‬‏ ‏‮piano‬‏ ‏‮strike‬‏
refused = ‏‮not‬‏ ‏‮a‬‏ ‏‮piano‬‏ ‏‮strike‬‏
tune-cents = ‏‮cents‬‏
tune-cents-apart = ‏‮cents‬‏, ‏‮strings‬‏ ‏‮apart‬‏
tune-cents-moving = ‏‮cents‬‏, ‏‮still‬‏ ‏‮moving‬‏
unison-listening = ‏‮listening‬‏
unison-clean = ‏‮clean‬‏
unison-beating = ‏‮beating‬‏ { $rate }
unison-beating-slowly = ‏‮beating‬‏ ‏‮slowly‬‏
unison-beating-plain = ‏‮beating‬‏
unison-open = { $open } ‏‮of‬‏ { $all } ‏‮strings‬‏
target-equal = ‏‮equal‬‏
target-from-equal = { $cents } ‏‮from‬‏ ‏‮equal‬‏
trace-steady = ‏‮steady‬‏
trace-rising = ‏‮rising‬‏ { $cents } ‏‮cents‬‏ ‏‮a‬‏ ‏‮second‬‏
trace-falling = ‏‮falling‬‏ { $cents } ‏‮cents‬‏ ‏‮a‬‏ ‏‮second‬‏
tune-any-key = ‏‮Any‬‏ ‏‮key‬‏
tune-only-key = ‏‮Only‬‏ { $key }
tune-picked = ‏‮Picked‬‏ { $key }
tune-no-keys = ‏‮No‬‏ ‏‮keys‬‏ ‏‮yet‬‏
tune-keys-summary = { $count } ‏‮of‬‏ 88 ‏‮keys‬‏, { $good } ‏‮in‬‏ ‏‮tune‬‏
graph-curve = { $keys }, { $key } { $cents }
graph-key = { $key }, { $hertz } ‏‮Hz‬‏
graph-time = { $total }, { $keys }
graph-spectrum = { $key }'‏‮s‬‏ ‏‮partials‬‏, ‏‮yellow‬‏ ‏‮ones‬‏ ‏‮didn't‬‏ ‏‮fit‬‏
graph-spectrum-expected = ‏‮where‬‏ { $key }'‏‮s‬‏ ‏‮partials‬‏ ‏‮belong‬‏
graph-partials = { $key }, { $fit } ‏‮of‬‏ { $of } ‏‮fit‬‏, { $hertz } ‏‮Hz‬‏, ‏‮stiffness‬‏ { $stiffness } ‏‮cents‬‏
graph-stiffness = { $strings }, ‏‮dashes‬‏ ‏‮are‬‏ ‏‮the‬‏ ‏‮curve‬‏, { $low } ‏‮to‬‏ { $high } ‏‮cents‬‏
graph-stiffness-typical = ‏‮a‬‏ ‏‮typical‬‏ ‏‮piano‬‏
graph-sound = { $hertz } ‏‮Hz‬‏, { $peak }
graph-sound-peak = ‏‮peak‬‏ { $level } ‏‮dB‬‏
graph-sound-silent = ‏‮silent‬‏
graph-filtered =
    { NUMBER($partial, type: "ordinal") ->
        [one] { $partial }‏‮st‬‏ ‏‮partial‬‏ ‏‮of‬‏ { $key }, { $hertz } ‏‮Hz‬‏
        [two] { $partial }‏‮nd‬‏ ‏‮partial‬‏ ‏‮of‬‏ { $key }, { $hertz } ‏‮Hz‬‏
        [few] { $partial }‏‮rd‬‏ ‏‮partial‬‏ ‏‮of‬‏ { $key }, { $hertz } ‏‮Hz‬‏
       *[other] { $partial }‏‮th‬‏ ‏‮partial‬‏ ‏‮of‬‏ { $key }, { $hertz } ‏‮Hz‬‏
    }
graph-filtered-around = ‏‮around‬‏ { $hertz } ‏‮Hz‬‏
graph-rises = ‏‮now‬‏ { $now }, ‏‮bar‬‏ { $bar }
graph-decisions = ‏‮sure‬‏ { $sure }
strike-detail = { $time }, { $unison }
strike-partial =
    { NUMBER($partial, type: "ordinal") ->
        [one] { $partial }‏‮st‬‏
        [two] { $partial }‏‮nd‬‏
        [few] { $partial }‏‮rd‬‏
       *[other] { $partial }‏‮th‬‏
    }
strike-before = ‏‮Before‬‏
strike-after = ‏‮After‬‏
decision-ignored = ‏‮Sound‬‏ ‏‮ignored‬‏
decision-unsure = { $key }?
decision-unsure-why = ‏‮sure‬‏ { $sure }, ‏‮waiting‬‏ ‏‮for‬‏ ‏‮a‬‏ ‏‮second‬‏ ‏‮strike‬‏
decision-again = { $key } ‏‮again‬‏
decision-again-why = ‏‮same‬‏ ‏‮strike‬‏, ‏‮kept‬‏ ‏‮the‬‏ ‏‮first‬‏ ‏‮reading‬‏
decision-taken = { $key } ‏‮taken‬‏
decision-taken-both = { $key } ‏‮taken‬‏, ‏‮both‬‏ ‏‮strikes‬‏
decision-taken-why = ‏‮sure‬‏ { $sure }, { $partials }
decision-weighed = { $why }. ‏‮Needed‬‏ { $needed }%
decision-weighed-others = { $why }. ‏‮Needed‬‏ { $needed }%, ‏‮also‬‏ { $others }
decision-other = { $key } { $share }%
banner-table =
    { $table ->
        [none] ‏‮Targets‬‏ ‏‮come‬‏ ‏‮from‬‏ ‏‮equal‬‏ ‏‮temperament‬‏ ‏‮with‬‏ ‏‮no‬‏ ‏‮stretch‬‏, ‏‮not‬‏ ‏‮from‬‏ ‏‮this‬‏ ‏‮piano's‬‏ ‏‮own‬‏ ‏‮strings‬‏.
        [light] ‏‮Targets‬‏ ‏‮come‬‏ ‏‮from‬‏ ‏‮the‬‏ ‏‮light‬‏ ‏‮stretch‬‏ ‏‮table‬‏, ‏‮not‬‏ ‏‮from‬‏ ‏‮this‬‏ ‏‮piano's‬‏ ‏‮own‬‏ ‏‮strings‬‏.
       *[medium] ‏‮Targets‬‏ ‏‮come‬‏ ‏‮from‬‏ ‏‮the‬‏ ‏‮medium‬‏ ‏‮stretch‬‏ ‏‮table‬‏, ‏‮not‬‏ ‏‮from‬‏ ‏‮this‬‏ ‏‮piano's‬‏ ‏‮own‬‏ ‏‮strings‬‏.
    }
banner-table-button = ‏‮Use‬‏ ‏‮its‬‏ ‏‮curve‬‏
banner-raise-needs-sweep = ‏‮The‬‏ ‏‮pitch‬‏ ‏‮raise‬‏ ‏‮needs‬‏ ‏‮a‬‏ ‏‮before‬‏ ‏‮pass‬‏ ‏‮of‬‏ ‏‮this‬‏ ‏‮visit‬‏. ‏‮Sweep‬‏ ‏‮the‬‏ ‏‮piano‬‏ ‏‮first‬‏.
banner-raise = ‏‮Pitch‬‏ ‏‮raise‬‏: ‏‮zero‬‏ ‏‮on‬‏ { $key } ‏‮is‬‏ { $over } ‏‮of‬‏ ‏‮its‬‏ ‏‮target‬‏. ‏‮It‬‏ ‏‮was‬‏ { $before }.
banner-raise-most = ‏‮Pitch‬‏ ‏‮raise‬‏: ‏‮zero‬‏ ‏‮on‬‏ { $key } ‏‮is‬‏ { $over } ‏‮of‬‏ ‏‮its‬‏ ‏‮target‬‏, ‏‮the‬‏ ‏‮most‬‏ ‏‮allowed‬‏. ‏‮It‬‏ ‏‮was‬‏ { $before }.
banner-raise-none = ‏‮Pitch‬‏ ‏‮raise‬‏: ‏‮zero‬‏ ‏‮on‬‏ { $key } ‏‮is‬‏ ‏‮its‬‏ ‏‮target‬‏. ‏‮It‬‏ ‏‮was‬‏ { $before }.
banner-raise-none-most = ‏‮Pitch‬‏ ‏‮raise‬‏: ‏‮zero‬‏ ‏‮on‬‏ { $key } ‏‮is‬‏ ‏‮its‬‏ ‏‮target‬‏, ‏‮the‬‏ ‏‮most‬‏ ‏‮allowed‬‏. ‏‮It‬‏ ‏‮was‬‏ { $before }.
banner-plan-button = ‏‮Plan‬‏
banner-lock = ‏‮The‬‏ ‏‮tuning‬‏ ‏‮curve‬‏ ‏‮isn't‬‏ ‏‮locked‬‏. ‏‮Lock‬‏ ‏‮it‬‏ ‏‮on‬‏ ‏‮Sweep‬‏ ‏‮so‬‏ ‏‮targets‬‏ ‏‮come‬‏ ‏‮from‬‏ ‏‮the‬‏ ‏‮strings‬‏ ‏‮you‬‏ ‏‮measured‬‏.
banner-sweep = ‏‮The‬‏ ‏‮tuning‬‏ ‏‮curve‬‏ ‏‮isn't‬‏ ‏‮locked‬‏. ‏‮Sweep‬‏ ‏‮the‬‏ ‏‮piano‬‏ ‏‮first‬‏ ‏‮so‬‏ ‏‮targets‬‏ ‏‮come‬‏ ‏‮from‬‏ ‏‮its‬‏ ‏‮own‬‏ ‏‮strings‬‏.
banner-sweep-button = ‏‮Sweep‬‏
