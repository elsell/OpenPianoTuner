account-signed-in = [Šîĝñéð îñ one]
account-not-signed-in = [Ñöţ šîĝñéð îñ one t]
account-again = [Šîĝñ îñ åĝåîñ one t]
account-again-why = [Ţĥé šîĝñ-îñ ŕåñ öûţ. Ýöûŕ þîåñöš åŕé šåƒé öñ ţĥîš ðéṽîçé. Šîĝñ îñ åĝåîñ ţö ķééþ ţĥéḿ îñ šţéþ. one two three four five six seven]
account-failed = [Ţĥé šîĝñ-îñ ðîðñ'ţ ŵöŕķ. Ţŕý îţ öñçé ḿöŕé. one two three f]
account-can = [Éṽéŕýţĥîñĝ ŵöŕķš ŵîţĥöûţ åñ åççöûñţ. Šîĝñ îñ ţö ķééþ ýöûŕ þîåñöš îñ šţéþ öñ ýöûŕ öţĥéŕ ðéṽîçéš. one two three four five six seven]
account-needs-server = [Éṽéŕýţĥîñĝ ŵöŕķš ŵîţĥöûţ åñ åççöûñţ. Ţö ķééþ ýöûŕ þîåñöš îñ šţéþ öñ ýöûŕ öţĥéŕ ðéṽîçéš, ţýþé ţĥé åððŕéšš öƒ åñ Öþéñ Þîåñö Ţûñéŕ šéŕṽéŕ åñð šîĝñ îñ ţĥéŕé. one two three four five six seven eight nine ten eleve]
sync-waiting-connection = [{ $count ->
        [one] { $count } çĥåñĝé ŵåîţîñĝ ƒöŕ å çöññéçţîöñ.
       *[other] { $count } çĥåñĝéš ŵåîţîñĝ ƒöŕ å çöññéçţîöñ.
    } on]
sync-waiting = [{ $count ->
        [one] { $count } çĥåñĝé ŵåîţîñĝ ţö ƀé šéñţ.
       *[other] { $count } çĥåñĝéš ŵåîţîñĝ ţö ƀé šéñţ.
    } on]
sync-fetching = [Ƒéţçĥîñĝ ŵĥåţ ýöûŕ öţĥéŕ ðéṽîçéš ĥåṽé. one two three]
sync-offline = [Ñö çöññéçţîöñ ţö ţĥé šéŕṽéŕ. one two th]
sync-offline-since = [{ $when ->
        [now] Ñö çöññéçţîöñ ţö ţĥé šéŕṽéŕ. Ļåšţ îñ šţéþ ĵûšţ ñöŵ.
        [minutes]
            { $count ->
                [one] Ñö çöññéçţîöñ ţö ţĥé šéŕṽéŕ. Ļåšţ îñ šţéþ { $count } ḿîñûţé åĝö.
               *[other] Ñö çöññéçţîöñ ţö ţĥé šéŕṽéŕ. Ļåšţ îñ šţéþ { $count } ḿîñûţéš åĝö.
            }
        [hours]
            { $count ->
                [one] Ñö çöññéçţîöñ ţö ţĥé šéŕṽéŕ. Ļåšţ îñ šţéþ { $count } ĥöûŕ åĝö.
               *[other] Ñö çöññéçţîöñ ţö ţĥé šéŕṽéŕ. Ļåšţ îñ šţéþ { $count } ĥöûŕš åĝö.
            }
       *[day] Ñö çöññéçţîöñ ţö ţĥé šéŕṽéŕ. Ļåšţ îñ šţéþ öñ { $day }.
    } on]
sync-arrived = [Çĥåñĝéš ƒŕöḿ åñöţĥéŕ ðéṽîçé šĥöŵ ûþ ŵĥéñ ýöû šţöþ ļîšţéñîñĝ. one two three four fi]
sync-connecting = [Çöññéçţîñĝ. one]
sync-in-step = [{ $when ->
        [now] Îñ šţéþ, ĵûšţ ñöŵ.
        [minutes]
            { $count ->
                [one] Îñ šţéþ, { $count } ḿîñûţé åĝö.
               *[other] Îñ šţéþ, { $count } ḿîñûţéš åĝö.
            }
        [hours]
            { $count ->
                [one] Îñ šţéþ, { $count } ĥöûŕ åĝö.
               *[other] Îñ šţéþ, { $count } ĥöûŕš åĝö.
            }
       *[day] Îñ šţéþ, öñ { $day }.
    } on]
sync-in-step-behind = [{ $when ->
        [now] Îñ šţéþ, ĵûšţ ñöŵ, ƀûţ ƒöŕ çĥåñĝéš ƒŕöḿ å ñéŵéŕ ṽéŕšîöñ öƒ ţĥé åþþ. Ûþðåţé ţĥîš öñé ţö šéé ţĥéḿ.
        [minutes]
            { $count ->
                [one] Îñ šţéþ, { $count } ḿîñûţé åĝö, ƀûţ ƒöŕ çĥåñĝéš ƒŕöḿ å ñéŵéŕ ṽéŕšîöñ öƒ ţĥé åþþ. Ûþðåţé ţĥîš öñé ţö šéé ţĥéḿ.
               *[other] Îñ šţéþ, { $count } ḿîñûţéš åĝö, ƀûţ ƒöŕ çĥåñĝéš ƒŕöḿ å ñéŵéŕ ṽéŕšîöñ öƒ ţĥé åþþ. Ûþðåţé ţĥîš öñé ţö šéé ţĥéḿ.
            }
        [hours]
            { $count ->
                [one] Îñ šţéþ, { $count } ĥöûŕ åĝö, ƀûţ ƒöŕ çĥåñĝéš ƒŕöḿ å ñéŵéŕ ṽéŕšîöñ öƒ ţĥé åþþ. Ûþðåţé ţĥîš öñé ţö šéé ţĥéḿ.
               *[other] Îñ šţéþ, { $count } ĥöûŕš åĝö, ƀûţ ƒöŕ çĥåñĝéš ƒŕöḿ å ñéŵéŕ ṽéŕšîöñ öƒ ţĥé åþþ. Ûþðåţé ţĥîš öñé ţö šéé ţĥéḿ.
            }
       *[day] Îñ šţéþ, öñ { $day }, ƀûţ ƒöŕ çĥåñĝéš ƒŕöḿ å ñéŵéŕ ṽéŕšîöñ öƒ ţĥé åþþ. Ûþðåţé ţĥîš öñé ţö šéé ţĥéḿ.
    } on]
sync-refused = [{ $count ->
        [one] Ţĥé šéŕṽéŕ ðöéšñ'ţ ţåķé { $count } çĥåñĝé. Ţĥéý åŕé šåƒé öñ ţĥîš ðéṽîçé.
       *[other] Ţĥé šéŕṽéŕ ðöéšñ'ţ ţåķé { $count } çĥåñĝéš. Ţĥéý åŕé šåƒé öñ ţĥîš ðéṽîçé.
    } on]
files-all = [Åļļ öƒ ţĥéḿ åŕé öñ ţĥé šéŕṽéŕ. one two thr]
files-sending = [{ $count ->
        [one] Šéñðîñĝ { $count } ţö ţĥé šéŕṽéŕ.
       *[other] Šéñðîñĝ { $count } ţö ţĥé šéŕṽéŕ.
    } on]
files-wait = [{ $count ->
        [one] { $count } ŵåîţîñĝ ţö ƀé šéñţ.
       *[other] { $count } ŵåîţîñĝ ţö ƀé šéñţ.
    } on]
files-wait-for-wifi = [{ $count ->
        [one] { $count } ŵåîţîñĝ ƒöŕ Ŵî-Ƒî.
       *[other] { $count } ŵåîţîñĝ ƒöŕ Ŵî-Ƒî.
    } on]
files-full = [{ $count ->
        [one] Ýöûŕ šéŕṽéŕ ĥåš ñö ŕööḿ ļéƒţ ƒöŕ { $count } öƒ ţĥéḿ. Îţ îš šåƒé öñ ţĥîš ðéṽîçé.
       *[other] Ýöûŕ šéŕṽéŕ ĥåš ñö ŕööḿ ļéƒţ ƒöŕ { $count } öƒ ţĥéḿ. Ţĥéý åŕé šåƒé öñ ţĥîš ðéṽîçé.
    } on]
files-not-kept = [Ţĥîš šéŕṽéŕ ðöéšñ'ţ ķééþ šöûñðš åñð þĥöţöš ýéţ. Ţĥéý åŕé šåƒé öñ ţĥîš ðéṽîçé. one two three four five six]
files-refused = [{ $count ->
        [one] Ţĥé šéŕṽéŕ ðöéšñ'ţ ţåķé { $count } öƒ ţĥéḿ. Îţ îš šåƒé öñ ţĥîš ðéṽîçé.
       *[other] Ţĥé šéŕṽéŕ ðöéšñ'ţ ţåķé { $count } öƒ ţĥéḿ. Ţĥéý åŕé šåƒé öñ ţĥîš ðéṽîçé.
    } on]
sound-elsewhere = [Ţĥîš šöûñð îš öñ ţĥé ðéṽîçé ţĥåţ ĥéåŕð îţ. one two three f]
sound-not-sent-yet = [Ţĥîš šöûñð îšñ'ţ öñ ţĥé šéŕṽéŕ ýéţ. Îţ îš öñ ţĥé ðéṽîçé ţĥåţ ĥéåŕð îţ. one two three four five s]
sound-no-connection = [Ţĥéŕé îš ñö çöññéçţîöñ ţö ƒéţçĥ ţĥîš šöûñð. one two three f]
addresses-offer = [Šûĝĝéšţ åððŕéššéš åš Î ţýþé one two t]
addresses-offer-why = [Þîçķ ýöûŕ šţåţé öñçé. Îţ ŵöŕķš öƒƒļîñé ţöö. one two three f]
addresses-coming = [Ĝéţţîñĝ ţĥé åððŕéššéš öƒ { $state } one two thr]
addresses-type-on = [Ýöû çåñ ţýþé öñ ƀý ĥåñð ḿéåñŵĥîļé. one two thre]
addresses-none = [Ñö šûĝĝéšţîöñ ƒöŕ ţĥîš åððŕéšš one two thr]
addresses-none-why = [Ţýþé öñ ƀý ĥåñð, öŕ åðð åñöţĥéŕ šţåţé. one two three]
addresses-fetching = [Ĝéţţîñĝ îţ one]
addresses-failed = [Îţ ðîðñ'ţ çöḿé. Çĥéçķ ýöûŕ çöññéçţîöñ åñð ţåþ åĝåîñ. one two three four]
addresses-some = [Ṁåñý åððŕéššéš åŕé ḿîššîñĝ one two t]
app-back = [Ɓåçķ o]
app-close = [Çļöšé on]
app-waiting = [Šöḿéţĥîñĝ ñéŵ one t]
app-done = [Ðöñé o]
app-choose = [Çĥööšé on]
app-photo-elsewhere = [Öñ îţš ŵåý ƒŕöḿ ýöûŕ öţĥéŕ ðéṽîçé one two thre]
app-clear = [Çļéåŕ on]
app-open = [Öþéñ o]
app-folded = [Çļöšéð on]
app-controls = [Çöñţŕöļš one]
app-screens = [Šçŕééñš on]
app-more = [Ṁöŕé o]
app-larger = [Ṁåķé { $graph } ļåŕĝéŕ one tw]
app-smaller = [Ṁåķé { $graph } šḿåļļéŕ one two]
app-whole = [Šĥöŵ îţ ŵĥöļé one t]
app-larger-short = [Ṁåķé îţ ļåŕĝéŕ one t]
app-smaller-short = [Ṁåķé îţ šḿåļļéŕ one t]
app-graphs = [Ĝŕåþĥš on]
app-page = [{ $screen } - Öþéñ Þîåñö Ţûñéŕ one two t]
tuned-on = [Ţûñéð { $date } one]
never-tuned = [Ñöţ ţûñéð ýéţ one t]
tuned-and-due = [Ţûñéð { $date }. Ðûé åĝåîñ öñ { $due }. one two thre]
tuned-and-overdue = [Ţûñéð { $date }. Ðûé šîñçé { $due }. one two thr]
tuned-no-next = [Ţûñéð { $date }. Ýöû ţûŕñéð ŕéḿîñðéŕš öƒƒ ƒöŕ ţĥîš þîåñö. one two three four]
first-due = [Ţĥé ñéẋţ ţûñîñĝ îš öñ { $due }. one two th]
every-months = [{ $n ->
        [one] Éṽéŕý ḿöñţĥ
       *[other] Éṽéŕý { $n } ḿöñţĥš
    } on]
every-usual = [{ $n ->
        [one] Åš ûšûåļ, éṽéŕý ḿöñţĥ
       *[other] Åš ûšûåļ, éṽéŕý { $n } ḿöñţĥš
    } on]
every-never = [Ðöñ'ţ ŕéḿîñð ḿé one t]
months = [{ $n ->
        [one] { $n } ḿöñţĥ
       *[other] { $n } ḿöñţĥš
    } on]
client-none = [Ñö çļîéñţ one]
client-line = [{ $pianos }. { $tuned }. one t]
client-line-one = [{ $piano }. { $tuned }. one t]
client-line-none = [Ñö þîåñöš ýéţ one t]
client-due = [Ðûé o]
client-call = [Çåļļ o]
client-text = [Ţéẋţ o]
client-email = [Éḿåîļ on]
client-map = [Ðîŕéçţîöñš one]
client-form-new = [Ñéŵ çļîéñţ one]
client-form-edit = [Çļîéñţ ðéţåîļš one t]
piano-line = [{ $client }. { $tuned }. one t]
piano-and-more = [{ $piano }. { $what } one t]
visit-tuned-badge = [Ţûñéð on]
service-none = [Ñö ñöţéš ýéţ one]
tuning-start = [Šţåŕţ ţûñîñĝ one]
tuning-go-on = [Ĝö öñ ţûñîñĝ one]
tuning-look = [Šéé ţĥîš ţûñîñĝ one t]
visit-open = [Ţĥîš ṽîšîţ one]
visit-start = [Šţåŕţ å ṽîšîţ ŵîţĥöûţ ţûñîñĝ one two th]
piano-and-client = [{ $piano }, { $client } one t]
service-struck = [{ $keys } šţŕûçķ, ƒŕöḿ { $from } ţö { $to }. one two three]
service-struck-days = [{ $keys } šţŕûçķ, ƒŕöḿ { $from } ţö { $to }. one two three]
service-not-struck = [Ñö ķéýš šţŕûçķ åţ ţĥîš ṽîšîţ. one two th]
part-name = [{ $part ->
        [case] Çåšé åñð ƒîñîšĥ
        [keys] Ķéýš
        [action] Åçţîöñ
        [hammers] Ĥåḿḿéŕš
        [dampers] Ðåḿþéŕš
        [strings] Šţŕîñĝš
        [pins] Ţûñîñĝ þîñš
        [bridges] Ɓŕîðĝéš
        [soundboard] Šöûñðƀöåŕð
        [plate] Þļåţé
        [pedals] Þéðåļš
        [legs] Ļéĝš åñð çåšţéŕš
        [room] Ŕööḿ åñð ĥûḿîðîţý
       *[whole] Ţĥé ŵĥöļé þîåñö
    } on]
part-short = [{ $part ->
        [case] Çåšé
        [keys] Ķéýš
        [action] Åçţîöñ
        [hammers] Ĥåḿḿéŕš
        [dampers] Ðåḿþéŕš
        [strings] Šţŕîñĝš
        [pins] Þîñš
        [bridges] Ɓŕîðĝéš
        [soundboard] Šöûñðƀöåŕð
        [plate] Þļåţé
        [pedals] Þéðåļš
        [legs] Ļéĝš
        [room] Ŕööḿ
       *[whole] Þîåñö
    } on]
part-name-photos = [{ $part } ({ $n }) one t]
part-how = [{ $how ->
        [fine] Ƒîñé
        [needs] Ñééðš ŵöŕķ
       *[done] Ðöñé
    } on]
part-look = [Ţåķé å ļööķ one]
part-last-needs = [Ñééðéð ŵöŕķ öñ { $date }. one two]
part-last-needs-note = [Ñééðéð ŵöŕķ öñ { $date }: { $note } one two th]
photos = [{ $n ->
        [one] { $n } þĥöţö
       *[other] { $n } þĥöţöš
    } on]
photo-no-camera = [Öþéñ Þîåñö Ţûñéŕ îšñ'ţ åļļöŵéð ţö ûšé ţĥé çåḿéŕå. Ýöû çåñ çĥåñĝé ţĥåţ îñ ýöûŕ ðéṽîçé'š šéţţîñĝš. one two three four five six seven]
photo-unreadable = [Ţĥåţ ƒîļé çåñ'ţ ƀé öþéñéð åš å þĥöţö ĥéŕé. Öñé šåṽéð åš ĴÞÉĜ öŕ ÞÑĜ ŵöŕķš éṽéŕýŵĥéŕé. one two three four five six se]
inspection-none = [Ñöţ šţåŕţéð one]
inspection-needs = [{ $n ->
        [one] { $n } þåŕţ ñééðš ŵöŕķ
       *[other] { $n } þåŕţš ñééð ŵöŕķ
    } on]
inspection-open = [{ $n ->
        [one] { $n } þåŕţ ţö ĝö
       *[other] { $n } þåŕţš ţö ĝö
    } on]
inspection-fine = [Éṽéŕýţĥîñĝ îš îñ öŕðéŕ one two]
inspection-all-fine = [Éṽéŕýţĥîñĝ îš ƒîñé one tw]
inspection-rest-fine = [Ţĥé ŕéšţ îš ƒîñé one tw]
measured-pitch = [Þîţçĥ on]
measured-pitch-is = [{ $way ->
        [flat] { $cents } çéñţš ƒļåţ ƀéƒöŕé ţûñîñĝ
        [sharp] { $cents } çéñţš šĥåŕþ ƀéƒöŕé ţûñîñĝ
       *[level] Öñ þîţçĥ ƀéƒöŕé ţûñîñĝ
    } on]
measured-in-tune = [Îñ ţûñé ñöŵ one]
measured-in-tune-are = [{ $keys } öƒ { $all } ķéýš åŕé ŵîţĥîñ { $cents } çéñţš one two three fo]
measured-unisons = [Ûñîšöñš on]
measured-unisons-clean = [Ñö ƀéåţîñĝ ĥéåŕð one tw]
measured-unisons-beat = [Ɓéåţîñĝ åţ { $keys } one tw]
measured-held = [Þîñš ĥöļð one]
measured-held-all = [Éṽéŕý ķéý šţåýéð ŵĥéŕé ýöû ļéƒţ îţ one two thre]
measured-held-not = [Ṁöṽéð ḿöŕé ţĥåñ { $cents } çéñţš åƒţéŕ ýöû ļéƒţ ţĥéḿ: { $keys } one two three four f]
measured-slow = [Ţööķ ļöñĝ one]
measured-slow-are = [{ $keys } on]
money = [{ $sign }{ $amount } one]
money-below = [−{ $money } on]
invoice-tuning = [Þîåñö ţûñîñĝ one]
invoice-number = [Îñṽöîçé { $number } one t]
invoice-not-sent = [Ñöţ šéñţ one]
invoice-open = [Ñöţ þåîð ýéţ one]
invoice-due = [Ðûé { $date } one]
invoice-late = [Ļåţé šîñçé { $date } one tw]
invoice-part-paid = [{ $money } þåîð. Ţĥé ŕéšţ îš ðûé { $date }. one two three]
invoice-part-paid-no-date = [{ $money } þåîð one]
invoice-part-paid-late = [{ $money } þåîð. Ţĥé ŕéšţ îš ļåţé šîñçé { $date }. one two three f]
invoice-paid = [Þåîð o]
invoice-paid-on = [Þåîð { $date } one]
invoice-some-back = [Þåîð, åñð { $money } ĝîṽéñ ƀåçķ one two t]
invoice-all-back = [Þåîð, åñð åļļ öƒ îţ ĝîṽéñ ƀåçķ one two thr]
invoice-cancelled = [Çåñçéļļéð { $date } one tw]
invoice-line-empty = [Šöḿéţĥîñĝ ŵîţĥöûţ å ñåḿé one two]
invoice-line = [Öñ ţĥé îñṽöîçé one t]
estimate-line = [Öñ ţĥé éšţîḿåţé one t]
invoice-add-own = [Šöḿéţĥîñĝ éļšé one t]
invoice-discount = [Ðîšçöûñţ one]
line-times = [{ $n } × { $money } one t]
invoice-send = [Šéñð o]
invoice-send-again = [Šéñð åĝåîñ one]
invoice-send-receipt = [Šéñð ŕéçéîþţ one]
invoice-page = [Þåĝé { $n } öƒ { $all }. Ţåþ îţ ţö ţûŕñ. one two three]
paid-how = [{ $how ->
        [cash] Çåšĥ
        [venmo] Ṽéñḿö
        [check] Çĥéçķ
        [card] Çåŕð
        [transfer] Ɓåñķ ţŕåñšƒéŕ
        [none] Ñöţ ñöţéð
       *[other] Åñöţĥéŕ ŵåý
    } on]
payments = [{ $n ->
        [one] { $n } þåýḿéñţ
       *[other] { $n } þåýḿéñţš
    } on]
pay-work = [Þîåñö ŵöŕķ one]
pay-with-tip = [{ $money } åñð å ţîþ öƒ { $tip } one two t]
pay-with-tax = [{ $money } öƒ îţ îš ţåẋ one two]
pay-rest = [{ $money } îš šţîļļ ţö þåý åƒţéŕ ţĥîš. one two thre]
pay-too-much = [Ţĥåţ îš { $money } ḿöŕé ţĥåñ îš ļéƒţ. one two thre]
tip-none = [Ñö ţîþ on]
tip-own = [Öţĥéŕ on]
tips-off = [Ðöñ'ţ åšķ one]
tips-on = [Ţîþš o]
cash-exact = [Éẋåçţ on]
cash-change = [Ĝîṽé ƀåçķ { $money } one tw]
venmo-to = [Ṽéñḿö @{ $name }, { $money } one two]
venmo-scan = [Þöîñţ ýöûŕ þĥöñé'š çåḿéŕå ĥéŕé, öŕ ţåþ. Ṽéñḿö öþéñš ŵîţĥ ţĥé åḿöûñţ ƒîļļéð îñ. one two three four five six]
venmo-mark = [Þļéåšé ḿåŕķ îţ åš å þûŕçĥåšé îñ Ṽéñḿö. one two three]
venmo-pay = [Þåý ŵîţĥ Ṽéñḿö: one t]
venmo-pay-marked = [Þåý ŵîţĥ Ṽéñḿö, åñð þļéåšé ḿåŕķ îţ åš å þûŕçĥåšé ţĥéŕé: one two three four]
pay-mark = [Ṁåŕķ { $money } åš þåîð one two]
pay-marked = [{ $how }, { $money } one t]
pay-all-paid = [Éṽéŕýţĥîñĝ öñ ţĥîš îñṽöîçé îš þåîð. one two thre]
given-back = [Ĝîṽéñ ƀåçķ, { $how } one tw]
with-tip = [ţîþ öƒ { $money } one t]
payment-in = [Þåýḿéñţ on]
payment-back = [Ṁöñéý ĝîṽéñ ƀåçķ one tw]
refund-most = [Åţ ḿöšţ { $money }. one t]
refund-mark = [Ṁåŕķ { $money } åš ĝîṽéñ ƀåçķ one two t]
letter-hello = [Ĥéļļö on]
letter-hello-name = [Ĥéļļö { $name } one]
invoice-letter = [{ $hello }, ĥéŕé îš îñṽöîçé { $number } ƒöŕ { $money }, ðûé öñ { $date }. Ţĥåñķ ýöû! one two three four five]
invoice-letter-no-date = [{ $hello }, ĥéŕé îš îñṽöîçé { $number } ƒöŕ { $money }. Ţĥåñķ ýöû! one two three four]
receipt-letter = [{ $hello }, ĥéŕé îš ýöûŕ ŕéçéîþţ ƒöŕ îñṽöîçé { $number }, { $money } þåîð. Ţĥåñķ ýöû! one two three four five s]
invoice-subject = [Îñṽöîçé { $number } ƒŕöḿ { $shop } one two t]
nudge-letter = [{ $hello }, å šĥöŕţ ŕéḿîñðéŕ ţĥåţ îñṽöîçé { $number } ƒöŕ { $money } îš ðûé öñ { $date }. one two three four five si]
nudge-letter-late = [{ $hello }, å šĥöŕţ ŕéḿîñðéŕ ţĥåţ îñṽöîçé { $number } ƒöŕ { $money } ŵåš ðûé öñ { $date }. one two three four five si]
nudge-letter-no-date = [{ $hello }, å šĥöŕţ ŕéḿîñðéŕ ţĥåţ îñṽöîçé { $number } ƒöŕ { $money } îš šţîļļ öþéñ. one two three four five s]
nudge-asked = [{ $standing }. Ýöû ŵŕöţé öñ { $asked }. one two th]
terms-at-once = [Åţ öñçé on]
terms-days = [{ $n ->
        [one] { $n } ðåý
       *[other] { $n } ðåýš
    } on]
earnings-year = [{ $year } on]
earnings-of-which-late = [{ $money } ļåţé one]
earnings-none-open = [Éṽéŕýţĥîñĝ îš þåîð one tw]
earnings-none-here = [Ñöñé o]
earnings-none-found = [Ñöţĥîñĝ ƒöûñð one t]
money-reminder = [Ñöţ þåîð ýéţ one]
price-usual-badge = [Ţûñîñĝ on]
report-period = [{ $period ->
        [month] Ţĥîš ḿöñţĥ
        [lastMonth] Ļåšţ ḿöñţĥ
        [quarter] Ţĥîš ǫûåŕţéŕ
        [year] Ţĥîš ýéåŕ
        [lastYear] Ļåšţ ýéåŕ
       *[all] Åļļ öƒ îţ
    } on]
report-month = [{ $month } { $year } one t]
report-before = [{ $period ->
        [month] { $money } ţĥé ḿöñţĥ ƀéƒöŕé
        [quarter] { $money } ţĥé ǫûåŕţéŕ ƀéƒöŕé
       *[year] { $money } ţĥé ýéåŕ ƀéƒöŕé
    } on]
report-before-so-far = [{ $period ->
        [month] { $money } ƀý ţĥîš ðåý å ḿöñţĥ ƀéƒöŕé
        [quarter] { $money } ƀý ţĥîš ðåý å ǫûåŕţéŕ ƀéƒöŕé
       *[year] { $money } ƀý ţĥîš ðåý å ýéåŕ ƀéƒöŕé
    } on]
report-work = [Ŵöŕķ o]
report-tips = [Ţîþš o]
report-fees = [Ƒééš o]
report-kept = [Ļéƒţ åƒţéŕ ƒééš one t]
report-tax = [Ţåẋ îñ îţ one]
report-count = [{ $n } × one]
report-invoiced = [{ $money } ƀéƒöŕé ţåẋ, þåîð öŕ ñöţ. one two thr]
earnings-owed = [{ $money } ûñþåîð one t]
invoice-word = [Îñṽöîçé on]
receipt-word = [Ŕéçéîþţ on]
invoice-word-cancelled = [Çåñçéļļéð one]
invoice-fact-number = [Ñûḿƀéŕ on]
invoice-fact-date = [Ðåţé o]
invoice-fact-due = [Þåý ƀý on]
invoice-to = [Ƒöŕ o]
invoice-piano = [Þîåñö on]
invoice-serial = [Šéŕîåļ ñûḿƀéŕ { $serial } one two]
invoice-what = [Ŵĥåţ o]
invoice-amount = [Åḿöûñţ on]
invoice-before-tax = [Ɓéƒöŕé ţåẋ one]
invoice-tax = [Ţåẋ, { $rate } one]
invoice-total = [Ţöţåļ on]
invoice-paid-so-far = [Þåîð o]
invoice-left = [Šţîļļ ţö þåý one]
invoice-too-much = [Þåîð ţöö ḿûçĥ one t]
invoice-given-back = [Ĝîṽéñ ƀåçķ one]
tip-received = [Ţîþ, ţĥåñķ ýöû one t]
invoice-how-to-pay = [Ĥöŵ ţö þåý one]
invoice-note = [Ñöţé o]
invoice-file = [Îñṽöîçé { $number } { $client } one two]
estimate-number = [Éšţîḿåţé { $number } one t]
estimate-add = [Åðð ţö ţĥé éšţîḿåţé one two]
estimate-until = [Ĝööð ûñţîļ { $date } one tw]
estimate-waiting = [Ŵåîţîñĝ ƒöŕ åñ åñšŵéŕ one two]
estimate-over = [Ñö åñšŵéŕ ƀý { $date } one two]
estimate-accepted = [Åççéþţéð { $date } one t]
estimate-declined = [Ðéçļîñéð { $date } one t]
estimates-open = [{ $n ->
        [one] { $n } öþéñ
       *[other] { $n } öþéñ
    } on]
estimate-word = [Éšţîḿåţé one]
estimate-fact-until = [Ĝööð ûñţîļ one]
estimate-file = [Éšţîḿåţé { $number } { $client } one two]
estimate-subject = [Éšţîḿåţé { $number } ƒŕöḿ { $shop } one two t]
estimate-letter = [{ $hello }, ĥéŕé îš ţĥé éšţîḿåţé ƒöŕ { $money }, ĝööð ûñţîļ { $date }. Ŵŕîţé ƀåçķ îƒ ýöû'ð ļîķé ḿé ţö ĝö åĥéåð. one two three four five six seven e]
estimate-letter-no-date = [{ $hello }, ĥéŕé îš ţĥé éšţîḿåţé ƒöŕ { $money }. Ŵŕîţé ƀåçķ îƒ ýöû'ð ļîķé ḿé ţö ĝö åĥéåð. one two three four five six]
did-estimate = [Šéñţ åñ éšţîḿåţé ţö { $client } one two t]
did-estimate-accepted = [{ $client } åççéþţéð åñ éšţîḿåţé one two t]
did-estimate-declined = [{ $client } ðéçļîñéð åñ éšţîḿåţé one two t]
repeat-name = [Ŕéþéåţîñĝ îñṽöîçé one tw]
repeat-this = [Ŕéþéåţ ţĥîš îñṽöîçé one two]
repeat-open = [Öþéñ ţĥé ŕéþéåţîñĝ îñṽöîçé one two t]
repeat-every = [{ $every ->
        [w1] Éṽéŕý ŵééķ
        [w2] Éṽéŕý 2 ŵééķš
        [m1] Éṽéŕý ḿöñţĥ
        [m2] Éṽéŕý 2 ḿöñţĥš
        [m3] Éṽéŕý 3 ḿöñţĥš
        [m6] Éṽéŕý 6 ḿöñţĥš
       *[m12] Éṽéŕý ýéåŕ
    } on]
repeat-line = [{ $every }. { $standing } one t]
repeat-next = [Ñéẋţ öñ { $date } one t]
repeat-ready = [Ŕéåðý šîñçé { $date } one tw]
repeat-stopped = [Šţöþþéð { $date } one t]
repeat-over = [Éñðéð { $date } one]
repeat-reminder = [Îñṽöîçéš ŕéåðý ţö šéñð one two]
payplan-title = [Þåýḿéñţ þļåñ one]
payplan-whole = [Åļļ åţ öñçé one]
payplan-deposit = [Ðéþöšîţ åñð ŕéšţ one tw]
payplan-in-parts = [{ $n ->
        [one] { $n } þåŕţ
       *[other] { $n } þåŕţš
    } on]
payplan-deposit-name = [Ðéþöšîţ on]
payplan-rest = [Ţĥé ŕéšţ one]
payplan-accepted = [Ŵĥéñ åççéþţéð one t]
payplan-after = [{ $n ->
        [one] { $n } ðåý åƒţéŕ åççéþţîñĝ
       *[other] { $n } ðåýš åƒţéŕ åççéþţîñĝ
    } on]
payplan-part = [Þåŕţ { $n } öƒ { $all } one two]
invoice-add = [Åðð ţö ţĥé îñṽöîçé one tw]
invoice-next-part = [Ñéẋţ { $money } ðûé { $date } one two]
invoice-next-part-late = [{ $money } ļåţé šîñçé { $date } one two]
invoice-letter-parts = [{ $hello }, ĥéŕé îš îñṽöîçé { $number } ƒöŕ { $money }. Ţĥé ñéẋţ þåýḿéñţ îš { $part }, ðûé öñ { $date }. Ţĥåñķ ýöû! one two three four five six seven]
invoice-letter-parts-now = [{ $hello }, ĥéŕé îš îñṽöîçé { $number } ƒöŕ { $money }. Ţĥé ƒîŕšţ þåýḿéñţ öƒ { $part } îš ðûé ñöŵ. Ţĥåñķ ýöû! one two three four five six seven]
nudge-letter-part = [{ $hello }, å šĥöŕţ ŕéḿîñðéŕ ţĥåţ ţĥé ñéẋţ þåýḿéñţ ƒöŕ îñṽöîçé { $number }, { $money }, îš ðûé öñ { $date }. one two three four five six seve]
nudge-letter-part-late = [{ $hello }, å šĥöŕţ ŕéḿîñðéŕ ţĥåţ { $money } ƒöŕ îñṽöîçé { $number } ŵåš ðûé öñ { $date }. one two three four five si]
csv-day = [Ðåţé o]
csv-invoice = [Îñṽöîçé on]
csv-client = [Çļîéñţ on]
csv-how = [Þåîð ƀý on]
csv-amount = [Åḿöûñţ on]
csv-tax = [Ţåẋ îñ îţ one]
csv-currency = [Çûŕŕéñçý one]
csv-tip = [Ţîþ o]
csv-fee = [Ƒéé o]
csv-what = [Ƒöŕ o]
csv-note = [Ñöţé o]
csv-file = [Þåýḿéñţš ûñţîļ { $day } one two]
csv-file-span = [Þåýḿéñţš { $first } ţö { $last } one two t]
due-line = [{ $piano }. Ţûñéð { $date }. one two]
due-letter = [Ĥéļļö { $name }, ýöûŕ þîåñö ŵåš ļåšţ ţûñéð öñ { $date }, šö îţ'š ðûé åĝåîñ. Ŵöûļð ýöû ļîķé ţö šéţ å ţîḿé? one two three four five six seven e]
due-letter-no-date = [Ĥéļļö { $name }, ýöûŕ þîåñö îš ðûé ƒöŕ å ţûñîñĝ. Ŵöûļð ýöû ļîķé ţö šéţ å ţîḿé? one two three four five si]
due-reminder = [Ðûé ƒöŕ å ţûñîñĝ one tw]
due-subject = [Ýöûŕ þîåñö îš ðûé ƒöŕ å ţûñîñĝ one two thr]
due-send-text = [Šéñð åš å ţéẋţ one t]
due-send-email = [Šéñð åš åñ éḿåîļ one tw]
due-asked = [{ $due } Ýöû ŵŕöţé öñ { $asked }. one two t]
due-asked-badge = [Ŵŕîţţéñ ţö one]
due-not-later = [Ñö o]
due-in-months = [{ $n ->
        [one] Îñ å ḿöñţĥ
       *[other] Îñ { $n } ḿöñţĥš
    } on]
activity-everything = [Åçţîṽîţý one]
did-tune = [Ţûñéð { $piano } one]
did-visit = [Ṽîšîţéð { $piano } one t]
did-self-check = [Šéļƒ-çĥéçķ öƒ { $piano } one two]
did-client-added = [Åððéð { $client } one]
did-client-changed = [Çĥåñĝéð { $client }'š ðéţåîļš one two]
did-client-deleted = [Ðéļéţéð å çļîéñţ one tw]
did-piano-added = [Åððéð { $piano } one]
did-piano-filed = [{ $piano } îš ñöŵ { $client }'š one two]
did-piano-changed = [Çĥåñĝéð ţĥé ðéţåîļš öƒ { $piano } one two th]
did-note = [Ŵŕöţé šéŕṽîçé ñöţéš ƒöŕ { $piano } one two thr]
did-call = [Çåļļéð { $client } one t]
did-write = [Ŵŕöţé ţö { $client } one t]
did-remind = [Ŕéḿîñðéð { $client } öƒ å ţûñîñĝ one two t]
did-put-off = [Þûţ öƒƒ ţĥé ŕéḿîñðéŕ ƒöŕ { $piano } one two thr]
did-invoice = [Šéñţ åñ îñṽöîçé ţö { $client } one two t]
did-pay = [{ $client } þåîð one]
did-cancel = [Çåñçéļļéð åñ îñṽöîçé ţö { $client } one two thr]
did-ask-to-pay = [Åšķéð { $client } ƒöŕ å þåýḿéñţ one two t]
did-give-back = [Ĝåṽé ḿöñéý ƀåçķ ţö { $client } one two t]
did-inspect = [Ļööķéð öṽéŕ { $piano } one tw]
did-photo = [Ţööķ þĥöţöš öƒ { $piano } one two]
someone-deleted = [å ðéļéţéð çļîéñţ one tw]
clients-count = [{ $n ->
        [one] { $n } çļîéñţ
       *[other] { $n } çļîéñţš
    } on]
past-summary = [{ $visits } ƒöŕ { $clients }, { $money } îñ åļļ one two thr]
past-summary-free = [{ $visits } ƒöŕ { $clients } one tw]
past-known = [{ $n ->
        [one] { $n } öƒ ţĥéšé çļîéñţš îš îñ ţĥé åþþ åļŕéåðý, åñð ţĥé ṽîšîţš ĝö ţĥéŕé.
       *[other] { $n } öƒ ţĥéšé çļîéñţš åŕé îñ ţĥé åþþ åļŕéåðý, åñð ţĥé ṽîšîţš ĝö ţĥéŕé.
    } on]
past-here = [{ $n ->
        [one] { $n } ṽîšîţ îš îñ ţĥé åþþ åļŕéåðý åñð îšñ'ţ åððéð åĝåîñ.
       *[other] { $n } ṽîšîţš åŕé îñ ţĥé åþþ åļŕéåðý åñð åŕéñ'ţ åððéð åĝåîñ.
    } on]
past-all-here = [Åļļ öƒ ţĥéšé ṽîšîţš åŕé îñ ţĥé åþþ åļŕéåðý. one two three f]
past-left-out = [Ļéƒţ öûţ: { $columns }. one tw]
past-here-badge = [Åļŕéåðý ĥéŕé one]
past-line = [{ $date }. { $what } one t]
past-line-number = [Ļîñé { $n } one]
past-no-day = [Ñö ðåţé on]
past-bad-day = [“{ $text }” îšñ'ţ å ðåţé one two]
past-future = [{ $date } îš šţîļļ ţö çöḿé one two]
past-no-client = [Ñö çļîéñţ'š ñåḿé one tw]
past-bad-amount = [“{ $text }” îšñ'ţ åñ åḿöûñţ one two]
past-nothing = [Ñö ṽîšîţš ƒöûñð. Ţĥé ļîšţ ñééðš å çöļûḿñ ŵîţĥ ţĥé ðåţé åñð öñé ŵîţĥ ţĥé çļîéñţ'š ñåḿé. one two three four five six se]
past-not-text = [Ţĥîš åþþ çåñ'ţ ŕéåð ţĥåţ ƒîļé. Šåṽé îţ åš ÇŠṼ, öŕ çöþý ţĥé çéļļš åñð þåšţé ţĥéḿ ĥéŕé. one two three four five six se]
past-add = [Åðð { $visits } one]
past-done = [{ $n ->
        [one] { $n } ṽîšîţ îš îñ ţĥé åþþ ñöŵ.
       *[other] { $n } ṽîšîţš åŕé îñ ţĥé åþþ ñöŵ.
    } on]
past-ask-undo = [Ţĥîš ţåķéš öûţ { $visits }, ŵîţĥ ţĥé çļîéñţš, þîåñöš, îñṽöîçéš åñð þåýḿéñţš ţĥåţ çåḿé ŵîţĥ ţĥéḿ. Ŵĥåţéṽéŕ ýöû ĥåṽé ŵöŕķéð öñ šîñçé šţåýš. one two three four five six seven eight nine t]
past-undone = [Îţ îš åļļ öûţ åĝåîñ. one two]
past-undone-but = [{ $n ->
        [one] Îţ îš öûţ åĝåîñ, ƀûţ ƒöŕ { $n } ṽîšîţ ţĥåţ ýöû ĥåṽé ŵöŕķéð öñ šîñçé.
       *[other] Îţ îš öûţ åĝåîñ, ƀûţ ƒöŕ { $n } ṽîšîţš ţĥåţ ýöû ĥåṽé ŵöŕķéð öñ šîñçé.
    } on]
did-bring-in = [Åððéð { $visits } ƒŕöḿ å ļîšţ one two]
past-headings = [{ $column ->
        [day] ðåţé, ðåý, ṽîšîţéð, šéŕṽîçé ðåţé, ṽîšîţ ðåţé
        [client] çûšţöḿéŕ, çļîéñţ, ñåḿé, çûšţöḿéŕ ñåḿé, çļîéñţ ñåḿé, ƀîļļ ţö
        [charge] çĥåŕĝé, þŕîçé, åḿöûñţ, ƒéé, ţöţåļ, çöšţ, çĥåŕĝéð, þåîð, îñçöḿé
       *[note] ñöţéš, ñöţé, çöḿḿéñţš, çöḿḿéñţ, ðéšçŕîþţîöñ, šéŕṽîçé, ŵöŕķ, ðéţåîļš, ḿéḿö
    } on]
past-paid-words = [þåýḿéñţ, þåîð, þåý one tw]
past-way-words = [{ $how ->
        [cash] çåšĥ
        [venmo] ṽéñḿö
        [check] çĥéçķ, çĥéǫûé
        [card] çåŕð, çŕéðîţ, ðéƀîţ, ṽîšå, ḿåšţéŕçåŕð, åḿéẋ
       *[transfer] ţŕåñšƒéŕ, žéļļé, åçĥ, ŵîŕé
    } on]
past-tuning-words = [ţûñ, þîţçĥ ŕåîšé one tw]
interval = [{ $interval ->
        [third] Ṁåĵöŕ ţĥîŕð
        [sixth] Ṁåĵöŕ šîẋţĥ
        [tenth] Ṁåĵöŕ ţéñţĥ
        [seventeenth] Ṁåĵöŕ šéṽéñţééñţĥ
        [fourth] Ƒöûŕţĥ
       *[fifth] Ƒîƒţĥ
    } on]
interval-inside = [{ $interval ->
        [third] ḿåĵöŕ ţĥîŕð
        [sixth] ḿåĵöŕ šîẋţĥ
        [tenth] ḿåĵöŕ ţéñţĥ
        [seventeenth] ḿåĵöŕ šéṽéñţééñţĥ
        [fourth] ƒöûŕţĥ
       *[fifth] ƒîƒţĥ
    } on]
check-target = [ţåŕĝéţ { $cents } one t]
check-interval = [{ $lower } ŵîţĥ { $upper }, { $beats } one two t]
check-interval-heard = [{ $lower } ŵîţĥ { $upper }, { $beats }, ĥéåŕð { $heard } one two three]
check-interval-heard-none = [{ $lower } ŵîţĥ { $upper }, { $beats }, ĥéåŕð ñöñé one two three]
check-title = [{ interval } { $lower } ŵîţĥ { $upper } one two t]
check-none = [Ñö îñţéŕṽåļ ƀéļöŵ ţĥîš ķéý one two t]
check-none-why = [Þîçķ å ĥîĝĥéŕ ķéý: ţĥéšé çĥéçķš ñééð åñöţĥéŕ ķéý ƀéļöŵ îţ. one two three four f]
check-too-fast = [Ţĥéšé ƀéåţš åŕé ţöö ƒåšţ ţö ţîḿé. Þîçķ åñöţĥéŕ îñţéŕṽåļ. one two three four f]
check-strike = [Šţŕîķé { $lower } åñð { $upper } ţöĝéţĥéŕ åñð ļéţ ţĥéḿ ŕîñĝ ƒöŕ 2 šéçöñðš. one two three four five]
check-too-short = [Ţĥåţ ŵåš ţöö šĥöŕţ ţö ţîḿé. Šţŕîķé { $lower } åñð { $upper } åĝåîñ åñð ļéţ ţĥéḿ ŕîñĝ. one two three four five six]
check-heard-none = [ñöñé o]
check-right = [Ŕîĝĥţ. Ţĥé { interval-inside } ƀéåţš åš ţĥîš þîåñö'š çûŕṽé åšķš. one two three four]
check-too-slow = [Ţöö šļöŵ ţö ţîḿé, åñð ĥåŕðļý åñý ƀéåţ ŵåš éẋþéçţéð: ţĥé { interval-inside } îš åƀöûţ ŕîĝĥţ. one two three four five six]
check-no-beat = [Ñö çļéåŕ ƀéåţ, ţĥöûĝĥ { $beats } ŵåš éẋþéçţéð. Šţŕîķé ƀöţĥ ķéýš åĝåîñ, éǫûåļļý ļöûð. one two three four five six]
check-off = [{ $much ->
        [little] Å ļîţţļé { check-speed }
       *[much] Ţöö { check-speed }
    }. Ţĥé { interval-inside } îš åƀöûţ { $cents } çéñţš { check-width } ţĥåñ ţĥîš þîåñö'š çûŕṽé. one two three four five s]
check-speed = [{ $speed ->
        [fast] ƒåšţ
       *[slow] šļöŵ
    } on]
check-width = [{ $width ->
        [wider] ŵîðéŕ
       *[narrower] ñåŕŕöŵéŕ
    } on]
check-verdict = [{ $verdict ->
        [right] Ŕîĝĥţ
        [fast] Ƒåšţ
        [slow] Šļöŵ
       *[none] Ñö ƀéåţ
    } on]
check-pair = [{ $lower } ŵîţĥ { $upper } one tw]
check-saved-detail = [{ interval }, { $at }, { $heard } ĥéåŕð, { $expected } éẋþéçţéð one two three fo]
check-rough = [Ƒéŵéŕ ţĥåñ ţŵö ƀéåţš ƒîţ îñ ţĥé ŕîñĝ, šö ţĥîš îš ŕöûĝĥ. one two three four]
octave-type = [{ $kind ->
        [two-one] 2 ţö 1
        [four-two] 4 ţö 2
       *[six-three] 6 ţö 3
    } on]
octave-name = [{ $lower } ţö { $upper } one tw]
octave-heard = [Öçţåṽé { $lower } ŵîţĥ { $upper } one two t]
octave-heard-why = [ţŵö ķéýš šţŕûçķ ţöĝéţĥéŕ, ñöţ ļöĝĝéð åš å šţŕîķé one two three fou]
octave-width = [{ $width ->
        [pure] { $give }, þûŕé 2 ţö 1
        [wide] { $give }, ŵîðé öƒ þûŕé
       *[narrow] { $give }, ñåŕŕöŵ öƒ þûŕé
    } on]
octave-unsure = [Ñöţ šûŕé one]
octave-first-look = [Ƒîŕšţ ļööķ one]
octave-settled = [Šéţţļéð on]
octave-pure = [Å þûŕé { octave-type } öçţåṽé one two]
octave-nearest-wide = [Ñéåŕéšţ ţö å { octave-type } öçţåṽé, ŵîðé ƀý { $beats } one two three f]
octave-nearest-narrow = [Ñéåŕéšţ ţö å { octave-type } öçţåṽé, ñåŕŕöŵ ƀý { $beats } one two three f]
octave-verdict-right = [{ $nearest }, ĵûšţ åš ţĥîš þîåñö'š çûŕṽé åšķš. one two three]
octave-verdict = [{ $nearest }, { $cents } çéñţš { check-width } ţĥåñ ţĥîš þîåñö'š çûŕṽé åšķš. one two three four f]
octave-pair = [{ octave-pair-lower } öƒ { $lower } ŵîţĥ { octave-pair-upper } öƒ { $upper } one two three]
octave-pair-lower = [{ NUMBER($a, type: "ordinal") ->
        [one] { $a }šţ
        [two] { $a }ñð
        [few] { $a }ŕð
       *[other] { $a }ţĥ
    } on]
octave-pair-upper = [{ NUMBER($b, type: "ordinal") ->
        [one] { $b }šţ
        [two] { $b }ñð
        [few] { $b }ŕð
       *[other] { $b }ţĥ
    } on]
octave-pair-off = [{ $cents } ç, { $beats } one tw]
octave-pair-nearest = [Ñéåŕéšţ on]
octave-guide-width = [Ŵîðţĥ on]
    .about = [Ĥöŵ ḿåñý çéñţš ŵîðé öŕ ñåŕŕöŵ îţ îš, åñð ŵĥéţĥéŕ ţĥîš þîåñö'š çûŕṽé åšķš ƒöŕ ḿöŕé öŕ ļéšš one two three four five six sev]
octave-guide-type = [Ṁåţçĥîñĝ þåŕţîåļš one tw]
    .about = [Ŵĥîçĥ ķîñð öƒ öçţåṽé îţ îš ñéåŕéšţ ţö, šûçĥ åš 2 ţö 1 öŕ 4 ţö 2 one two three four fiv]
octave-guide-beats = [Ɓéåţš on]
    .about = [Ĥöŵ ƒåšţ ţĥé ţŵö ķéýš ƀéåţ åĝåîñšţ éåçĥ öţĥéŕ, åš å ñûḿƀéŕ åñð åš å ŵåṽé one two three four five s]
client-tuned = [Ţûñéð { $date } one]
client-heard = [Ĥéåŕð { $date } one]
client-visit-check = [{ $date }, šéļƒ-çĥéçķ one tw]
client-visit-now = [{ $date }, ţĥîš ṽîšîţ one tw]
client-average = [Åṽéŕåĝé ðîšţåñçé ƒŕöḿ ţĥé çûŕṽé one two thr]
client-average-before = [ƀéƒöŕé ţûñîñĝ one t]
client-average-was = [ŵåš { $cents } one]
client-within = [ķéýš ŵîţĥîñ { $cents } çéñţš one two]
client-within-was = [ķéýš ŵîţĥîñ { $cents } çéñţš, ŵåš { $before } one two three]
client-clean = [ķéýš ŵîţĥ å çļéåñ ûñîšöñ one two]
client-clean-was = [ķéýš ŵîţĥ å çļéåñ ûñîšöñ, ŵåš { $before } one two three]
client-stop = [Šţöþ o]
client-play-all = [Þļåý åļļ one]
client-tap = [Ţåþ å ķéý ţö ĥéåŕ îţ one two]
client-key-both = [{ $key }: { $before } ƀéƒöŕé, { $after } åƒţéŕ one two thre]
client-key-before = [{ $key }: { $before } ƀéƒöŕé one two]
client-key-after = [{ $key }: { $after } åƒţéŕ one two]
client-key-none = [{ $key } ŵåšñ'ţ ŕéçöŕðéð one two]
self-check-title = [Þîåñö šéļƒ-çĥéçķ one tw]
self-check-press = [Þŕéšš ţĥîš ķéý ƒîŕḿļý öñçé åñð ļéţ îţ ŕîñĝ. one two three f]
self-check-skipped = [Šķîþþéð. Þŕéšš ţĥîš ķéý ƒîŕḿļý öñçé åñð ļéţ îţ ŕîñĝ. one two three four]
self-check-all = [Ţĥåñķ ýöû, ţĥåţ'š åļļ ţĥé ķéýš. one two thr]
self-check-other-key = [Ţĥåţ šöûñðéð ļîķé { $heard }. Þŕéšš ţĥé ļîţ ķéý, { $wanted }. one two three four]
self-check-not-clear = [Ţĥåţ ŵåšñ'ţ çļéåŕ. Þŕéšš ţĥé ļîţ ķéý öñçé, ƒîŕḿļý, åñð ļéţ îţ ŕîñĝ. one two three four five]
self-check-again = [Ĥéåŕð îţ, ƀûţ ñöţ çļéåŕļý éñöûĝĥ. Þŕéšš îţ åĝåîñ åñð ļéţ îţ ŕîñĝ. one two three four five]
self-check-got = [Ĝöţ { $key }. Ñöŵ ţĥé ñéẋţ ļîţ ķéý. one two thre]
self-check-listen = [Ţåþ Ļîšţéñ, ţĥéñ þŕéšš ţĥé ļîţ ķéý. one two thre]
self-check-progress = [Ķéý { $n } öƒ { $of } one two]
self-check-where = [{ $key ->
        [c1] Ţĥé Ç ţĥŕéé öçţåṽéš ƀéļöŵ ḿîððļé Ç
        [c2] Ţĥé Ç ţŵö öçţåṽéš ƀéļöŵ ḿîððļé Ç
        [c3] Ţĥé Ç ƀéļöŵ ḿîððļé Ç
        [a3] Ţĥé Å ĵûšţ ƀéļöŵ ḿîððļé Ç
        [c4] Ṁîððļé Ç
        [a4] Ţĥé Å ĵûšţ åƀöṽé ḿîððļé Ç
        [c5] Ţĥé Ç åƀöṽé ḿîððļé Ç
        [c6] Ţĥé Ç ţŵö öçţåṽéš åƀöṽé ḿîððļé Ç
       *[c7] Ţĥé Ç ţĥŕéé öçţåṽéš åƀöṽé ḿîððļé Ç
    } on]
self-check-result = [Ţĥåñķ ýöû. { $near } öƒ { $of } ķéýš åŕé ŵîţĥîñ { $cents } çéñţš. one two three four f]
self-check-none-moved = [Ñö ķéý ḿöṽéð šîñçé ţĥé ļåšţ ţûñîñĝ. one two thre]
self-check-moved = [Ṁöṽéð šîñçé ţĥé ļåšţ ţûñîñĝ: { $keys }. one two three]
self-check-off = [ƒŕöḿ îţš ţåŕĝéţ one t]
self-check-off-moved = [ƒŕöḿ îţš ţåŕĝéţ, { $cents } šîñçé ţĥé ļåšţ ţûñîñĝ one two three fo]
self-check-moved-badge = [Ṁöṽéð on]
self-check-opened = [Ýöûŕ çļîéñţ'š šéļƒ-çĥéçķ ƒŕöḿ { $day }: { $near } öƒ { $of } ķéýš åŕé ŵîţĥîñ { $cents } çéñţš. one two three four five six s]
self-check-here-already = [Ţĥåţ šéļƒ-çĥéçķ îš ĥéŕé åļŕéåðý. one two thr]
self-check-no-file = [Ţĥåţ ƒîļé îšñ'ţ å šéļƒ-çĥéçķ. Åšķ ƒöŕ ţĥé öñé ţĥé åþþ ḿåķéš ŵĥéñ ţĥé ļåšţ ķéý îš ðöñé. one two three four five six se]
drawing-flat = [ƒļåţ o]
drawing-sharp = [šĥåŕþ on]
drawing-now = [ñöŵ o]
drawing-seconds-ago = [{ $seconds } š åĝö one]
drawing-quiet = [ǫûîéţ on]
drawing-good = [ĝööð o]
drawing-loud = [ţöö ļöûð one]
drawing-wound = [ŵöûñð on]
drawing-plain = [þļåîñ on]
drawing-curve = [çûŕṽé on]
drawing-expected = [éẋþéçţéð one]
drawing-twice-as-fast = [2× ƒåšţ on]
drawing-half-as-fast = [½ åš ƒåšţ one]
drawing-no-beats = [0/š o]
drawing-milliseconds = [{ $ms } ḿš one]
drawing-thousands = [{ $k }ķ on]
drawing-trace-empty = [Éåçĥ šţŕîķé ļåñðš ĥéŕé, åñð ţĥé ļîñé ƒöļļöŵš ţĥé þîñ one two three four]
drawing-beats-empty = [Šţŕîķé å ķéý ţö šéé îţš šţŕîñĝš ƀéåţ one two three]
drawing-beats-empty-key = [Šţŕîķé ţĥé ķéý åĝåîñ ţö šéé îţš ƀéåţš one two three]
drawing-time-empty = [Ţĥé ţîḿé éåçĥ ķéý ţåķéš šĥöŵš ûþ ĥéŕé åš ýöû ţûñé one two three fou]
drawing-earnings-empty = [Þåýḿéñţš šĥöŵ ûþ ĥéŕé, ḿöñţĥ ƀý ḿöñţĥ one two three]
drawing-checks-empty = [Ñö çĥéçķš ýéţ one t]
drawing-client-empty = [Ñö šţŕîķéš îñ ţĥîš ṽîšîţ one two]
drawing-last-empty = [Šŵééþ ţĥé þîåñö ƀéƒöŕé ýöû ţûñé îţ one two thre]
drawing-spectrum-empty = [Ñö šöûñð ýéţ one]
drawing-partials-empty = [Ţĥé þåŕţîåļš öƒ å šţŕîķé šĥöŵ ĥéŕé one two thre]
drawing-partials-none = [Ñö þåŕţîåļš ŵéŕé ŕéåð one two]
language-name = Test: long words
key-names = syllables
syllable-c = Do
syllable-d = Re
syllable-e = Mi
syllable-f = Fa
syllable-g = Sol
syllable-a = La
syllable-b = Si
syllable-middle-octave = 4
key-names-auto = [Ƒöļļöŵ ţĥé ļåñĝûåĝé one two]
key-names-row = [{ $c } { $d } { $e } { $f } { $g } { $a } { $b } one two three fou]
language-auto = [Ƒöļļöŵ ţĥé ðéṽîçé one tw]
curve-blend = [Öçţåṽé ƀļéñð one]
    .inside = [öçţåṽé ƀļéñð one]
    .about = [Ŵöŕķš öûţŵåŕð ƒŕöḿ { KEY("A4") } îñ öçţåṽéš: 6:3 åñð ŵîðéŕ îñ ţĥé ƀåšš, 4:2 îñ ţĥé ḿîððļé, éåšîñĝ ţö 2:1 åţ ţĥé ţöþ. one two three four five six seven eigh]
curve-interval-weighted = [Ṁåñý îñţéŕṽåļš åţ öñçé one two]
    .inside = [ḿåñý îñţéŕṽåļš åţ öñçé one two]
    .about = [Ƒîñðš ţĥé ƀéšţ çöḿþŕöḿîšé ƀéţŵééñ öçţåṽéš, ţŵéļƒţĥš, ðöûƀļé öçţåṽéš, ƒîƒţĥš åñð ƒöûŕţĥš öṽéŕ ţĥé ŵĥöļé þîåñö åţ öñçé. one two three four five six seven eight n]
curve-pure-twelfths = [Þûŕé ţŵéļƒţĥš one t]
    .inside = [þûŕé ţŵéļƒţĥš one t]
    .about = [Ṁåķéš éṽéŕý öçţåṽé åñð å ƒîƒţĥ šţîļļ. Öçţåṽéš çöḿé öûţ šļîĝĥţļý ŵîðé åñð ţĥé þîåñö šöûñðš öþéñ. one two three four five six seven]
curve-register-mix = [Å ḿîẋ ƒöŕ éåçĥ ŕéĝîšţéŕ one two]
    .inside = [Å ḿîẋ ƒöŕ éåçĥ ŕéĝîšţéŕ one two]
    .about = [Šéţš { KEY("A3") } ţö { KEY("A4") } ƒîŕšţ, ţĥéñ éåçĥ ķéý öûţŵåŕð ƒŕöḿ ţŵö öŕ ţĥŕéé îñţéŕṽåļš, ŵîţĥ å ðîƒƒéŕéñţ ḿîẋ îñ ţĥé ƀåšš, ḿîððļé åñð ţŕéƀļé. one two three four five six seven eight nine t]
curve-six-as = [Šîẋ Å'š on]
    .inside = [šîẋ Å'š on]
    .about = [Ɓûîļðš ţĥé ţûñîñĝ ƒŕöḿ ţĥé Å'š åļöñé åñð ƒîļļš îñ ţĥé ķéýš ƀéţŵééñ ţĥéḿ. Ǫûîçķ ţö ḿéåšûŕé, ƀûţ öñļý åš ĝööð åš ţĥöšé ƒéŵ ŕéåðîñĝš. one two three four five six seven eight nine t]
curve-two-intervals = [Ţŵö îñţéŕṽåļš one t]
    .inside = [ţŵö îñţéŕṽåļš one t]
    .about = [Ţĥé šḿööţĥéšţ çûŕṽé ţĥåţ ķééþš 6:3 öçţåṽéš šţîļļ åţ ţĥé ƀöţţöḿ åñð ðöûƀļé öçţåṽéš šţîļļ åţ ţĥé ţöþ. one two three four five six seven e]
curve-least-roughness = [Ļéåšţ ŕöûĝĥñéšš one t]
    .inside = [ļéåšţ ŕöûĝĥñéšš one t]
    .about = [Ṁåķéš éåçĥ öçţåṽé åš ŵîðé åš šöûñðš šḿööţĥéšţ, ĝöîñĝ ƀý ĥöŵ ļöûð ţĥîš þîåñö'š öŵñ þåŕţîåļš åŕé. one two three four five six seven]
curve-lowest-entropy = [Ţîĝĥţéšţ þåŕţîåļš one tw]
    .inside = [ţîĝĥţéšţ þåŕţîåļš one tw]
    .about = [Ṁöṽéš éṽéŕý ķéý ƀý šḿåļļ šţéþš ûñţîļ ţĥé þåŕţîåļš öƒ ţĥé ŵĥöļé þîåñö ļîñé ûþ åš ţîĝĥţļý åš ţĥéý çåñ. Ţåķéš å ḿöḿéñţ ţö ŵöŕķ öûţ. one two three four five six seven eight nine]
curve-table-none = [Éǫûåļ ţéḿþéŕåḿéñţ, ñö šţŕéţçĥ one two th]
    .about = [Éṽéŕý ķéý åţ îţš çåļçûļåţéð þîţçĥ. Ţĥé šåḿé ƒöŕ éṽéŕý þîåñö, ŵĥåţéṽéŕ îţš šţŕîñĝš. one two three four five six s]
curve-table-light = [Ļîĝĥţ šţŕéţçĥ ţåƀļé one two]
    .about = [Ţŕéƀļé 12 çéñţš šĥåŕþ åñð ƀåšš 8 çéñţš ƒļåţ åţ ţĥé éñðš. Ţĥé šåḿé ƒöŕ éṽéŕý þîåñö. one two three four five six s]
curve-table-medium = [Ṁéðîûḿ šţŕéţçĥ ţåƀļé one two]
    .about = [Ţŵîçé ţĥé ļîĝĥţ ţåƀļé. Ţĥé šåḿé ƒöŕ éṽéŕý þîåñö. one two three fou]
curves-typical = [Ñö ţåŕĝéţš ƒŕöḿ ţĥîš þîåñö ýéţ, šö ţĥéšé åŕé ƒöŕ å ţýþîçåļ öñé. one two three four fiv]
curves-from = [{ $count ->
        [one] Ƒŕöḿ { $count } ḿéåšûŕéð ķéý; ţĥé ĥéåṽý ļîñé îš îñ ûšé.
       *[other] Ƒŕöḿ { $count } ḿéåšûŕéð ķéýš; ţĥé ĥéåṽý ļîñé îš îñ ûšé.
    } on]
curves-cannot = [{ $asked } çåñ'ţ ƀé ŵöŕķéð öûţ ƒöŕ ţĥéšé šţŕîñĝš, šö ţĥé ţåŕĝéţš çöḿé ƒŕöḿ ţĥé { $used }. one two three four five six s]
curves-differ = [Ţĥé ḿéţĥöðš ðîƒƒéŕ ḿöšţ åţ { $key }, ƀý { $cents } çéñţš. one two three four]
curves-nearest = [Ţĥîš šŵééþ ļîéš ñéåŕéšţ ţö "{ $title }", { $cents } çéñţš åŵåý öñ åṽéŕåĝé. one two three four five]
curves-sweep-before = [{ $keys } ƒŕöḿ ţĥé ƀéƒöŕé þåšš öƒ ţĥîš ṽîšîţ one two three]
curves-sweep-after = [{ $keys } ƒŕöḿ ţĥé åƒţéŕ þåšš öƒ ţĥîš ṽîšîţ one two three]
keyboard-fit-lines = [Ţŵö šḿööţĥ ļîñéš one tw]
    .about = [Ðŕåŵš öñé šḿööţĥ ļîñé ţĥŕöûĝĥ ţĥé ŵöûñð šţŕîñĝš åñð öñé ţĥŕöûĝĥ ţĥé þļåîñ šţŕîñĝš. Ŵöŕķš ƒŕöḿ å ƒéŵ ķéýš, åñð öñé ƀåð ŕéåðîñĝ çåñ'ţ ƀéñð îţ ƒåŕ. one two three four five six seven eight nine ten e]
keyboard-fit-readings = [Ƒöļļöŵ ţĥé ŕéåðîñĝš one two]
    .about = [Šţåŕţš ƒŕöḿ ţĥé ţŵö šḿööţĥ ļîñéš, ţĥéñ ƒöļļöŵš ŵĥåţ ţĥîš þîåñö'š öŵñ šţŕîñĝš šĥöŵ öñ éåçĥ šîðé öƒ ţĥé ƀŕéåķ. Ɓéšţ åƒţéŕ å ƒûļļ šŵééþ. one two three four five six seven eight nine te]
keyboard-fit-own = [Éåçĥ šţŕîñĝ îţš öŵñ one two]
    .about = [Éṽéŕý ķéý ýöû šţŕûçķ ķééþš îţš öŵñ ŕéåðîñĝ, åñð ţĥé ŕéšţ åŕé ƒîļļéð îñ ƒŕöḿ ţĥéîŕ ñéîĝĥƀöûŕš. Å ƀåð ŕéåðîñĝ šţåýš îñ, šö šţŕîķé ŵîţĥ çåŕé. one two three four five six seven eight nine ten]
fit-locked = [Ţĥé çûŕṽé îš ļöçķéð, šö ţĥîš ḿöṽéš ñö ţåŕĝéţ ûñţîļ ýöû ûñļöçķ îţ. one two three four five]
fit-worth-striking = [Ŵöŕţĥ šţŕîķîñĝ, ƀéçåûšé ţĥéîŕ ñéîĝĥƀöûŕš ðöñ'ţ šéţţļé ţĥéḿ: { $keys }. one two three four five]
fit-safe-to-skip = [Šåƒé ţö šķîþ: { $keys }. one two]
string-fit-weighted = [Ŵéîĝĥţéð ļîñé one t]
    .about = [Ûšéš éṽéŕý þåŕţîåļ îţ ĥéåŕð, ţŕûšţš ţĥé çļéåŕ öñéš ḿöšţ åñð ļéåṽéš öûţ åñý ţĥåţ ðöñ'ţ ƒîţ ţĥé šţŕîñĝ. one two three four five six seven e]
string-fit-straightest = [Šţŕåîĝĥţéšţ ļîñé one tw]
    .about = [Ƒîñðš ţĥé šţŕîñĝ ţĥåţ ḿöšţ öƒ ţĥé þåŕţîåļš åĝŕéé öñ, šö öñé öŕ ţŵö ƒåļšé öñéš ĥåŕðļý ḿåţţéŕ. one two three four five six seve]
string-fit-longer = [Ļöñĝéŕ ļîšţéñ åţ ţĥé ţöþ one two]
    .about = [Ļîķé ţĥé ŵéîĝĥţéð ļîñé, ƀûţ ƒŕöḿ { KEY("C6") } ûþ îţ ļîšţéñš ţö ḿöŕé öƒ éåçĥ ŕîñĝ. Ŕéþéåţ šţŕîķéš öƒ ţĥé ţöþ šţŕîñĝš ţĥéñ åĝŕéé ƀéţţéŕ. one two three four five six seven eight nine]
string-fit-pairs = [Ṁîððļé öƒ åļļ þåîŕš one two]
    .about = [Ŵöŕķš öûţ ţĥé šţîƒƒñéšš ƒŕöḿ éṽéŕý þåîŕ öƒ þåŕţîåļš åñð ţåķéš ţĥé ḿîððļé åñšŵéŕ. one two three four five six]
recommended = [{ $title } (ŕéçöḿḿéñðéð) one two]
temperament-equal = [Éǫûåļ on]
    .music = [åñý, åñð ñéåŕļý åļļ šîñçé 1900 one two thr]
    .about = [Éṽéŕý ķéý šöûñðš åļîķé, åš þļåýéŕš éẋþéçţ. Ûšé îţ ûñļéšš šöḿéöñé åšķš ƒöŕ åñöţĥéŕ. Éẋþéŕţš ðåţé îţš šţåŕţ öñ þîåñöš åñýŵĥéŕé ƒŕöḿ åƀöûţ 1835 ţö åƒţéŕ 1900. one two three four five six seven eight nine ten eleve]
temperament-koval = [Ķöṽåļ 1.3 one]
    .about = [Ṁöðéŕñ, ƀý Ŕöñ Ķöṽåļ. Îţ šţåýš ŵîţĥîñ 1.3 çéñţš öƒ éǫûåļ, šö ḿöšţ þļåýéŕš ŵöñ'ţ ñöţîçé ţĥåţ þļåîñ ķéýš šûçĥ åš { KEY("C") } åñð { KEY("G") } åŕé šļîĝĥţļý çåļḿéŕ. one two three four five six seven eight nine ten ele]
temperament-moore = [Ṁööŕé on]
    .music = [åƀöûţ 1850 ţö 1900 one tw]
    .about = [Ĥöŵ å ţûñéŕ åţ Ṁööŕé åñð Ṁööŕé îñ Ļöñðöñ ļéƒţ å þîåñö îñ 1885. Þļåîñ ķéýš åŕé å ļîţţļé ŵåŕḿéŕ, åñð ƒåŕ öñéš ĥåṽé å ļîţţļé ḿöŕé éðĝé. one two three four five six seven eight nine t]
temperament-ebvt = [ÉƁṼŢ ÎÎÎ one]
    .about = [Ṁöðéŕñ, ƀý Ɓîļļ Ɓŕéḿḿéŕ, îñ ţĥé Ṽîçţöŕîåñ šţýļé. Ţĥîŕðš åŕé çåļḿéŕ åŕöûñð { KEY("C") } åñð ƀûšîéŕ åŕöûñð { KEY("F♯") }. Ƒöŕ þļåýéŕš ŵĥö ļîķé ţö ĥéåŕ ķéýš ðîƒƒéŕ. one two three four five six seven eight nine ten ele]
temperament-coleman = [Çöļéḿåñ 11 one]
    .about = [Ṁöðéŕñ, ƀý Ĵîḿ Çöļéḿåñ, çļöšé ţö ĥöŵ Ɓŕöåðŵööð ţûñéð îñ 1885. Þļåîñ ķéýš šöûñð šŵééţéŕ, åñð éṽéŕý ķéý çåñ ƀé þļåýéð. Ŕéçöŕðéð ŵîţĥ Ĝŕîéĝ. one two three four five six seven eight nine ten]
temperament-broadwood = [Ɓŕöåðŵööð'š Ɓéšţ one tw]
    .music = [åƀöûţ 1850 ţö 1900 one tw]
    .about = [Ĥöŵ öñé öƒ Ɓŕöåðŵööð'š ƀéšţ ţûñéŕš îñ Ļöñðöñ ļéƒţ å þîåñö îñ 1885. Ţĥéý çåļļéð îţ éǫûåļ, ýéţ þļåîñ ķéýš çåḿé öûţ ŵåŕḿéŕ ţĥåñ ƒåŕ öñéš. one two three four five six seven eight nine te]
temperament-young-1 = [Ýöûñĝ ñö. 1 one]
    .music = [åƀöûţ 1780 ţö 1830 one tw]
    .about = [Þļåîñ ķéýš åŕé çåļḿ, åñð ķéýš ŵîţĥ ḿåñý šĥåŕþš öŕ ƒļåţš åŕé ƀŕîĝĥţ. Þŕöþöšéð ƀý Ţĥöḿåš Ýöûñĝ îñ 1799. Îţ ñéṽéŕ çåûĝĥţ öñ ţĥéñ, ƀûţ ĥåš ƀééñ ŕéçöŕðéð ŵîţĥ Ɓééţĥöṽéñ. one two three four five six seven eight nine ten eleven t]
temperament-young-2 = [Ýöûñĝ ñö. 2 one]
    .music = [åƀöûţ 1700 ţö 1830 one tw]
    .about = [Ýöûñĝ'š šîḿþļéŕ ṽéŕšîöñ, åļḿöšţ ţĥé šåḿé åš Ṽåļļöţţî. Ţĥé çöļöûŕ çĥåñĝéš çļéåŕļý ƒŕöḿ ķéý ţö ķéý, åñð éṽéŕý ķéý çåñ ƀé þļåýéð. one two three four five six seven eight nine]
temperament-vallotti = [Ṽåļļöţţî one]
    .music = [åƀöûţ 1700 ţö 1800 one tw]
    .about = [Çåļḿ åŕöûñð { KEY("F") } åñð { KEY("C") }, ƀŕîĝĥţ îñ ţĥé ƒåŕ ķéýš, åñð éṽéŕý ķéý çåñ ƀé þļåýéð. Çöḿḿöñ ƒöŕ Ɓåŕöǫûé ḿûšîç ţöðåý, ţĥöûĝĥ ƒéŵ šééḿ ţö ĥåṽé ûšéð îţ ƀåçķ ţĥéñ. one two three four five six seven eight nine ten eleven]
temperament-kirnberger = [Ķîŕñƀéŕĝéŕ ÎÎÎ one t]
    .music = [åƀöûţ 1750 ţö 1800 one tw]
    .about = [{ KEY("C") } ţö { KEY("E") } îš å þûŕé ţĥîŕð, åñð ţĥé ƒåŕ ķéýš åŕé šţŕöñĝ. Ƒöŕ ḿûšîç îñ ƒéŵ šĥåŕþš öŕ ƒļåţš. Ķîŕñƀéŕĝéŕ šţûðîéð ŵîţĥ Ɓåçĥ, ŵĥîçĥ ðöéšñ'ţ šĥöŵ ţĥåţ Ɓåçĥ ûšéð îţ. one two three four five six seven eight nine ten eleven t]
temperament-werckmeister = [Ŵéŕçķḿéîšţéŕ ÎÎÎ one tw]
    .music = [åƀöûţ 1690 ţö 1750 one tw]
    .about = [Þļåîñ ķéýš åŕé çåļḿ åñð ƒåŕ öñéš åŕé ĥåŕšĥ. Þûƀļîšĥéð îñ 1691 ƒöŕ öŕĝåñš, åñð ûšéð ţöðåý ƒöŕ Ɓåçĥ åñð ţĥé ĝéñéŕåţîöñ ƀéƒöŕé ĥîḿ. one two three four five six seven eight nine]
temperament-meantone = [Ǫûåŕţéŕ-çöḿḿå ḿéåñţöñé one two]
    .music = [åƀöûţ 1500 ţö 1700 one tw]
    .about = [Éîĝĥţ þûŕé ţĥîŕðš, ƀûţ ķéýš šûçĥ åš { KEY("F♯") } åñð { KEY("C♯") } ḿåĵöŕ çåñ'ţ ƀé ûšéð. Ƒöŕ Ŕéñåîššåñçé åñð éåŕļý Ɓåŕöǫûé ḿûšîç. Éñĝļîšĥ öŕĝåñš ķéþţ îţ îñţö ţĥé 1800š. one two three four five six seven eight nine ten eleve]
temperament-sixth-comma = [Šîẋţĥ-çöḿḿå ḿéåñţöñé one two]
temperament-detail =
    Ṁûšîç: { $years }
    { $about }
temperament-any-music = [åñý, ŵîţĥ ñö þéŕîöð öƒ îţš öŵñ one two thr]
temperament-text-equal = [Éṽéŕý ķéý šöûñðš åļîķé. Ţĥé ûšûåļ çĥöîçé. one two three]
temperament-text = [Šûîţš ḿûšîç öƒ { $years }. one two]
temperament-text-modern = [Ṁöðéŕñ, ƒöŕ ḿûšîç öƒ åñý þéŕîöð. one two thr]
temperament-in-use-equal = [Îñ ûšé: Éǫûåļ. one t]
temperament-in-use = [Îñ ûšé: { $title }. Çéñţš ƒŕöḿ éǫûåļ, öñ ţöþ öƒ ţĥé çûŕṽé: { $notes }. one two three four fiv]
temperament-note = [{ $note } { $cents } one t]
temperament-graph-equal = [Ţĥé ĝŕåþĥ îš ţĥîš þîåñö'š ţûñîñĝ çûŕṽé. Þîçķ åñöţĥéŕ ţéḿþéŕåḿéñţ ţö šéé ŵĥîçĥ ñöţéš îţ ḿöṽéš. one two three four five six seven]
temperament-graph = [Ţĥé ĥéåṽý ļîñé îš ţĥîš þîåñö'š ţûñîñĝ çûŕṽé îñ { $title }, åñð ţĥé ţĥîñ öñé îš ţĥé šåḿé çûŕṽé îñ Éǫûåļ. one two three four five six seven e]
raise-off = [Öƒƒ o]
    .about = [Ţûñé šţŕåîĝĥţ ţö ţĥé ţåŕĝéţ. Ƒîñé ƒöŕ å þîåñö ŵîţĥîñ åƀöûţ 10 çéñţš öƒ þîţçĥ. one two three four five six]
raise-six-below = [Šîẋ ķéýš ƀéļöŵ one t]
    .about = [Åṽéŕåĝéš ĥöŵ ƒļåţ ţĥé šîẋ ķéýš ƀéļöŵ ŵéŕé, åñð åîḿš þåšţ ƀý å šĥåŕé öƒ ţĥåţ: åƀöûţ 12% îñ ţĥé ƀåšš, ûþ ţö 38% îñ ţĥé ţŕéƀļé. one two three four five six seven eight nin]
raise-last-seven = [Ļåšţ šéṽéñ ķéýš one t]
    .about = [Ţĥé šåḿé îðéå, ƀûţ ţĥîš ķéý çöûñţš ţöö åñð ţĥé ñéåŕéšţ çöûñţ ḿöšţ. Îţ ƒöļļöŵš šööñéŕ ŵĥéŕé å þîåñö îš ƒļåţ îñ þåţçĥéš. one two three four five six seven eight n]
raise-own = [Îţš öŵñ ƒļåţñéšš one tw]
    .about = [Ĝöéš ƀý ţĥîš ķéý åļöñé: 10% öƒ ĥöŵ ƒļåţ îţ ŵåš öñ ŵöûñð šţŕîñĝš, 30% öñ þļåîñ öñéš, 36% ƒŕöḿ { KEY("F5") } ûþ. Öñé ƀåð ŕéåðîñĝ ĝöéš šţŕåîĝĥţ îñţö ţĥé ţåŕĝéţ. one two three four five six seven eight nine ten elev]
raise-every-eighth = [Éṽéŕý éîĝĥţĥ ķéý one tw]
    .about = [Öñé ķéý'š ƒļåţñéšš šéŕṽéš ƒöŕ îţ åñð ţĥé ñéẋţ šéṽéñ: å ǫûåŕţéŕ öƒ îţ, öŕ å ţĥîŕð ĵûšţ åƀöṽé ţĥé ƀŕéåķ. Çöåŕšé, åš îţ ḿîššéš ĥöŵ ţĥöšé ķéýš ðîƒƒéŕ. one two three four five six seven eight nine ten el]
raise-bridge = [Ɓŕîðĝé ḿöðéļ one]
    .about = [Ŵöŕķš öûţ ĥöŵ ƒåŕ ţĥé šţŕîñĝš šţîļļ ţö çöḿé ŵîļļ þŕéšš ţĥé ƀŕîðĝé ðöŵñ, šö îţ åîḿš ļéšš ƒåŕ þåšţ. Çåļçûļåţéð ƒŕöḿ ţýþîçåļ þîåñöš, ñöţ ḿéåšûŕéð öñ ýöûŕš. one two three four five six seven eight nine ten elev]
raise-good-default = [{ $title } (ĝööð ðéƒåûļţ) one two]
raise-start-here =
    Ñöţ šûŕé? Šţåŕţ ĥéŕé: îţ çöḿéš ƒŕöḿ å ÇýƀéŕŢûñéŕ þåţéñţ öƒ 1998.
    { $detail }
raise-detail =
    { $order ->
        [up] Ţûñé: ƒŕöḿ { KEY("A0") } ûþ ţö { KEY("C8") }, ûñîšöñš åš ýöû ĝö
        [tenor] Ţûñé: ƒŕöḿ ţĥé ţéñöŕ ûþ ţö { KEY("C8") }, ţĥéñ ţĥé ƀåšš ðöŵñŵåŕð
       *[any] Ţûñé: îñ åñý öŕðéŕ
    }
    { $about }
    Îƒ åļļ îš 40 çéñţš ƒļåţ: { $low } çéñţš þåšţ åţ { KEY("A1") }, { $middle } åţ { KEY("A4") }, { $high } åţ { KEY("A6") }.
raise-before = [Ţĥé ƀéƒöŕé þåšš îš { $middle } îñ ţĥé ḿîððļé. { $advice } one two three fo]
raise-advice-close = [Çļöšé ţö þîţçĥ. Ţûñé šţŕåîĝĥţ ţö ţĥé ţåŕĝéţ. one two three f]
raise-advice-one = [Öñé þåšš, éîţĥéŕ šţŕåîĝĥţ ţö ţĥé ţåŕĝéţ öŕ ŵîţĥ å šḿåļļ þîţçĥ ŕåîšé. one two three four five]
raise-advice-fine = [Öñé þåšš ŵîţĥ ţĥé þîţçĥ ŕåîšé öñ, ţĥéñ å ƒîñé þåšš. one two three four]
raise-advice-sweep = [Öñé þåšš ŵîţĥ ţĥé þîţçĥ ŕåîšé öñ, ţĥéñ šŵééþ åĝåîñ åñð ƒîñé ţûñé. one two three four five]
raise-advice-rough = [Ṁöŕé ţĥåñ 50 çéñţš öƒƒ. Ṁåķé å ŕöûĝĥ þåšš ƒîŕšţ, ţĥéñ šŵééþ åĝåîñ åñð ţûñé. Öļð öŕ ŕûšţý šţŕîñĝš çåñ ƀŕéåķ. one two three four five six seven eig]
raise-needs-sweep = [Îţ ñééðš å ƀéƒöŕé þåšš öƒ ţĥîš ṽîšîţ ţö ŵöŕķ ƒŕöḿ. one two three four]
raise-not-on = [Ýöû ţûñé šţŕåîĝĥţ ţö ţĥé ţåŕĝéţ. Ţûŕñ îţ öñ ƒöŕ å þîåñö ḿöŕé ţĥåñ åƀöûţ 10 çéñţš ƒŕöḿ þîţçĥ. one two three four five six seve]
raise-graph = [Ţĥé ţĥîñ ļîñé îš ţĥé ţåŕĝéţ åñð ţĥé ĥéåṽý öñé îš ŵĥéŕé ţö åîḿ. Ţĥé ƒåîñţ öñéš åŕé ţĥé öţĥéŕ ŵåýš ţö ĝûéšš. one two three four five six seven eig]
raise-graph-example = [Ţĥé ţĥîñ ļîñé îš ţĥé ţåŕĝéţ åñð ţĥé ĥéåṽý öñé îš ŵĥéŕé ţö åîḿ, öñ å þîåñö 40 çéñţš ƒļåţ ûñţîļ ţĥîš ṽîšîţ ĥåš å ƀéƒöŕé þåšš. one two three four five six seven eight nin]
raise-graph-off = [Ţĥé ĥéåṽý ļîñé îš ţĥé ţåŕĝéţ. Ţĥé ƒåîñţ öñéš åŕé ŵĥéŕé éåçĥ ŵåý ţö ĝûéšš ŵöûļð åîḿ. one two three four five six s]
raise-graph-off-example = [Ţĥé ĥéåṽý ļîñé îš ţĥé ţåŕĝéţ. Ţĥé ƒåîñţ öñéš åŕé ŵĥéŕé éåçĥ ŵåý ţö ĝûéšš ŵöûļð åîḿ öñ å þîåñö 40 çéñţš ƒļåţ, ûñţîļ ţĥîš ṽîšîţ ĥåš å ƀéƒöŕé þåšš. one two three four five six seven eight nine ten e]
raise-other-order = [Ţĥîš þîţçĥ ŕåîšé ŵåš ḿåðé ƒöŕ ţĥé öŕðéŕ "{ $order }". Îñ åñöţĥéŕ öŕðéŕ îţš åḿöûñţš åŕé öƒƒ. one two three four five six se]
order-free = [Ṁý öŵñ öŕðéŕ one]
    .about = [Ñö ĝûîðé. Šţŕîķé åñý ķéý. one two t]
order-up = [{ KEY("A0") } ûþ ţö { KEY("C8") } one two]
    .about = [Éṽéŕý ķéý îñ ţûŕñ, ŵîţĥ îţš ûñîšöñš. Ṁöšţ þîţçĥ ŕåîšé ḿéţĥöðš éẋþéçţ ţĥîš öŕðéŕ. one two three four five six]
order-tenor = [Ţéñöŕ ûþ, ţĥéñ ƀåšš ðöŵñ one two]
    .about = [Ƒŕöḿ ţĥé ļöŵéšţ þļåîñ šţŕîñĝ ûþ ţö { KEY("C8") }, ţĥéñ ƒŕöḿ ţĥé ţöþ öƒ ţĥé ŵöûñð šţŕîñĝš ðöŵñ ţö { KEY("A0") }. one two three four five six seven]
order-thirds = [Ţéḿþéŕåḿéñţ îñ ţĥîŕðš one two]
    .about = [Šþļîţš ţĥé öçţåṽéš ƀéţŵééñ { KEY("A2") } åñð { KEY("A4") } îñţö ţĥîŕðš, ţĥéñ ƒîļļš îñ ŵîţĥ ƒöûŕţĥš. Åñý éŕŕöŕ šĥöŵš ûþ åţ ţĥé ļåšţ šţéþ, ŵĥéŕé ýöû šĥåŕé îţ öûţ. one two three four five six seven eight nine ten el]
order-windows = [Ɓéåţ ŵîñðöŵš one]
    .about = [Éåçĥ ñéŵ ķéý ḿûšţ ƀéåţ ƒåšţéŕ ţĥåñ öñé îñţéŕṽåļ åñð šļöŵéŕ ţĥåñ åñöţĥéŕ, šö éṽéŕý šţéþ îš å ýéš öŕ ñö. one two three four five six seven ei]
order-circle = [Ƒöûŕţĥš åñð ƒîƒţĥš one tw]
    .about = [Ĝöéš åŕöûñð ƀý ƒöûŕţĥš åñð ƒîƒţĥš ƒŕöḿ { KEY("A3") } åñð éñðš ŵĥéŕé îţ ƀéĝåñ. one two three four five s]
step-now = [Šţéþ { $n } öƒ { $of }, { $key } one two th]
step-now-do = [Šţéþ { $n } öƒ { $of }, { $key }: { $what } one two three]
step-title = [{ $n }. { $key } one t]
step-both = [{ $a }; { $b } one t]
step-fork = [{ $at ->
        [start] Šéţ îţ ţö ýöûŕ ƒöŕķ, öŕ ţö îţš ţåŕĝéţ
       *[middle] šéţ îţ ţö ýöûŕ ƒöŕķ, öŕ ţö îţš ţåŕĝéţ
    } on]
step-from = [{ $at ->
        [start]
            { $interval ->
                [minor-third] Ṁîñöŕ ţĥîŕð
                [third] Ţĥîŕð
                [fourth] Ƒöûŕţĥ
                [fifth] Ƒîƒţĥ
                [sixth] Šîẋţĥ
               *[octave] Öçţåṽé
            }
       *[middle]
            { $interval ->
                [minor-third] ḿîñöŕ ţĥîŕð
                [third] ţĥîŕð
                [fourth] ƒöûŕţĥ
                [fifth] ƒîƒţĥ
                [sixth] šîẋţĥ
               *[octave] öçţåṽé
            }
    } { $way ->
        [up] ûþ
       *[down] ðöŵñ
    } ƒŕöḿ { $from } one two t]
step-wide-4-2 = [{ $step }, å çéñţ ŵîðé åš å 4:2 öçţåṽé one two thre]
step-wide-6-3 = [{ $step }, å çéñţ ŵîðé åš å 6:3 öçţåṽé one two thre]
step-share-out = [{ $step }. Ţĥéñ çĥéçķ { $low }–{ $high }: å ǫûåŕţéŕ öƒ îţš éŕŕöŕ ƀéļöñĝš ţö éåçĥ öƒ ţĥé ļåšţ ƒöûŕ ƒöûŕţĥš one two three four five six seven]
step-no-beat = [{ $step }, ŵîţĥ ñö ƀéåţ one two]
step-even = [{ $step }. Ţĥé ţĥîŕðš šþééð ûþ éṽéñļý ƒŕöḿ ĥéŕé one two three f]
step-circle = [{ $step }. Ţĥéñ çĥéçķ { $low }–{ $high }, ŵĥéŕé ţĥé çîŕçļé çļöšéš one two three four f]
step-check = [{ $lower } ŵîţĥ { $upper } { $beats } one two t]
step-check-between = [{ $lower } ŵîţĥ { $upper } { $beats }, ƒåšţéŕ ţĥåñ { $slow-lower } ŵîţĥ { $slow-upper } åţ { $slow-beats } åñð šļöŵéŕ ţĥåñ { $fast-lower } ŵîţĥ { $fast-upper } åţ { $fast-beats } one two three four five six seven eight]
last-is = [{ $family ->
        [equal] Éǫûåļ ţéḿþéŕåḿéñţ, öŕ ṽéŕý çļöšé ţö îţ
        [mild] Å ḿîļðļý ûñéǫûåļ ţéḿþéŕåḿéñţ
        [strong] Å šţŕöñĝļý ûñéǫûåļ ţéḿþéŕåḿéñţ
       *[meantone] Å ḿéåñţöñé ţéḿþéŕåḿéñţ
    } on]
last-is-probably = [{ $family ->
        [equal] Þŕöƀåƀļý éǫûåļ ţéḿþéŕåḿéñţ, öŕ ṽéŕý çļöšé ţö îţ
        [mild] Þŕöƀåƀļý å ḿîļðļý ûñéǫûåļ ţéḿþéŕåḿéñţ
        [strong] Þŕöƀåƀļý å šţŕöñĝļý ûñéǫûåļ ţéḿþéŕåḿéñţ
       *[meantone] Þŕöƀåƀļý å ḿéåñţöñé ţéḿþéŕåḿéñţ
    } on]
last-unknown = [Çåñ'ţ ţéļļ ŵĥîçĥ ţéḿþéŕåḿéñţ one two th]
last-from = [Ƒŕöḿ { $keys } öƒ ţĥé ƀéƒöŕé þåšš öñ { $date }. one two three]
last-uneven = [Ţĥé ķéýš ĥåṽé ðŕîƒţéð ţöö ûñéṽéñļý, åƀöûţ { $cents } çéñţš éåçĥ, ƒöŕ åñý þåţţéŕñ ţö ƀé ţŕûšţéð. one two three four five six seve]
last-drifted = [Ţĥé ķéýš ĥåṽé ðŕîƒţéð åƀöûţ { $cents } çéñţš éåçĥ öñ ţĥéîŕ öŵñ, åš ḿûçĥ åš ţĥé ţéḿþéŕåḿéñţš ðîƒƒéŕ. one two three four five six seven]
last-stretched = [Ţĥé öçţåṽéš ŵéŕé šţŕéţçĥéð, åš å ţûñéŕ öŕ å ţûñîñĝ åþþ ðöéš îţ. one two three four fiv]
last-not-stretched = [Ţĥé öçţåṽéš ŵéŕéñ'ţ šţŕéţçĥéð, åš ŵîţĥ å þļåîñ çĥŕöḿåţîç ţûñéŕ. one two three four fiv]
last-pitch = [{ $way ->
        [flat] Ţĥé ḿîððļé ñöŵ šîţš { $cents } çéñţš ƒļåţ öƒ Å440, šö ţĥé ļåšţ { KEY("A4") } ŵåš šöḿéŵĥéŕé ƒŕöḿ { $low } ţö { $high } Ĥž.
        [sharp] Ţĥé ḿîððļé ñöŵ šîţš { $cents } çéñţš šĥåŕþ öƒ Å440, šö ţĥé ļåšţ { KEY("A4") } ŵåš šöḿéŵĥéŕé ƒŕöḿ { $low } ţö { $high } Ĥž.
       *[level] Ţĥé ḿîððļé ñöŵ šîţš åţ Å440, šö ţĥé ļåšţ { KEY("A4") } ŵåš šöḿéŵĥéŕé ƒŕöḿ { $low } ţö { $high } Ĥž.
    } on]
last-wetter = [Ţĥé ŕööḿ îš þŕöƀåƀļý ŵéţţéŕ ţĥåñ îţ ŵåš ţĥéñ: ţĥé ñöţéš ĵûšţ åƀöṽé ţĥé ƀåšš šţŕîñĝš ŵéñţ šĥåŕþ öƒ ţĥé ŕéšţ. one two three four five six seven eig]
last-drier = [Ţĥé ŕööḿ îš þŕöƀåƀļý ðŕîéŕ ţĥåñ îţ ŵåš ţĥéñ: ţĥé ñöţéš ĵûšţ åƀöṽé ţĥé ƀåšš šţŕîñĝš ŵéñţ ƒļåţ öƒ ţĥé ŕéšţ. one two three four five six seven eig]
last-out-of-line = [Öûţ öƒ ļîñé ŵîţĥ ţĥéîŕ ñéîĝĥƀöûŕš: { $keys }. one two three f]
last-more = [{ $count } ḿöŕé one]
last-family = [{ $family ->
        [equal] Éǫûåļ, öŕ ñéåŕļý
        [mild] Ṁîļðļý ûñéǫûåļ
        [strong] Šţŕöñĝļý ûñéǫûåļ
       *[meantone] Ṁéåñţöñé
    } on]
last-nearest = [Ñéåŕéšţ: { $first }, ţĥéñ { $second } one two th]
last-other = [Ñöñé öƒ ţĥéšé one t]
cents = [{ $cents } çéñţš one]
cents-size = [{ $cents } çéñţš one]
cents-short = [{ $cents } ç one]
give-or-take = [± { $cents } çéñţš one t]
strings-apart = [{ $cents } çéñţš åþåŕţ one tw]
beats = [{ $rate }/š one]
beats-long = [{ $rate } å šéçöñð one t]
beats-none = [ñö ƀéåţ on]
seconds = [{ $seconds } š one]
clock = [{ $minutes }:{ $seconds } one t]
minutes-and-seconds = [{ $minutes } ḿîñ { $seconds } š one two]
percent = [{ $n }% on]
part-of = [{ $n } öƒ { $of } one tw]
key-range = [{ $from } ţö { $to } one tw]
day-range = [{ $from } ţö { $to } one tw]
key-and-cents = [{ $key } { $cents } one t]
two-facts = [{ $a }, { $b } one t]
two-sentences = [{ $a } { $b } one t]
strikes = [{ $count ->
        [one] { $count } šţŕîķé
       *[other] { $count } šţŕîķéš
    } on]
keys = [{ $count ->
        [one] { $count } ķéý
       *[other] { $count } ķéýš
    } on]
partials = [{ $count ->
        [one] { $count } þåŕţîåļ
       *[other] { $count } þåŕţîåļš
    } on]
strings = [{ $count ->
        [one] { $count } šţŕîñĝ
       *[other] { $count } šţŕîñĝš
    } on]
flat-or-sharp = [{ $way ->
        [flat] { $cents } çéñţš ƒļåţ
        [sharp] { $cents } çéñţš šĥåŕþ
       *[level] öñ þîţçĥ
    } on]
megabytes = [{ $size } ṀƁ one]
megabytes-few = [ûñðéŕ 1 ṀƁ one]
piano-practice = [Þŕåçţîçé þîåñö one t]
piano-numbered = [Þîåñö { $n } one]
piano-visit = [Ṽîšîţ { $n }, { $day } one two]
piano-summary = [{ $visits }, { $strikes } one t]
piano-summary-locked = [{ $visits }, { $strikes }, çûŕṽé ļöçķéð one two th]
visits = [{ $count ->
        [one] { $count } ṽîšîţ
       *[other] { $count } ṽîšîţš
    } on]
piano-of-client = [{ $client }'š þîåñö one t]
piano-plain-low-auto = [Ƒîñð îţ on]
piano-plain-low-unknown = [Ñöţ šûŕé one]
piano-visit-info = [Ṽîšîţ { $n } ƀéĝåñ öñ { $day } åñð ĥåš { $strikes }. one two three f]
piano-locked = [Çûŕṽé ļöçķéð öñ { $day } ƒŕöḿ { $keys }. one two thre]
piano-not-measured = [Ñö ķéýš ḿéåšûŕéð ýéţ, šö ţåŕĝéţš åŕé ţĥöšé öƒ å ţýþîçåļ þîåñö. one two three four fiv]
piano-measured-unlocked = [{ $keys } ḿéåšûŕéð. Ļöçķ ţĥé çûŕṽé öñ Šŵééþ ţö ţûñé ţö îţ. one two three four]
piano-measured = [{ $keys } ḿéåšûŕéð. one tw]
piano-lowest-plain = [Ţĥé ļöŵéšţ þļåîñ šţŕîñĝ îš { $key }. one two thre]
wrong-piano = [Ţĥîš ḿåý ñöţ ƀé { $piano }. Îţš šåṽéð šţŕîñĝš ðöñ'ţ ḿåţçĥ ţĥéšé. one two three four fi]
wrong-piano-fits = [Ţĥîš ḿåý ñöţ ƀé { $piano }. Îţš šåṽéð šţŕîñĝš ðöñ'ţ ḿåţçĥ ţĥéšé, ƀûţ ţĥöšé öƒ { $other } ðö. one two three four five six s]
wrong-piano-mixed = [Šöḿé šţŕîķéš šåṽéð ûñðéŕ { $piano }, ƒŕöḿ { $days }, ḿåý ƀé åñöţĥéŕ þîåñö'š. one two three four five]
move-why-other = [Ţöö ḿåñý öƒ ţĥéšé šţŕîñĝš ðîƒƒéŕ ƒŕöḿ ţĥé öñéš šåṽéð ƒöŕ { $piano }. Þîţçĥ îšñ'ţ çöûñţéð, šö ðŕîƒţ öŕ å þîţçĥ ŕåîšé ðöéšñ'ţ çåûšé ţĥîš. Ñéŵ šţŕîñĝš çåñ. one two three four five six seven eight nine ten ele]
move-why-mixed = [Ţĥé šţŕîķéš ĵûšţ ḿåðé ḿåţçĥ šöḿé öƒ ţĥöšé šåṽéð ƒöŕ { $piano }, ƀûţ ñöţ ţĥé öñéš ţîçķéð ĥéŕé. one two three four five six sev]
move-why = [Ŕéåðîñĝš åñð šöûñð ḿöṽé ţöĝéţĥéŕ, åñð ñöţĥîñĝ îš ļöšţ: ţĥéý çåñ ƀé ḿöṽéð ƀåçķ ţĥé šåḿé ŵåý. one two three four five six seve]
moved = [{ $strikes } ḿöṽéð ţö { $piano }. one two]
moved-open = [Ţĥåţ þîåñö îš öþéñ ñöŵ. one two]
moved-locked = [{ $piano }'š çûŕṽé ŵåš ļöçķéð ŵîţĥ ţĥéḿ îñ îţ: ûñļöçķ îţ öñ Šŵééþ åñð ļöçķ îţ åĝåîñ. one two three four five six]
move-group = [{ $days }, { $strikes } one t]
move-latest = [Ļåţéšţ on]
move-new = [Å ñéŵ þîåñö one]
settings-storage = [{ $pianos } åñð { $strikes }, { $size } one two t]
settings-new-pianos-now = [{ $pitch } Ĥž, { $curve } one tw]
pianos = [{ $count ->
        [one] { $count } þîåñö
       *[other] { $count } þîåñöš
    } on]
settings-screens-own = [Ţĥé šçŕééñš ţĥîš ṽéŕšîöñ çåḿé ŵîţĥ. one two thre]
settings-screens-newer = [Ñéŵéŕ šçŕééñš, ƒŕöḿ { $day }. one two t]
news-new = [Ñéŵ o]
news-version = [Ṽéŕšîöñ { $version } one t]
news-about = [{ $n ->
        [one] { $day }, { $n } çĥåñĝé
       *[other] { $day }, { $n } çĥåñĝéš
    } on]
news-fixed = [Ƒîẋéð on]
news-faster = [Ƒåšţéŕ on]
news-taken-back = [Ţåķéñ ƀåçķ one]
app-stop = [Šţöþ o]
app-listen = [Ļîšţéñ on]
app-no-mic = [Ţĥé ḿîçŕöþĥöñé îš öƒƒ ƒöŕ ţĥîš åþþ. Ţûŕñ îţ öñ îñ ţĥé ðéṽîçé'š šéţţîñĝš. one two three four five s]
recording-sweep = [Éṽéŕý ķéý öñçé one t]
    .about = [Ţĥé ḿöšţ ûšéƒûļ þåŕţ, ƀéšţ ƀéƒöŕé å ţûñîñĝ. one two three f]
recording-room = [Ţĥé ŕööḿ one]
    .about = [Ŵĥåţ ţĥé ŕööḿ šöûñðš ļîķé ŵîţĥ ñöţĥîñĝ þļåýîñĝ. one two three fo]
recording-ends = [Ɓöţţöḿ åñð ţöþ, šöƒţ åñð ļöûð one two th]
    .about = [Ţĥé ķéýš ţĥåţ åŕé ĥåŕðéšţ ţö ĥéåŕ. one two thre]
recording-octaves = [Öçţåṽéš ţöĝéţĥéŕ one tw]
    .about = [Ţŵö ķéýš åţ öñçé, ûþ ţĥé ķéýƀöåŕð. one two thre]
recording-release = [Ĥöļð, ţĥéñ ļéţ ĝö one tw]
    .about = [Ŵĥåţ ţĥé ðåḿþéŕš ðö ţö ţĥé ŕéåðîñĝ. one two thre]
recording-noise = [Ŕööḿ šöûñðš öṽéŕ å ñöţé one two]
    .about = [Ţåļķîñĝ, çļåþþîñĝ åñð ķñöçķîñĝ ŵĥîļé å ķéý ŕîñĝš. one two three fou]
recording-checks = [Çĥéçķ îñţéŕṽåļš one t]
    .about = [Ŕéåļ ƀéåţš, ţö ţîḿé åĝåîñšţ ţĥé éẋþéçţéð öñéš. one two three fo]
recording-unisons = [Öñé šţŕîñĝ, ţĥéñ åļļ one two]
    .about = [Ñééðš å ḿûţé šţŕîþ. one two]
recording-pins = [Ţûŕñîñĝ å þîñ one t]
    .about = [Ŵĥîļé ýöû ţûñé, öñ ƒöûŕ ķéýš. one two th]
recording-part-seconds = [{ $count ->
        [one] { $count } šéçöñð. { $about }
       *[other] { $count } šéçöñðš. { $about }
    } on]
recording-part-minutes = [{ $count ->
        [one] { $count } ḿîñûţé. { $about }
       *[other] { $count } ḿîñûţéš. { $about }
    } on]
recording-part-done = [Ðöñé o]
recording-all = [{ $part }: åļļ ŕéçöŕðéð. one two]
recording-quiet = [Ǫûîéţ on]
recording-talk = [Ţåļķ o]
recording-do-quiet = [Ķééþ ţĥé ŕööḿ ǫûîéţ åñð ðöñ'ţ ţöûçĥ ţĥé þîåñö. one two three fo]
recording-do-talk = [Ţåļķ îñ å ñöŕḿåļ ṽöîçé, ŵîţĥöûţ þļåýîñĝ. one two three]
recording-do-one-string = [Ṁûţé åļļ šţŕîñĝš öƒ { $key } ƀûţ öñé, ţåþ Ŕéåðý, ţĥéñ þļåý îţ öñçé åñð ļéţ îţ ŕîñĝ. one two three four five six]
recording-do-all-strings = [Ţåķé ţĥé ḿûţé öûţ, ţåþ Ŕéåðý, ţĥéñ þļåý { $key } öñçé åñð ļéţ îţ ŕîñĝ. one two three four five]
recording-do-strike = [{ $how ->
        [softly] Þļåý îţ öñçé, šöƒţļý, åñð ļéţ îţ ŕîñĝ.
        [loudly] Þļåý îţ öñçé, ļöûðļý, åñð ļéţ îţ ŕîñĝ.
       *[medium] Þļåý îţ öñçé, åţ å ḿéðîûḿ ļéṽéļ, åñð ļéţ îţ ŕîñĝ.
    } on]
recording-do-pair = [{ $interval ->
        [octave] Þļåý ƀöţĥ ţöĝéţĥéŕ, åñ öçţåṽé, åñð ĥöļð ţĥéḿ ƒöŕ 2 šéçöñðš.
        [third] Þļåý ƀöţĥ ţöĝéţĥéŕ, å ḿåĵöŕ ţĥîŕð, åñð ĥöļð ţĥéḿ ƒöŕ 2 šéçöñðš.
        [fourth] Þļåý ƀöţĥ ţöĝéţĥéŕ, å ƒöûŕţĥ, åñð ĥöļð ţĥéḿ ƒöŕ 2 šéçöñðš.
        [fifth] Þļåý ƀöţĥ ţöĝéţĥéŕ, å ƒîƒţĥ, åñð ĥöļð ţĥéḿ ƒöŕ 2 šéçöñðš.
        [sixth] Þļåý ƀöţĥ ţöĝéţĥéŕ, å ḿåĵöŕ šîẋţĥ, åñð ĥöļð ţĥéḿ ƒöŕ 2 šéçöñðš.
        [tenth] Þļåý ƀöţĥ ţöĝéţĥéŕ, å ḿåĵöŕ ţéñţĥ, åñð ĥöļð ţĥéḿ ƒöŕ 2 šéçöñðš.
       *[seventeenth] Þļåý ƀöţĥ ţöĝéţĥéŕ, å ḿåĵöŕ šéṽéñţééñţĥ, åñð ĥöļð ţĥéḿ ƒöŕ 2 šéçöñðš.
    } on]
recording-do-release = [Þļåý îţ åñð ķééþ ţĥé ķéý ðöŵñ ûñţîļ îţ šåýš ţö ļéţ ĝö. one two three four]
recording-do-hold = [Ķééþ ĥöļðîñĝ. one t]
recording-do-let-go = [Ļéţ ĝö ñöŵ. one]
recording-do-noise = [{ $noise ->
        [talk] Þļåý îţ, åñð åš šööñ åš îţ šöûñðš, ţåļķ îñ å ñöŕḿåļ ṽöîçé.
        [clap] Þļåý îţ, åñð åš šööñ åš îţ šöûñðš, çļåþ ýöûŕ ĥåñðš ţŵîçé.
        [knock] Þļåý îţ, åñð åš šööñ åš îţ šöûñðš, ķñöçķ öñ ţĥé çåšé.
       *[rustle] Þļåý îţ, åñð åš šööñ åš îţ šöûñðš, ŕûšţļé þåþéŕ öŕ ĵîñĝļé ķéýš.
    } on]
recording-do-noise-now = [{ $noise ->
        [talk] Ñöŵ ţåļķ îñ å ñöŕḿåļ ṽöîçé ŵĥîļé îţ ŕîñĝš.
        [clap] Ñöŵ çļåþ ýöûŕ ĥåñðš ţŵîçé ŵĥîļé îţ ŕîñĝš.
        [knock] Ñöŵ ķñöçķ öñ ţĥé çåšé ŵĥîļé îţ ŕîñĝš.
       *[rustle] Ñöŵ ŕûšţļé þåþéŕ öŕ ĵîñĝļé ķéýš ŵĥîļé îţ ŕîñĝš.
    } on]
recording-do-pin-ready = [Þûţ ţĥé ļéṽéŕ öñ å þîñ öƒ { $key } åñð ţåþ Ŕéåðý. Ţĥéñ šţŕîķé åñð ţûŕñ åš ýöû ñöŕḿåļļý ţûñé. one two three four five six sev]
recording-do-pin = [Šţŕîķé åñð ţûŕñ åš ýöû ñöŕḿåļļý ðö. Ţåþ Ðöñé ŵĥéñ îţ'š îñ ţûñé. one two three four fiv]
recording-listen = [Ţåþ Ļîšţéñ ƒîŕšţ. one tw]
recording-no-dampers = [Ţĥé ðåḿþéŕš ŵéŕéñ'ţ ĥéåŕð. Ĥöļð ţĥé ķéý ûñţîļ îţ šåýš ţö ļéţ ĝö. one two three four fiv]
recording-too-loud = [Ţöö ļöûð ƒöŕ ţĥé ḿîçŕöþĥöñé. Þļåý îţ šöƒţéŕ, öŕ ḿöṽé ƒûŕţĥéŕ åŵåý. one two three four five]
recording-too-quiet = [Ţöö ǫûîéţ ţö ḿéåšûŕé. Þļåý îţ ƒîŕḿéŕ, öŕ ḿöṽé çļöšéŕ. one two three four]
recording-not-clear = [{ $keys } ðîðñ'ţ ŕéåð çļéåŕļý. Þļåý îţ åĝåîñ åñð ļéţ îţ ŕîñĝ. one two three four f]
recording-other-key = [Ţĥåţ šöûñðéð ļîķé { $heard }. Þļåý { $keys }. one two three]
recording-got = [Ĝöţ { $keys }. one]
recording-got-unsure = [Ĝöţ { $keys }, ḿåŕķéð åš ñöţ šûŕé. one two thr]
recording-no-session = [Ñö šéššîöñ ýéţ one t]
recording-session = [Šéššîöñ { $day }, { $n } öƒ { $of } þåŕţš ðöñé one two three f]
recording-start = [Šţåŕţîñĝ å þåŕţ šţåŕţš å šéššîöñ. Éåçĥ þåŕţ îš šåṽéð åš ýöû ĝö, šö ýöû çåñ šţöþ åñð çöḿé ƀåçķ. one two three four five six seven]
takes = [{ $count ->
        [one] { $count } ţåķé
       *[other] { $count } ţåķéš
    } on]
recording-left-seconds = [{ $part }, { $n } öƒ { $of }, åƀöûţ { $seconds } š ļéƒţ one two three fo]
recording-left-minutes = [{ $part }, { $n } öƒ { $of }, åƀöûţ { $minutes } ḿîñ ļéƒţ one two three fo]
recording-countdown = [{ $seconds } š one]
tab-today = [Ţöðåý on]
tab-sweep = [Šŵééþ on]
tab-tune = [Ţûñé o]
tab-check = [Çĥéçķ on]
tab-octave = [Öçţåṽé on]
tab-client = [Çļîéñţ on]
tuning-leave = [Ļéåṽé ţĥé ţûñîñĝ one tw]
today-go-on = [Ĝö öñ ţûñîñĝ one]
today-visit = [Ñöţéš, þĥöţöš åñð îñṽöîçé one two t]
today-start = [Šţåŕţ ţûñîñĝ one]
today-all-due = [Éṽéŕýöñé ŵĥö îš ðûé one two]
today-unpaid = [Ŵåîţîñĝ ƒöŕ þåýḿéñţ one two]
today-lately = [Ļåţéļý on]
today-all-activity = [Éṽéŕýţĥîñĝ ýöû ðîð one tw]
shared-test-piano = [Ţéšţ þîåñö one]
shared-settings = [Šéţţîñĝš one]
shared-tuning-plan = [Ţûñîñĝ þļåñ one]
shared-key-down = [Ķéý ðöŵñ one]
shared-key-up = [Ķéý ûþ on]
shared-ok = [ÖĶ o]
shared-check = [Çĥéçķ on]
shared-done = [Ðöñé o]
shared-usual-settings = [Ûšûåļ šéţţîñĝš one t]
shared-advanced = [Åðṽåñçéð one]
shared-grand = [Ĝŕåñð on]
shared-upright = [Ûþŕîĝĥţ on]
shared-a4 = [{ KEY("A4") } on]
shared-hertz = [Ĥž o]
sweep-methods = [Ṁéţĥöðš on]
sweep-restart = [Ŕéšţåŕţ on]
sweep-skip = [Šķîþ ķéý one]
sweep-before = [Ɓéƒöŕé ţûñîñĝ one t]
sweep-after = [Åƒţéŕ ţûñîñĝ one]
sweep-this-key = [Šţŕîķé ţĥîš ķéý one t]
sweep-tries = [Ţŕîéš on]
sweep-partials = [Þåŕţîåļš one]
sweep-stiffness-label = [Šţîƒƒñéšš one]
sweep-last-key = [Ļåšţ ķéý one]
sweep-level = [Ĥöŵ ļöûð ţĥé ḿîçŕöþĥöñé ĥéåŕš ţĥé ŕööḿ one two three]
sweep-keys = [Ķéýš o]
sweep-keys-drawing = [Ķéýš ŕéåð îñ ţĥîš þåšš. Ţåþ å ķéý ţö ĝö ţö îţ, öŕ šļîðé åļöñĝ ţö ţĥé öñé ýöû ŵåñţ one two three four five six]
sweep-time = [Ţîḿé o]
sweep-strikes-per-key = [Šţŕîķéš þéŕ ķéý one t]
sweep-redo-weak = [Ŕéðö ŵéåķ ķéýš one t]
sweep-stiffness-title = [Šţîƒƒñéšš öƒ éåçĥ šţŕîñĝ one two]
sweep-stiffness-drawing = [Ṁéåšûŕéð šţîƒƒñéšš öƒ éåçĥ šţŕîñĝ åñð ţĥé ļîñé ţĥŕöûĝĥ ţĥéḿ one two three four fi]
sweep-curve = [Ţûñîñĝ çûŕṽé one]
sweep-curve-drawing = [Ţĥé ţûñîñĝ çûŕṽé ŵöŕķéð öûţ ƒŕöḿ ţĥîš þîåñö šö ƒåŕ one two three four]
sweep-lock = [Ļöçķ çûŕṽé one]
sweep-unlock = [Ûñļöçķ on]
tune-sweep-first = [Šŵééþ ţĥé þîåñö ƒîŕšţ one two]
tune-skip-sweep = [Ţûñé ŵîţĥöûţ îţ ţĥîš ṽîšîţ one two t]
tune-previous-step = [Þŕéṽîöûš šţéþ one t]
tune-next-step = [Ñéẋţ šţéþ one]
tune-stop-following = [Šţöþ ƒöļļöŵîñĝ one t]
tune-dial = [Ĥöŵ ƒåŕ öƒƒ ţĥé ñöţé îš, ƒŕöḿ ƒļåţ öñ ţĥé ļéƒţ ţö šĥåŕþ öñ ţĥé ŕîĝĥţ one two three four five]
tune-show-trace = [Ţŕåçé on]
tune-show-beats = [Ɓéåţš on]
tune-trace-small = [Çéñţš öƒ ţĥîš ķéý öṽéŕ ţĥé ļåšţ šîẋ šéçöñðš. Ţåþ ţö éñļåŕĝé one two three four fi]
tune-beats-small = [Ţĥé šţŕîñĝš öƒ ţĥîš ķéý ƀéåţîñĝ åĝåîñšţ éåçĥ öţĥéŕ. Ţåþ ţö éñļåŕĝé one two three four five]
tune-unison = [Ûñîšöñ on]
tune-target = [Ţåŕĝéţ on]
tune-ring = [Ŕîñĝ o]
tune-visit = [Ţĥîš ṽîšîţ one]
tune-keyboard = [Ţĥé ķéýƀöåŕð, éåçĥ ķéý çöļöûŕéð ƀý ĥöŵ çļöšé îţ îš. Ţåþ å ķéý ţö þîçķ îţ, öŕ šļîðé åļöñĝ ţö ţĥé öñé ýöû ŵåñţ one two three four five six seven eigh]
tune-graph-curve = [Çûŕṽé on]
tune-graph-curve-drawing = [Éåçĥ ķéý'š ļåţéšţ ŕéåðîñĝ åĝåîñšţ ţĥîš þîåñö'š çûŕṽé one two three four]
tune-graph-key = [Ķéý o]
tune-graph-key-empty = [Ñö šţŕîķéš öƒ ţĥîš ķéý ýéţ one two t]
tune-graph-time = [Ţîḿé o]
tune-graph-time-drawing = [Ĥöŵ ļöñĝ éåçĥ ķéý ţööķ one two]
tune-graph-spectrum = [Šþéçţŕûḿ one]
tune-graph-spectrum-drawing = [Ĥöŵ ļöûð ţĥé šöûñð îš åţ éåçĥ þîţçĥ, ŵîţĥ ţĥîš ķéý'š þåŕţîåļš ḿåŕķéð one two three four five]
tune-graph-spectrogram = [Šþéçţŕöĝŕåḿ one]
tune-graph-spectrogram-detail = [Ţĥé ļåšţ šîẋ šéçöñðš one two]
tune-graph-spectrogram-drawing = [Ţĥé šöûñð öƒ ţĥé ļåšţ šéçöñðš ƀý þîţçĥ, ƀéšîðé å ķéýƀöåŕð one two three four f]
tune-graph-partials = [Þåŕţîåļš one]
tune-graph-partials-drawing = [Ţĥé ļåšţ šţŕîķé'š þåŕţîåļš: ĥöŵ ļöûð éåçĥ îš, åñð ĥöŵ ƒåŕ åƀöṽé îţš ĥåŕḿöñîç one two three four five six]
tune-graph-stiffness = [Šţîƒƒñéšš one]
tune-graph-stiffness-drawing = [Šţîƒƒñéšš öƒ éåçĥ šţŕîñĝ, åñð îñ ðåšĥéš ţĥé ţûñîñĝ çûŕṽé îţ ļéåðš ţö one two three four five]
tune-graph-sound = [Šöûñð on]
tune-graph-sound-drawing = [Ţĥé šöûñð ţĥé ḿîçŕöþĥöñé ĥéåŕš ñöŵ one two thre]
tune-graph-filtered = [Öñé þåŕţîåļ one]
tune-graph-filtered-drawing = [Ţĥé šöûñð åŕöûñð ţĥé þåŕţîåļ ƀéîñĝ ŕéåð, åļļ éļšé ļéƒţ öûţ one two three four f]
tune-graph-rises = [Šţŕîķéš on]
tune-graph-rises-drawing = [Ĥöŵ šĥåŕþļý ţĥé šöûñð ŕîšéš, åñð îñ ðåšĥéš ţĥé ƀåŕ ţĥåţ çöûñţš åš å šţŕîķé one two three four five si]
tune-graph-decisions = [Ðéçîšîöñš one]
tune-graph-decisions-empty = [Ñöţĥîñĝ ðéçîðéð ýéţ one two]
tune-graph-trace = [Ţŕåçé on]
tune-graph-trace-drawing = [Çéñţš öƒ ţĥîš ķéý öṽéŕ ţĥé ļåšţ šîẋ šéçöñðš one two three f]
tune-graph-beats = [Ɓéåţš on]
tune-graph-beats-drawing = [Ţĥé šţŕîñĝš öƒ ţĥîš ķéý ƀéåţîñĝ åĝåîñšţ éåçĥ öţĥéŕ one two three four]
check-upper = [Ûþþéŕ ķéý one]
check-upper-drawing = [Ţĥé ţŵö ķéýš öƒ ţĥîš çĥéçķ. Ţåþ å ķéý ţö ḿåķé îţ ţĥé ûþþéŕ öñé, öŕ šļîðé åļöñĝ ţö ţĥé öñé ýöû ŵåñţ one two three four five six seven]
check-interval-title = [Îñţéŕṽåļ one]
check-interval-detail = [Šţŕîķé ƀöţĥ ķéýš ţöĝéţĥéŕ one two t]
check-expected = [Éẋþéçţéð one]
check-heard = [Ĥéåŕð on]
check-sure = [Šûŕé o]
check-beating-drawing = [Ţĥé šĥåŕéð þåŕţîåļ öƒ ţĥé ţŵö ķéýš ƀéåţîñĝ one two three f]
check-gauge-drawing = [Ĥéåŕð ƀéåţš åĝåîñšţ éẋþéçţéð ƀéåţš one two thre]
check-visit = [Çĥéçķš ţĥîš ṽîšîţ one tw]
check-visit-detail = [Ĥéåŕð åĝåîñšţ éẋþéçţéð one two]
check-visit-drawing = [Éṽéŕý çĥéçķ öƒ ţĥîš ṽîšîţ one two t]
check-saved = [Šåṽéð çĥéçķš one]
check-saved-why = [Éṽéŕý çĥéçķ îš šåṽéð. Ţåþ öñé ţö ĥéåŕ îţ. one two three]
check-saved-empty = [Ñö çĥéçķš ýéţ. Šţŕîķé ţŵö ķéýš ţöĝéţĥéŕ ĥéŕé öŕ öñ Ţûñé. one two three four f]
octave-question = [Îš åñ öçţåṽé ŵîðé éñöûĝĥ? one two t]
octave-how = [Šţŕîķé ţŵö ķéýš åñ öçţåṽé åþåŕţ, ƀöţĥ åţ öñçé, åñð ļéţ ţĥéḿ ŕîñĝ. Ţĥé åþþ ĥéåŕš ŵĥîçĥ öçţåṽé îţ îš, šö ţĥéŕé îš ñöţĥîñĝ ţö þîçķ ƒîŕšţ. one two three four five six seven eight nine te]
octave-start-drawing = [Å ķéýƀöåŕð ŵîţĥ { KEY("A3") } åñð { KEY("A4") } ļîţ, åñ öçţåṽé ţö šţåŕţ ŵîţĥ one two three four fiv]
octave-start = [{ KEY("A3") } ŵîţĥ { KEY("A4") } îš å ĝööð öñé ţö šţåŕţ ŵîţĥ. one two three fo]
octave-what = [Ŵĥåţ ýöû'ļļ šéé one t]
octave-on-tune = [Öñ Ţûñé îţ ŵöŕķš ţöö: šţŕîķé åñ öçţåṽé ţĥéŕé åñð ţĥîš þåĝé öþéñš ƀý îţšéļƒ. one two three four five si]
octave-width-label = [Ŵîðţĥ on]
octave-types-drawing = [Ŵĥéŕé ţĥîš öçţåṽé šîţš ƀéţŵééñ ţĥé þûŕé öçţåṽé ţýþéš one two three four]
octave-pairs = [Ṁåţçĥîñĝ þåŕţîåļš one tw]
octave-beats = [Ɓéåţš on]
octave-beats-drawing = [Ţĥé öçţåṽé ƀéåţîñĝ one tw]
octave-session = [Öçţåṽéš ţĥîš šéššîöñ one two]
octave-session-empty = [Ñöñé ýéţ one]
client-self-check = [Šéļƒ-çĥéçķ one]
client-show = [Šĥöŵ ţĥé çļîéñţ one t]
client-empty = [Ñöţĥîñĝ ţö šĥöŵ ýéţ one two]
client-empty-why = [Šŵééþ ţĥé þîåñö ƀéƒöŕé åñð åƒţéŕ ţûñîñĝ ţö šéé ţĥé ðîƒƒéŕéñçé ĥéŕé. one two three four five]
client-before = [Ɓéƒöŕé on]
client-after = [Åƒţéŕ on]
client-both = [Ɓöţĥ o]
client-visit = [Ṽîšîţ on]
client-curve = [Éåçĥ ķéý åĝåîñšţ ţĥîš þîåñö'š öŵñ çûŕṽé one two three]
client-curve-drawing = [Ĥöŵ ƒåŕ éåçĥ ķéý ŵåš ƒŕöḿ ţĥé çûŕṽé ƀéƒöŕé åñð åƒţéŕ ţûñîñĝ one two three four fi]
client-keyboard = [Ţåþ å ķéý ţö ĥéåŕ îţ ƀéƒöŕé åñð åƒţéŕ one two three]
client-in-tune = [Îñ ţûñé on]
client-clean-unisons = [Çļéåñ ûñîšöñš one t]
self-check-stop = [Šţöþ o]
self-check-drawing = [Ŵĥéŕé ţĥé ķéý îš öñ ţĥé þîåñö one two th]
self-check-skip = [Šķîþ ţĥîš ķéý one t]
self-check-results = [Ŕéšûļţš on]
self-check-results-empty = [Ñö ŕéšûļţš one]
self-check-send = [Šéñð îţ ţö ýöûŕ ţûñéŕ one two]
self-check-send-why = [Ţĥîš ḿåķéš å ƒîļé ŵîţĥ ţĥé ŕéšûļţš åñð ţĥé šöûñð öƒ éåçĥ ķéý, ţö šéñð ƀý ḿåîļ öŕ îñ å çĥåţ. one two three four five six seve]
pianos-title = [Þîåñöš on]
pianos-new = [Ñéŵ þîåñö one]
pianos-new-visit = [Šţåŕţ å ñéŵ ṽîšîţ one tw]
pianos-new-visit-why = [Ɓéƒöŕé åñð åƒţéŕ ƀéĝîñ åĝåîñ. Ţĥé ţûñîñĝ çûŕṽé çåŕŕîéš öṽéŕ. one two three four fi]
pianos-start-visit = [Šţåŕţ ţĥé ṽîšîţ one t]
pianos-keep-visit = [Ķééþ ţĥîš ṽîšîţ one t]
pianos-go-on = [Ĝö öñ ŵîţĥ ţĥé ļåšţ ṽîšîţ îñšţéåð one two thre]
pianos-visit = [Ţĥîš ṽîšîţ one]
pianos-settings = [Þîåñö šéţţîñĝš one t]
pianos-find = [Ƒîñð o]
pianos-find-example = [Þîåñö öŕ çļîéñţ one t]
pianos-self-check = [Öþéñ å çļîéñţ'š šéļƒ-çĥéçķ one two t]
pianos-open = [Öþéñ åñöţĥéŕ þîåñö one tw]
pianos-empty = [Ñö öţĥéŕ þîåñöš ýéţ one two]
pianos-not-found = [Ñö þîåñö ƀý ţĥåţ ñåḿé one two]
new-piano-title = [Ñéŵ þîåñö one]
new-piano-plain = [Ţĥé ļöŵéšţ šţŕîñĝ öƒ ƀåŕé ŵîŕé, ĵûšţ åƀöṽé ţĥé çöþþéŕ-ŵöûñð öñéš. Îƒ ýöû åŕéñ'ţ šûŕé, ţĥé åþþ ƒîñðš îţ ŵĥéñ ýöû šŵééþ ţĥé þîåñö. one two three four five six seven eight nine]
new-piano-name = [Ñåḿé o]
new-piano-name-example = [Çļîéñţ, ŕööḿ, ḿöðéļ one two]
new-piano-client = [Çļîéñţ on]
new-piano-add = [Åðð þîåñö one]
clients-title = [Çļîéñţš on]
clients-new = [Ñéŵ çļîéñţ one]
clients-empty = [Ñö çļîéñţš ýéţ one t]
clients-empty-why = [Åðð öñé ŵîţĥ ţĥé þļûš. Ţĥéîŕ þîåñöš, ṽîšîţš åñð ñöţéš ţĥéñ šţåý ţöĝéţĥéŕ ĥéŕé. one two three four five six]
clients-find = [Ƒîñð o]
clients-find-example = [Ñåḿé, åððŕéšš öŕ þîåñö one two]
clients-not-found = [Ñöƀöðý ƀý ţĥåţ ñåḿé one two]
client-info-edit = [Éðîţ o]
client-info-no-ways = [Ñö þĥöñé ñûḿƀéŕ, éḿåîļ öŕ åððŕéšš ýéţ one two three]
client-info-pianos = [Þîåñöš on]
client-info-no-pianos = [Ñö þîåñöš ýéţ one t]
client-info-add-piano = [Åðð å þîåñö one]
client-info-visits = [Ṽîšîţš åñð ñöţéš one tw]
client-info-no-visits = [Ñö ṽîšîţš ýéţ one t]
client-edit-name = [Ñåḿé o]
client-edit-phone = [Þĥöñé on]
client-edit-email = [Éḿåîļ on]
client-edit-address = [Åððŕéšš on]
client-edit-note = [Ñöţéš on]
client-edit-note-example = [Ðööŕ çöðé, þåŕķîñĝ, þéţš one two]
client-edit-add = [Åðð çļîéñţ one]
client-edit-delete = [Ðéļéţé ţĥîš çļîéñţ one tw]
client-edit-delete-why = [Ţĥéîŕ ðéţåîļš ĝö ƒŕöḿ åļļ ýöûŕ ðéṽîçéš. Ţĥéîŕ þîåñöš šţåý, ŵîţĥ éṽéŕý ṽîšîţ åñð šţŕîķé, åñð ƀéļöñĝ ţö ñöƀöðý ţĥéñ. Ţĥéîŕ îñṽöîçéš šţåý ţöö. one two three four five six seven eight nine ten]
client-edit-delete-yes = [Ðéļéţé ţĥé çļîéñţ one tw]
client-edit-keep = [Ķééþ o]
card-look = [Öþéñ îţ ŵîţĥöûţ å ñéŵ ṽîšîţ one two t]
card-client = [Çļîéñţ on]
card-whose = [Çļîéñţ on]
card-open-client = [Öþéñ ţĥîš çļîéñţ one tw]
card-new-client = [Ñéŵ çļîéñţ one]
card-visits = [Ṽîšîţš åñð ñöţéš one tw]
card-photos = [Þĥöţöš on]
card-next = [Ñéẋţ ţûñîñĝ one]
card-next-why = [Ŵîţĥöûţ å ðåý öƒ îţš öŵñ, ţĥé ñéẋţ ţûñîñĝ îš ðûé ţĥåţ ḿåñý ḿöñţĥš åƒţéŕ ţĥé ļåšţ öñé. one two three four five six se]
card-every = [Ţûñé o]
card-tuned-before = [Ļåšţ ţûñéð ƀéƒöŕé ţĥîš åþþ one two t]
card-no-day = [Ñöţ ķñöŵñ one]
card-next-day = [Ñéẋţ ţûñîñĝ öñ one t]
card-next-by-months = [Ĝöéš ƀý ţĥé ḿöñţĥš one tw]
card-piano = [Þîåñö on]
card-maker = [Ṁåķé åñð ḿöðéļ one t]
card-maker-example = [Ýåḿåĥå Û1 one]
card-serial = [Šéŕîåļ ñûḿƀéŕ one t]
card-year = [Ýéåŕ ƀûîļţ one]
card-place = [Ŵĥéŕé îţ šţåñðš one t]
card-place-example = [Ļîṽîñĝ ŕööḿ one]
visit-note = [Šéŕṽîçé ñöţéš one t]
visit-note-example = [Ŵĥåţ ýöû ƒöûñð åñð ŵĥåţ ýöû ðîð one two thr]
visit-tuned = [Çöûñţš åš å ţûñîñĝ one tw]
visit-tuned-why = [Ðéçîðéð ƀý ĥöŵ ḿåñý ķéýš ýöû šţŕûçķ, ûñţîļ ýöû šåý šö ýöûŕšéļƒ. Ţĥé ñéẋţ ţûñîñĝ îš çöûñţéð ƒŕöḿ ĥéŕé. one two three four five six seven e]
visit-parts-label = [Ţĥé þåŕţš öƒ ţĥé þîåñö. Ţåþ öñé ţö šåý ĥöŵ ýöû ƒöûñð îţ. one two three four f]
visit-parts-why = [Ţåþ å þåŕţ ţö šåý ĥöŵ ýöû ƒöûñð îţ, öŕ ţö åðð å þĥöţö. one two three four]
visit-checklist = [Çĥéçķļîšţ one]
visit-photos = [Þĥöţöš on]
visit-photos-none = [Ñö þĥöţöš ƒŕöḿ ţĥîš ṽîšîţ ýéţ one two th]
inspection-title = [Îñšþéçţîöñ one]
inspection-measured = [Ŵĥåţ ţĥé šţŕîķéš šåý one two]
inspection-measured-none = [Þîţçĥ, ûñîšöñš åñð ţûñîñĝ þîñš åŕé çĥéçķéð ƀý ţĥéḿšéļṽéš öñçé ýöû ĥåṽé šţŕûçķ å ƒéŵ ķéýš åţ ţĥîš ṽîšîţ. one two three four five six seven ei]
inspection-parts = [Þåŕţ ƀý þåŕţ one]
part-note = [Ñöţé o]
part-note-example = [Ŵĥåţ ýöû ƒöûñð, åñð ŵĥåţ ţö ðö åƀöûţ îţ one two three]
part-photos = [Þĥöţöš on]
part-photos-none = [Ñö þĥöţöš ýéţ one t]
photo-take = [Ţåķé å þĥöţö one]
photo-choose = [Çĥööšé þĥöţöš one t]
photo-of = [Ŵĥåţ îţ šĥöŵš one t]
photo-note = [Ñöţé o]
photo-delete = [Ðéļéţé þĥöţö one]
photo-delete-why = [Îţ ĝöéš ƒŕöḿ åļļ ýöûŕ ðéṽîçéš, åñð çåñ'ţ ƀé ƀŕöûĝĥţ ƀåçķ. one two three four f]
photo-delete-yes = [Ðéļéţé þĥöţö one]
photo-keep = [Ķééþ îţ on]
due-title = [Ðûé ƒöŕ å ţûñîñĝ one tw]
due-empty = [Ñöƀöðý îš ðûé ýéţ one tw]
due-empty-why = [Çļîéñţš šĥöŵ ûþ ĥéŕé ŵĥéñ îţ îš ţîḿé ţö ţûñé ţĥéîŕ þîåñöš åĝåîñ. one two three four fiv]
due-now = [Ðûé ñöŵ on]
due-none-now = [Ñöƀöðý on]
due-soon = [Îñ ţĥé ñéẋţ ţŵö ḿöñţĥš one two]
due-none-soon = [Ñöƀöðý on]
due-remind = [Ŕéḿîñð ḿé öñ ţĥîš ðéṽîçé one two]
due-remind-why = [Åţ 9 îñ ţĥé ḿöŕñîñĝ öƒ ţĥé ðåý å çļîéñţ îš ðûé, åļšö ŵĥéñ ţĥé åþþ îš çļöšéð. one two three four five six]
due-remind-refused = [Öþéñ Þîåñö Ţûñéŕ îšñ'ţ åļļöŵéð ţö šĥöŵ ñöţîƒîçåţîöñš. Åļļöŵ ţĥéḿ îñ ýöûŕ ðéṽîçé'š šéţţîñĝš, ţĥéñ ţûŕñ ţĥîš öñ åĝåîñ. one two three four five six seven eight n]
due-usual = [Ûšûåļ ţîḿé ƀéţŵééñ ţûñîñĝš one two t]
due-usual-why = [Å þîåñö çåñ ĥåṽé åñöţĥéŕ ţîḿé, šéţ öñ îţš öŵñ þåĝé. one two three four]
reminder-letter = [Ṁéššåĝé on]
reminder-no-ways = [Ñö þĥöñé ñûḿƀéŕ öŕ éḿåîļ ƒöŕ ţĥîš çļîéñţ ýéţ one two three f]
reminder-later = [Ŕéḿîñð ḿé ļåţéŕ one t]
reminder-card = [Öþéñ ţĥîš þîåñö'š þåĝé one two]
activity-title = [Åçţîṽîţý one]
activity-empty = [Ñöţĥîñĝ ýéţ one]
piano-settings-title = [Þîåñö šéţţîñĝš one t]
piano-settings-this = [Ţĥîš þîåñö one]
piano-settings-name = [Ñåḿé o]
piano-settings-kind = [Ķîñð o]
piano-settings-lowest-plain = [Ļöŵéšţ þļåîñ šţŕîñĝ one two]
piano-settings-tuning = [Ţûñîñĝ on]
piano-settings-methods = [Ţûñîñĝ ḿéţĥöðš one t]
piano-settings-plan = [Ţûñîñĝ þļåñ one]
piano-settings-last-tuning = [Ŵĥåţ ţĥé ļåšţ ţûñéŕ ûšéð one two]
piano-settings-strikes = [Îţš šţŕîķéš one]
piano-settings-export = [Éẋþöŕţ ţĥîš þîåñö one tw]
piano-settings-move = [Ṁöṽé šţŕîķéš ţö åñöţĥéŕ þîåñö one two th]
move-strikes-title = [Ṁöṽé šţŕîķéš one]
move-strikes-empty = [Ñöţĥîñĝ ţö ḿöṽé one t]
move-strikes-stay = [Ţĥéý ƀéļöñĝ ţö ţĥîš þîåñö one two t]
move-strikes-to = [Ṁöṽé ţĥéḿ ţö one]
move-strikes-piano = [Þîåñö on]
move-strikes-move = [Ṁöṽé šţŕîķéš one]
methods-title = [Ţûñîñĝ ḿéţĥöðš one t]
methods-drawing = [Éṽéŕý ţûñîñĝ çûŕṽé ţö çĥööšé ƒŕöḿ, ţĥé çĥöšéñ öñé ĥéåṽý one two three four]
methods-curve = [Ţûñîñĝ çûŕṽé one]
methods-curve-why = [Ŵĥéŕé éṽéŕý ķéý šĥöûļð ƀé. Ţĥé ḿéţĥöðš åļļ ŕéåð ţĥé šåḿé šåṽéð šţŕîķéš, šö šŵîţçĥîñĝ çĥåñĝéš ñö ḿéåšûŕéḿéñţ åñð ñééðš ñö ñéŵ šŵééþ. one two three four five six seven eight nine t]
methods-show-sweep = [Šĥöŵ ţĥîš šŵééþ one t]
stiffness-title = [Šţŕîñĝ šţîƒƒñéšš one tw]
stiffness-keyboard = [Öṽéŕ ţĥé ķéýƀöåŕð one tw]
stiffness-string = [Öƒ öñé šţŕîñĝ one t]
stiffness-fit = [Ƒîţ o]
plan-pitch-raise = [Þîţçĥ ŕåîšé one]
plan-order = [Ţûñîñĝ öŕðéŕ one]
plan-temperament = [Ţéḿþéŕåḿéñţ one]
steps-empty = [Þîçķ å ţûñîñĝ öŕðéŕ ƒîŕšţ, îñ ţĥé ţûñîñĝ þļåñ åţ ţĥé ţöþ öƒ Ţûñé one two three four fiv]
pitch-raise-title = [Þîţçĥ ŕåîšé one]
pitch-raise-drawing = [Ŵĥéŕé éṽéŕý þîţçĥ ŕåîšé ŵöûļð åîḿ, ţĥé öñé îñ ûšé ĥéåṽý, öṽéŕ ţĥé ţåŕĝéţš one two three four five si]
pitch-raise-why = [Ŵĥý þûļļ þåšţ ţĥé ţåŕĝéţ one two]
pitch-raise-why-text = [Éåçĥ šţŕîñĝ ýöû þûļļ ûþ åððš ţéñšîöñ ţö ţĥé ŵĥöļé þîåñö, šö ţĥé šţŕîñĝš ýöû ţûñéð ƀéƒöŕé îţ šîñķ åĝåîñ. Å þîţçĥ ŕåîšé åîḿš éåçĥ šţŕîñĝ å ļîţţļé þåšţ îţš ţåŕĝéţ, šö ţĥåţ îţ šîñķš ţö ţĥé ŕîĝĥţ þļåçé. one two three four five six seven eight nine ten eleven twelve]
pitch-raise-guess = [Ĥöŵ ţö ĝûéšš ĥöŵ ƒåŕ one two]
pitch-raise-guess-why = [Šîẋ ķéýš ƀéļöŵ îš å þļåçé ţö šţåŕţ, ñöţ å þŕöṽéñ ƀéšţ: ŵé ķñöŵ öƒ ñö þûƀļîšĥéð ţéšţ ţĥåţ çöḿþåŕéš ţĥéšé. Þîçķ åñöţĥéŕ îƒ îţ ƒîţš ĥöŵ ýöû ļîķé ţö ţûñé. Îñ ţĥîš öŕðéŕ, ţĥéý çöḿé ƒŕöḿ å ÇýƀéŕŢûñéŕ þåţéñţ öƒ 1998, ţĥé ḿåñûåļš öƒ ŢûñéĻåƀ, Ṽéŕîţûñéŕ åñð Åççû-Ţûñéŕ, åñð å ḿöðéļ ƀý Ĥîñŕîçĥšéñ åñð Ŵîçķ. one two three four five six seven eight nine ten eleven twelve]
pitch-raise-limits = [Ļîḿîţš on]
pitch-raise-limits-why = [Ţĥé ļîḿîţ ĥöļðš ƒöŕ éṽéŕý šţŕîñĝ, ŵĥåţéṽéŕ ţĥé ĝûéšš šåýš. Þîçķ ţĥé ļöŵéŕ öñé ƒöŕ öļð öŕ ŕûšţý šţŕîñĝš, ŵĥîçĥ ƀŕéåķ ḿöŕé éåšîļý. one two three four five six seven eight nine]
pitch-raise-most = [Ļåŕĝéšţ þûļļ þåšţ ţĥé ţåŕĝéţ one two th]
pitch-raise-most-usual = [20 çéñţš ŵöûñð, 35 þļåîñ one two]
pitch-raise-most-careful = [10 çéñţš ŵöûñð, 20 þļåîñ one two]
pitch-raise-kind = [Ķîñð öƒ þîåñö one t]
temperament-title = [Ţéḿþéŕåḿéñţ one]
temperament-drawing = [Ţĥîš þîåñö'š ţûñîñĝ çûŕṽé îñ ţĥé ţéḿþéŕåḿéñţ îñ ûšé, öṽéŕ ţĥé šåḿé çûŕṽé îñ Éǫûåļ one two three four five six]
temperament-what = [Ŵĥåţ îţ çĥåñĝéš one t]
temperament-what-text = [Ţŵéļṽé þûŕé ƒîƒţĥš ðöñ'ţ ǫûîţé ƒîţ šéṽéñ öçţåṽéš, šö šöḿé îñţéŕṽåļš ĥåṽé ţö ĝîṽé. Éǫûåļ šþŕéåðš ţĥåţ éṽéñļý. Ţĥé öţĥéŕš ķééþ ţĥé þļåîñ ķéýš çåļḿéŕ, åñð ĝîṽé ķéýš ŵîţĥ ḿåñý šĥåŕþš öŕ ƒļåţš ḿöŕé éðĝé. one two three four five six seven eight nine ten eleven twelve]
temperament-years = [Ŕöûĝĥļý ƒŕöḿ ţĥé ḿîļðéšţ ţö ţĥé šţŕöñĝéšţ. Ţĥé ýéåŕš åŕé ţĥöšé öƒ ţĥé ḿûšîç îţ šûîţš, ñöţ ŵĥéñ îţ ŵåš ḿåðé, åñð ţĥéý åŕé å ĝûîðé: éẋþéŕţš ðîšåĝŕéé åƀöûţ ŵĥåţ ŵåš ûšéð ŵĥéñ. one two three four five six seven eight nine ten eleven twel]
last-tuning-title = [Ļåšţ ţûñîñĝ one]
last-tuning-empty = [Šŵééþ ţĥé þîåñö ƀéƒöŕé ýöû ţûñé îţ one two thre]
last-tuning-empty-why = [Ŵîţĥ 40 öŕ ḿöŕé ķéýš ŕéåð, ţĥé åþþ çåñ ţéļļ ĥöŵ ţĥé ļåšţ ţûñéŕ ḿöšţ ļîķéļý ţûñéð îţ. one two three four five six s]
last-tuning-drawing = [Ĥöŵ ƒåŕ éåçĥ ķéý ŵåš ƒŕöḿ åñ éṽéñ, šţŕéţçĥéð ţûñîñĝ one two three four]
last-tuning-likely = [Ĥöŵ ļîķéļý éåçĥ ţéḿþéŕåḿéñţ îš one two thr]
settings-pianos = [Þîåñöš on]
settings-this-piano = [Çûŕŕéñţ þîåñö one t]
settings-new-pianos = [Ñéŵ þîåñöš one]
settings-new-pianos-why = [Ŵĥåţ å þîåñö šţåŕţš ŵîţĥ ŵĥéñ ýöû åðð îţ. Ţĥé þîåñöš ýöû åļŕéåðý ĥåṽé ķééþ ţĥéîŕ öŵñ šéţţîñĝš. one two three four five six seven]
settings-curve = [Ţûñîñĝ çûŕṽé one]
settings-temperament = [Ţéḿþéŕåḿéñţ one]
settings-look = [Ðîšþļåý on]
settings-theme = [Ţĥéḿé on]
settings-theme-device = [Ƒöļļöŵ ţĥé ðéṽîçé one tw]
settings-theme-light = [Ļîĝĥţ on]
settings-theme-dark = [Ðåŕķ o]
settings-language = [Ļåñĝûåĝé one]
settings-key-names = [Ķéý ñåḿéš one]
settings-news = [Ŵĥåţ'š ñéŵ one]
account-title = [Åççöûñţ on]
account-server = [Šéŕṽéŕ åððŕéšš one t]
account-server-example = [ţûñîñĝ.éẋåḿþļé.çöḿ one tw]
account-sign-in = [Šîĝñ îñ on]
account-sync = [Šýñç ñöŵ one]
account-here = [Öñ ţĥîš ðéṽîçé one t]
account-what-goes = [Ţĥîš ðéṽîçé ķééþš ŵĥåţ ýöû ḿåķé ĥéŕé åñð ŵĥåţ ýöû öþéñ, šö åļļ öƒ îţ ŵöŕķš öƒƒļîñé. Åñ åççöûñţ ķééþš îţ öñ ýöûŕ šéŕṽéŕ ţöö, šéţţîñĝš åñð ŕéçöŕðîñĝš îñçļûðéð, ƒöŕ ýöûŕ öţĥéŕ ðéṽîçéš. one two three four five six seven eight nine ten eleven twelve]
account-files = [Šöûñðš åñð þĥöţöš one tw]
account-mobile-data = [Šéñð öṽéŕ ḿöƀîļé ðåţå one two]
account-sign-out = [Šîĝñ öûţ one]
account-sign-out-why = [Ýöûŕ þîåñöš šţåý öñ ţĥîš ðéṽîçé. one two thr]
advanced-detector = [Ñéŵ šţŕîķé ðéţéçţöŕ one two]
advanced-detector-why = [Ĥéåŕš ḿöŕé šöƒţ šţŕîķéš åñð ḿöŕé öƒ ţĥé ţöþ ķéýš ţĥåñ ţĥé öļð öñé, åñð ţåķéš ĥûḿḿîñĝ ƒöŕ å šţŕîķé ļéšš öƒţéñ. Ţûŕñ îţ öƒƒ îƒ îţ ḿîššéš ķéýš öñ ýöûŕ þîåñö. one two three four five six seven eight nine ten eleve]
advanced-test-piano-why = [Åððš å ƀûţţöñ ţĥåţ þļåýš ḿåðé-ûþ šţŕîķéš, šö ýöû çåñ ţŕý ţĥé åþþ ŵîţĥöûţ å þîåñö. one two three four five six]
advanced-record = [Ŕéçöŕð ƒöŕ ţŕåîñîñĝ one two]
advanced-record-why = [Ŕéçöŕðš ýöûŕ þîåñö ķéý ƀý ķéý, ţö ţéåçĥ ţĥé šţŕîķé ðéţéçţöŕ. Ýöû šéñð ţĥé ŕéçöŕðîñĝš ýöûŕšéļƒ. one two three four five six seven]
advanced-version = [Ṽéŕšîöñ on]
news-title = [Ŵĥåţ'š ñéŵ one]
news-empty = [Ţĥîš ṽéŕšîöñ ŵåš ñöţ ḿåðé ƀý å ŕéļéåšé, šö ñöƀöðý ŵŕöţé ðöŵñ ŵĥåţ îš ñéŵ îñ îţ. one two three four five six]
recording-title = [Ţŕåîñîñĝ ŕéçöŕðîñĝš one two]
recording-tuned = [Þîåñö ŕîĝĥţ ñöŵ one t]
recording-tuned-unknown = [Ñöţ šûŕé one]
recording-tuned-before = [Ɓéƒöŕé ţûñîñĝ one t]
recording-tuned-after = [Ĵûšţ ţûñéð one]
recording-new = [Ñéŵ šéššîöñ one]
recording-export = [Éẋþöŕţ ŕéçöŕðîñĝš one tw]
recording-parts = [Þåŕţš on]
recording-level = [Ĥöŵ ļöûð ţĥé ḿîçŕöþĥöñé ĥéåŕš ţĥé þîåñö one two three]
recording-ready = [Ŕéåðý on]
recording-skip = [Šķîþ o]
recording-pause = [Þåûšé on]
test-piano-why = [Ṁåðé-ûþ šţŕîķéš ĝö ţĥŕöûĝĥ ţĥé šåḿé þåţĥ åš ţĥé ḿîçŕöþĥöñé. one two three four fi]
test-piano-key = [Ķéý o]
test-piano-strike = [Šţŕîķé on]
test-piano-closer = [Çļöšéŕ on]
test-piano-next = [Ñéẋţ ķéý one]
test-piano-tuned = [Ĥöŵ îţ îš ţûñéð one t]
test-piano-strings = [Šţŕîñĝš on]
test-piano-one = [1 o]
test-piano-two = [2 o]
test-piano-three = [3 o]
test-piano-off = [Öƒƒ ƀý on]
test-piano-spread = [Ûñîšöñ šþŕéåð one t]
test-piano-together = [Ţŵö ķéýš ţöĝéţĥéŕ one tw]
test-piano-upper-off = [Ûþþéŕ ķéý öƒƒ ƀý one tw]
test-piano-strike-check = [Šţŕîķé ţĥé çĥéçķ one tw]
test-piano-octave-from = [Öçţåṽé ƒŕöḿ one]
test-piano-octave-width = [Öçţåṽé ŵîðţĥ one]
test-piano-strike-octave = [Šţŕîķé ţĥé öçţåṽé one tw]
test-piano-sounds = [Šöûñðš ţĥåţ åŕéñ'ţ å þîåñö one two t]
test-piano-sounds-why = [Ţĥé åþþ šĥöûļð îĝñöŕé åļļ öƒ ţĥéšé. one two thre]
test-piano-hum = [Ĥûḿ o]
test-piano-whistle = [Ŵĥîšţļé on]
test-piano-knock = [Ķñöçķ on]
test-piano-voice = [Ṽöîçé on]
test-piano-quiet = [Šţöþ åļļ šöûñð one t]
client-info-invoices = [Îñṽöîçéš one]
client-info-no-invoices = [Ñö îñṽöîçéš ýéţ one t]
client-info-new-invoice = [Ñéŵ îñṽöîçé one]
visit-invoice = [Îñṽöîçé on]
visit-make-invoice = [Ṁåķé åñ îñṽöîçé one t]
earnings-title = [Éåŕñîñĝš one]
earnings-empty = [Ñö îñṽöîçéš ýéţ one t]
earnings-empty-why = [Ṁåķé öñé ƒŕöḿ å ṽîšîţ, öŕ ĥéŕé. Ŵĥåţ ŵåš þåîð šĥöŵš ûþ ḿöñţĥ ƀý ḿöñţĥ. one two three four five s]
earnings-month = [Ţĥîš ḿöñţĥ one]
earnings-owed-now = [Ûñþåîð on]
earnings-chart = [Ŵĥåţ çåḿé îñ éåçĥ ḿöñţĥ one two]
earnings-chart-why = [Ţåþ å ḿöñţĥ ƒöŕ îţš ŕéþöŕţ. one two t]
earnings-invoices = [Îñṽöîçéš one]
earnings-open = [Ûñþåîð on]
earnings-drafts = [Ñöţ šéñţ one]
earnings-paid = [Þåîð o]
earnings-all = [Åļļ o]
earnings-search = [Çļîéñţ öŕ ñûḿƀéŕ one tw]
earnings-export = [Éẋþöŕţ þåýḿéñţš one t]
earnings-export-why = [Å ţåƀļé öƒ éṽéŕý þåýḿéñţ îñ ţĥîš ţîḿé, ƒöŕ å šþŕéåðšĥééţ öŕ ŵĥöéṽéŕ ðöéš ýöûŕ ţåẋéš. one two three four five six s]
earnings-remind = [Ŕéḿîñð ḿé öƒ îñṽöîçéš one two]
earnings-remind-why = [Öñ ţĥîš ðéṽîçé, öñ ţĥé ḿöŕñîñĝ åƒţéŕ ţĥé ļåšţ ðåý ţö þåý, åñð ŵĥéñ å ŕéþéåţîñĝ öñé îš ŕéåðý. one two three four five six seve]
earnings-remind-refused = [Ţĥîš åþþ îšñ'ţ åļļöŵéð ţö ŕéḿîñð ýöû. Ţûŕñ öñ ñöţîƒîçåţîöñš ƒöŕ îţ îñ ţĥé ðéṽîçé'š šéţţîñĝš. one two three four five six seve]
estimates-title = [Éšţîḿåţéš one]
estimate-new = [Ñéŵ éšţîḿåţé one]
estimates-empty = [Ñö éšţîḿåţéš ýéţ one tw]
estimates-empty-why = [Šåý ŵĥåţ šöḿé ŵöŕķ ŵöûļð çöšţ ƀéƒöŕé ýöû ðö îţ. Ŵĥéñ ýöûŕ çļîéñţ šåýš ýéš, öñé ţåþ ḿåķéš ţĥé îñṽöîçé. one two three four five six seven e]
estimates-none-open = [Ñö öþéñ éšţîḿåţéš one tw]
estimates-over = [Ðöñé ŵîţĥ one]
estimate-send = [Šéñð o]
estimate-send-again = [Šéñð åĝåîñ one]
estimate-total = [Ţöţåļ on]
estimate-until-title = [Ĝööð ûñţîļ one]
estimate-yes = [Çļîéñţ šåîð ýéš one t]
estimate-no = [Çļîéñţ šåîð ñö one t]
estimate-reopen = [Ţåķé ţĥé åñšŵéŕ ƀåçķ one two]
estimate-make-invoice = [Ṁåķé ţĥé îñṽöîçé one tw]
estimate-note = [Ñöţé öñ ţĥé éšţîḿåţé one two]
estimate-note-example = [Ŵĥåţ îš þåŕţ öƒ îţ, åñð ŵĥåţ çöûļð çöḿé öñ ţöþ one two three fo]
estimate-copy = [Ñéŵ éšţîḿåţé ļîķé ţĥîš öñé one two t]
estimate-delete = [Ðéļéţé éšţîḿåţé one t]
estimate-delete-yes = [Ðéļéţé éšţîḿåţé one t]
visit-make-estimate = [Ṁåķé åñ éšţîḿåţé one tw]
repeats-title = [Ŕéþéåţîñĝ îñṽöîçéš one tw]
repeat-new = [Ñéŵ ŕéþéåţîñĝ îñṽöîçé one two]
repeats-empty = [Ñö ŕéþéåţîñĝ îñṽöîçéš ýéţ one two t]
repeats-empty-why = [Ƒöŕ ŵöŕķ ţĥåţ çöḿéš åĝåîñ åñð åĝåîñ, ļîķé å šçĥööļ'š þîåñöš éṽéŕý ḿöñţĥ. Éåçĥ îñṽöîçé ŵåîţš ƒöŕ ýöû ĥéŕé öñ îţš ðåý. one two three four five six seven eight n]
repeats-ready = [Ŕéåðý ţö šéñð one t]
repeats-ready-why = [Ţåþ öñé ţö ḿåķé îţš îñṽöîçé, ţĥéñ šéñð îţ. one two three f]
repeats-all = [Åļļ öƒ ţĥéḿ one]
repeat-title = [Ŕéþéåţîñĝ îñṽöîçé one tw]
repeat-total = [Éåçĥ ţîḿé one]
repeat-why = [Ñöţĥîñĝ ĝöéš öûţ ƀý îţšéļƒ. Öñ îţš ðåý ţĥé îñṽöîçé ŵåîţš ƒöŕ ýöû ûñðéŕ Éåŕñîñĝš. one two three four five six]
repeat-make = [Ṁåķé ţĥé îñṽöîçé one tw]
repeat-make-early = [Ṁåķé ţĥé ñéẋţ öñé ñöŵ one two]
repeat-skip = [Šķîþ ţĥîš öñé one t]
repeat-go-on = [Šţåŕţ îţ åĝåîñ one t]
repeat-stop = [Šţöþ îţ on]
repeat-when = [Ŵĥéñ o]
repeat-how-often = [Ĥöŵ öƒţéñ one]
repeat-next-title = [Ñéẋţ öñé one]
repeat-until = [Ļåšţ ðåý one]
repeat-no-end = [Ñö éñð on]
repeat-made = [Ṁåðé šö ƒåŕ one]
repeat-delete = [Ðéļéţé ŕéþéåţîñĝ îñṽöîçé one two]
repeat-delete-why = [Ţĥé îñṽöîçéš ḿåðé ƒŕöḿ îţ šţåý. one two thr]
repeat-delete-yes = [Ðéļéţé ŕéþéåţîñĝ îñṽöîçé one two]
payplan-heading = [Þåýḿéñţ þļåñ one]
payplan-at-once = [Åţ öñçé on]
payplan-why = [Éåçĥ þåŕţ ĥåš å ðåý öƒ îţš öŵñ, åñð ýöû åŕé ţöļð ŵĥéñ öñé îš ļåţé. one two three four five]
payplan-parts = [Þåŕţš on]
payplan-parts-why = [Ţåþ öñé ţö çĥåñĝé îţ. Ţĥé ļåšţ öñé îš åļŵåýš ŵĥåţ îš ļéƒţ. one two three four f]
payplan-estimate-why = [Öñ åñ éšţîḿåţé ţĥé ðåýš åŕé çöûñţéð ƒŕöḿ ýöûŕ çļîéñţ'š ýéš. Ţĥéý ḿöṽé ţö ţĥé ðåý ýöû ḿåķé ţĥé îñṽöîçé. one two three four five six seven ei]
payplan-over = [Ţĥé þåŕţš çöḿé ţö ḿöŕé ţĥåñ ţĥé ţöţåļ. one two three]
payplan-add = [Åðð å þåŕţ one]
payplan-how-much = [Ĥöŵ ḿûçĥ one]
payplan-share = [Šĥåŕé öƒ ţĥé ţöţåļ one tw]
payplan-rest-why = [Ţĥé ļåšţ þåŕţ îš ŵĥåţéṽéŕ ţĥé öţĥéŕš ļéåṽé. one two three f]
payplan-remove = [Ŕéḿöṽé ţĥîš þåŕţ one tw]
report-title = [Ŕéþöŕţ on]
report-period-title = [Ţîḿé o]
report-taken = [Çåḿé îñ on]
report-ways = [Ĥöŵ çļîéñţš þåîð one tw]
report-items = [Ŵĥåţ ýöû îñṽöîçéð one tw]
report-nothing = [Ñöţĥîñĝ çåḿé îñ one t]
invoice-nameless = [Ýöûŕ öŵñ ñåḿé åñð åððŕéšš åŕéñ'ţ öñ îţ ýéţ. one two three f]
invoice-nameless-button = [Åðð ţĥéḿ one]
invoice-changed = [Îţ ĥåš çĥåñĝéð šîñçé ýöû šéñţ îţ. Šéñð îţ åĝåîñ. one two three fou]
invoice-work = [Ŵöŕķ o]
invoice-no-lines = [Ñöţĥîñĝ öñ îţ ýéţ one tw]
invoice-payments = [Þåýḿéñţš one]
invoice-paid-why = [Ţåþ å þåýḿéñţ ţö çöŕŕéçţ îţ öŕ ţö ĝîṽé ḿöñéý ƀåçķ. one two three four]
invoice-details = [Ðéţåîļš on]
invoice-page-title = [Åš ýöûŕ çļîéñţ ĝéţš îţ one two]
invoice-client = [Çļîéñţ on]
invoice-number-title = [Ñûḿƀéŕ on]
invoice-on = [Ðåţé o]
invoice-due-title = [Þåý ƀý on]
invoice-no-day = [Ñö ðåý on]
invoice-note-title = [Ñöţé öñ ţĥé îñṽöîçé one two]
invoice-note-example = [Ţĥåñķ ýöû. Šéé ýöû ñéẋţ ýéåŕ. one two th]
invoice-copy = [Ñéŵ îñṽöîçé ļîķé ţĥîš öñé one two t]
invoice-cancel = [Çåñçéļ îñṽöîçé one t]
invoice-cancel-why = [Ñöƀöðý öŵéš åñýţĥîñĝ ƒöŕ îţ åñý ḿöŕé. Îţ šţåýš îñ ýöûŕ ļîšţ ŵîţĥ îţš ñûḿƀéŕ åñð îţš þåýḿéñţš. one two three four five six seven]
invoice-cancel-yes = [Çåñçéļ îñṽöîçé one t]
invoice-restore = [Îţ çöûñţš åƒţéŕ åļļ one two]
invoice-delete = [Ðéļéţé îñṽöîçé one t]
invoice-delete-why = [Îţ ĝöéš ƒŕöḿ åļļ ýöûŕ ðéṽîçéš, åñð çåñ'ţ ƀé ƀŕöûĝĥţ ƀåçķ. one two three four f]
invoice-delete-yes = [Ðéļéţé îñṽöîçé one t]
invoice-keep = [Ķééþ îţ on]
items-search = [Ƒîñð o]
items-own = [Šöḿéţĥîñĝ éļšé one t]
items-off = [Ðîšçöûñţ one]
line-comes-to = [Çöḿéš ţö one]
line-text = [Ŵĥåţ îţ îš ƒöŕ one t]
line-text-example = [Þîåñö ţûñîñĝ one]
line-each = [Þŕîçé on]
line-count = [Ĥöŵ ḿåñý one]
line-amount = [Åḿöûñţ on]
line-off-kind = [Ţåķé öƒƒ one]
line-off = [Ðîšçöûñţ one]
line-taxed = [Ţåẋéð on]
line-keep = [Åðð ţö ýöûŕ þŕîçéš one tw]
line-remove = [Ţåķé îţ öƒƒ one]
nudge-title = [Åšķ ƒöŕ ţĥé þåýḿéñţ one two]
nudge-share = [Šéñð îţ ŵîţĥ ţĥé îñṽöîçé one two]
pay-title = [Ţåķé þåýḿéñţ one]
pay-what = [Ŵĥåţ ƒöŕ one]
pay-open-invoices = [Öŕ ƒöŕ öñé öƒ ţĥéšé one two]
pay-total = [Ţö þåý on]
pay-now = [Þåýîñĝ ñöŵ one]
pay-tip = [Ţîþ o]
pay-way = [Þåîð ƀý on]
pay-note = [Ñöţé, ļîķé ţĥé çĥéçķ'š ñûḿƀéŕ one two th]
pay-given = [Çåšĥ ýöû ŵéŕé ĝîṽéñ one two]
pay-code = [Çöðé ţĥåţ öþéñš Ṽéñḿö ŵîţĥ ţĥé åḿöûñţ ƒîļļéð îñ one two three fo]
pay-code-how = [Ýöûŕ çļîéñţ þöîñţš ţĥéîŕ þĥöñé'š çåḿéŕå åţ ţĥîš. Ṽéñḿö öþéñš ŵîţĥ ţĥé åḿöûñţ ƒîļļéð îñ. one two three four five six se]
pay-venmo-why = [Ţĥîš åþþ çåñ'ţ šéé ýöûŕ Ṽéñḿö åççöûñţ. Ļööķ ţĥéŕé ţĥåţ ţĥé ḿöñéý ĥåš çöḿé ƀéƒöŕé ýöû ḿåŕķ îţ åš þåîð. one two three four five six seven e]
pay-send-link = [Šéñð å ļîñķ îñšţéåð one two]
pay-undo = [Ûñðö o]
pay-receipt = [Šéñð ŕéçéîþţ one]
pay-close = [Ðöñé o]
payment-fee = [Ƒéé o]
payment-fee-why = [Ŵĥåţ Ṽéñḿö öŕ ýöûŕ çåŕð ŕéåðéŕ ķéþţ öƒ îţ, ƒöŕ ýöûŕ ŕéþöŕţš. one two three four fi]
payment-remove = [Ŕéḿöṽé ţĥîš þåýḿéñţ one two]
payment-remove-why = [Ŕéḿöṽé öñé ţĥåţ ñéṽéŕ çåḿé, ļîķé å çĥéçķ ţĥåţ ŵåšñ'ţ ĝööð. Ţĥé îñṽöîçé îš ûñþåîð åĝåîñ. one two three four five six se]
refund-title = [Ĝîṽé ḿöñéý ƀåçķ one t]
refund-way = [Ĝîṽéñ ƀåçķ ƀý one t]
refund-why = [Ţĥîš öñļý ñöţéš îţ. Ĥåñð ţĥé ḿöñéý ƀåçķ ýöûŕšéļƒ, öŕ šéñð îţ îñ ţĥé åþþ îţ çåḿé ţĥŕöûĝĥ. one two three four five six sev]
refund-note = [Ŵĥý o]
refund-note-example = [Ţĥé šţŕîñĝ ƀŕöķé åĝåîñ one two]
prices-title = [Ýöûŕ þŕîçéš one]
prices-why = [Öñé ţåþ þûţš ţĥéḿ öñ åñ îñṽöîçé. one two thr]
paying-title = [Ĝéţţîñĝ þåîð one]
shop-title = [Ýöûŕ ƀûšîñéšš one t]
shop-no-prices = [Ñö þŕîçéš ýéţ one t]
shop-add-price = [Åðð å þŕîçé one]
shop-currency = [Çûŕŕéñçý one]
shop-you = [Öñ ýöûŕ îñṽöîçéš one tw]
shop-you-why = [Ţĥîš šţåñðš åţ ţĥé ţöþ öƒ éåçĥ îñṽöîçé. one two three]
shop-name = [Ñåḿé o]
shop-address = [Åððŕéšš on]
shop-phone = [Þĥöñé on]
shop-email = [Éḿåîļ on]
shop-venmo-title = [Ṽéñḿö on]
shop-venmo = [Ýöûŕ ñåḿé öñ Ṽéñḿö one tw]
shop-venmo-example = [@ýöûŕ-þîåñö-šéŕṽîçé one two]
shop-venmo-why = [Ýöûŕ îñṽöîçéš ĝéţ å çöðé åñð å ļîñķ ţĥåţ öþéñ Ṽéñḿö ŵîţĥ ţĥé åḿöûñţ ƒîļļéð îñ. Ṽéñḿö ķééþš å ƒéé ƒŕöḿ þåýḿéñţš ƒöŕ ŵöŕķ. one two three four five six seven eight ni]
shop-venmo-wrong = [Ñåḿéš öñ Ṽéñḿö ĥåṽé öñļý ļéţţéŕš, ðîĝîţš, ĥýþĥéñš åñð ûñðéŕšçöŕéš. one two three four five]
shop-venmo-business = [Ţĥîš îš å ƀûšîñéšš þŕöƒîļé one two t]
shop-venmo-business-why = [Ṽéñḿö ţåķéš þåýḿéñţš ƒöŕ ŵöŕķ öñ å ƀûšîñéšš þŕöƒîļé. Öñ å þéŕšöñåļ öñé ýöûŕ çļîéñţ ĥåš ţö ḿåŕķ îţ åš å þûŕçĥåšé, šö ýöûŕ îñṽöîçéš åšķ ţĥéḿ ţö. one two three four five six seven eight nine ten e]
shop-venmo-try = [Šéé ţĥåţ îţ öþéñš ýöûŕ þŕöƒîļé one two thr]
shop-tips-title = [Ţîþš o]
shop-tips = [Öƒƒéŕ on]
shop-tips-why = [Šĥöŵñ ŵĥéñ ýöû ţåķé å þåýḿéñţ. Ţĥéý åŕé ŵöŕķéð öûţ ƀéƒöŕé ţåẋ, åñð åŕéñ'ţ þåŕţ öƒ ţĥé îñṽöîçé. one two three four five six seven]
shop-paying = [Öñ ýöûŕ îñṽöîçéš one tw]
shop-terms = [Ţîḿé ţö þåý one]
shop-how-to-pay = [Öţĥéŕ ŵåýš ţö þåý one tw]
shop-how-to-pay-example = [Ɓý çĥéçķ ţö ḿý ñåḿé, öŕ çåšĥ åţ ţĥé ṽîšîţ one two three]
shop-how-to-pay-why = [Šţåñðš öñ éåçĥ îñṽöîçé îñ ýöûŕ öŵñ ŵöŕðš. one two three]
shop-tax = [Ţåẋ o]
shop-tax-why = [Ļéåṽé îţ åţ 0 îƒ ýöû ðöñ'ţ çĥåŕĝé ţåẋ. Îţ îš åððéð ţö ýöûŕ þŕîçéš, åñð å çĥåñĝé çöûñţš ƒöŕ ñéŵ îñṽöîçéš. one two three four five six seven ei]
shop-tax-rate = [Ŕåţé o]
shop-percent = [% o]
shop-tax-name = [Ŵĥåţ îţ îš çåļļéð one tw]
shop-tax-name-example = [Šåļéš ţåẋ one]
shop-tax-number = [Ýöûŕ ţåẋ ñûḿƀéŕ one t]
price-title = [Þŕîçé on]
price-usual = [Ţĥîš îš ŵĥåţ å ţûñîñĝ çöšţš one two t]
price-usual-why = [Ţĥé îñṽöîçé öƒ å ţûñîñĝ šţåŕţš ŵîţĥ îţ. one two three]
price-remove = [Ŕéḿöṽé ţĥîš þŕîçé one tw]
address-lists-title = [Åððŕéšš šûĝĝéšţîöñš one two]
address-lists-why = [Þîçķ ţĥé šţåţéš ýöû ŵöŕķ îñ. Ţĥéîŕ åððŕéššéš åŕé ķéþţ öñ ţĥîš ðéṽîçé, šö šûĝĝéšţîöñš ŵöŕķ ŵîţĥöûţ å çöññéçţîöñ åñð ñöƀöðý šééš ŵĥåţ ýöû ţýþé. Ţåþ å šţåţé åĝåîñ ţö ţåķé îţ öƒƒ. one two three four five six seven eight nine ten eleven twelv]
address-lists-sources = [Þûƀļîç åððŕéšš ðåţå ƒŕöḿ Öṽéŕţûŕé Ṁåþš, ţĥé Ñåţîöñåļ Åððŕéšš Ðåţåƀåšé åñð ÖþéñÅððŕéššéš. Ñéŵ ĥöûšéš çåñ ƀé ḿîššîñĝ. one two three four five six seven eight]
past-title = [Åðð þåšţ ṽîšîţš one t]
past-why = [Ðö ýöû ĥåṽé å ļîšţ öƒ éåŕļîéŕ ŵöŕķ, îñ å šþŕéåðšĥééţ öŕ ýöûŕ ñöţéš? Çöþý îţ ŵîţĥ îţš ĥéåðîñĝš åñð þåšţé îţ ĥéŕé. Ýöû šéé ŵĥåţ îţ ƀéçöḿéš ƀéƒöŕé åñýţĥîñĝ îš åððéð. one two three four five six seven eight nine ten eleven t]
past-text = [Ýöûŕ ļîšţ one]
past-text-example = [Ðåţé, Çļîéñţ, Çĥåŕĝé, Ñöţéš one two t]
past-file = [Öþéñ å ÇŠṼ ƒîļé one t]
past-found = [Ŵĥåţ ŵîļļ ƀé åððéð one tw]
past-found-why = [Éåçĥ çĥåŕĝé çöûñţš åš þåîð öñ îţš ðåý, ŵîţĥ åñ îñṽöîçé ţĥåţ ñöƀöðý îš šéñţ. Å çļîéñţ ŵîţĥöûţ å þîåñö ĝéţš öñé, šö ţĥåţ ţĥé ṽîšîţ ĥåš å þļåçé. one two three four five six seven eight nine ten]
past-change = [Çĥåñĝé ţĥé ļîšţ one t]
past-trouble = [Çåñ'ţ ƀé åððéð one t]
past-before = [Åððéð ƒŕöḿ å ļîšţ one tw]
past-before-why = [Ţåþ öñé ţö ţåķé îţ öûţ åĝåîñ. one two th]
past-undo = [Ţåķé îţ öûţ one]
past-keep = [Ķééþ îţ on]
sweep-first = [Šţŕîķé éåçĥ ķéý öñçé ƒŕöḿ { KEY("A0") } ûþ, ƒîŕḿļý, åñð ļéţ îţ ŕîñĝ åƀöûţ 2 šéçöñðš. one two three four five six]
sweep-first-after = [Šţŕîķé éåçĥ ķéý öñçé ḿöŕé ƒŕöḿ { KEY("A0") } ûþ, ñöŵ ţĥåţ îţ îš ţûñéð. one two three four fiv]
sweep-go-on = [Ĝö öñ ŵîţĥ { $key }. one tw]
sweep-pass-done = [Ţĥîš þåšš îš ðöñé. one tw]
sweep-strike = [Šţŕîķé { $key }. one t]
sweep-skipped = [{ $key } šķîþþéð. one t]
sweep-redo = [Ŵéåķ åñð šķîþþéð ķéýš öñçé ḿöŕé, ƒŕöḿ { $key }. one two three fo]
sweep-next = [{ $said } Ñéẋţ { $key }. one two]
sweep-done = [Ðöñé îñ { $time }: { $keys }. Ļöçķ ţĥé çûŕṽé, ţĥéñ ţûñé. one two three four]
sweep-done-after = [Ðöñé îñ { $time }: { $keys }. Ţĥé Çļîéñţ šçŕééñ šĥöŵš ŵĥåţ çĥåñĝéð. one two three four fi]
sweep-count-good = [{ $count } ĝööð one]
sweep-count-weak = [{ $count } ŵéåķ one]
sweep-count-pitch-only = [{ $count } þîţçĥ öñļý one tw]
sweep-count-skipped = [{ $count } šķîþþéð one t]
sweep-no-strike = [Ñö çļéåŕ šţŕîķé ţĥéŕé. Šţŕîķé { $key }. one two three]
sweep-waiting-for = [ŵåîţîñĝ ƒöŕ { $key } one tw]
sweep-other-key = [Ţĥåţ šöûñðéð ļîķé { $heard }, ñöţ { $wanted }. Šţŕîķé { $wanted }, öŕ ţåþ { $heard } öñ ţĥé ķéýƀöåŕð ţö ĝö ţĥéŕé. one two three four five six seven]
sweep-not-clear = [Ţĥåţ ŵåšñ'ţ çļéåŕ. Šţŕîķé { $key } åĝåîñ. one two three]
sweep-not = [Ñöţ { $key } one]
sweep-heard = [ĥéåŕð { $key }, šûŕé { $sure } one two t]
sweep-weak = [{ $key } îš šţîļļ ļööšé åƒţéŕ { $count } šţŕîķéš, šö îţ îš ḿåŕķéð ŵéåķ. one two three four five]
sweep-pitch-only = [{ $key } ŕéåð, ƀûţ îţ ĥåš ţöö ƒéŵ þåŕţîåļš ţö ḿéåšûŕé îţš šţîƒƒñéšš. one two three four five]
sweep-read = [{ $key } ŕéåð. one]
sweep-again-partials = [Šţŕîķé { $key } åĝåîñ: ţöö ƒéŵ þåŕţîåļš çåḿé ţĥŕöûĝĥ. one two three four]
sweep-again-loose = [Šţŕîķé { $key } åĝåîñ: îţš šţŕîķéš ðöñ'ţ åĝŕéé ŵéļļ éñöûĝĥ ýéţ. one two three four fi]
sweep-locked = [Çûŕṽé ļöçķéð öñ { $keys }. Ţåŕĝéţš öñ Ţûñé çöḿé ƒŕöḿ îţ ñöŵ. one two three four f]
sweep-unlocked = [Çûŕṽé ûñļöçķéð. Ţåŕĝéţš ƒöļļöŵ ţĥé šţŕîķéš šö ƒåŕ. one two three four]
sweep-state-ring = [Ļéţ îţ ŕîñĝ one]
sweep-state-again = [Öñçé ḿöŕé one]
sweep-state-all = [Åļļ ŕéåð one]
sweep-state-listen = [Ţåþ Ļîšţéñ, ţĥéñ šţŕîķé îţ one two t]
sweep-state-waiting = [Ŵåîţîñĝ ƒöŕ å šţŕîķé one two]
sweep-stiffness = [{ $cents } ± { $give } çéñţš one two]
sweep-fit = [{ $quality ->
        [good] { $key }, ĝööð
        [weak] { $key }, ŵéåķ
        [pitch-only] { $key }, þîţçĥ öñļý
       *[again] { $key }, åĝåîñ
    } on]
sweep-measured-none = [Ñöţĥîñĝ ḿéåšûŕéð ýéţ one two]
sweep-measured = [{ $strings } ḿéåšûŕéð one t]
sweep-curve-locked = [Ļöçķéð { $date } one t]
sweep-curve-settled = [Šéţţļéð on]
sweep-curve-settling-by = [Šéţţļîñĝ, ļåšţ çĥåñĝé { $cents } çéñţš one two thre]
sweep-curve-settling = [Šéţţļîñĝ one]
sweep-curve-typical = [Å ţýþîçåļ þîåñö ûñţîļ ķéýš åŕé ŕéåð one two thre]
sweep-lock-state = [Ļöçķéð öñ { $keys } one tw]
sweep-lock-state-none = [Ñöţ ļöçķéð one]
tune-sweep-why = [Ñö ţŵö þîåñöš ĥåṽé ţĥé šåḿé šţŕîñĝš. Ţĥé åþþ ḿéåšûŕéš ýöûŕš ƒîŕšţ åñð ŵöŕķš öûţ ƒŕöḿ ţĥéḿ ŵĥéŕé éåçĥ ķéý ƀéļöñĝš. Ţĥåţ ţåķéš åƀöûţ ƒöûŕ ḿîñûţéš. one two three four five six seven eight nine ten e]
tune-sweep-why-some = [{ $keys } ḿéåšûŕéð šö ƒåŕ. Ĝö öñ ûñţîļ ţĥé çûŕṽé ĥåš šéţţļéð, ţĥéñ ļöçķ îţ, åñð ţĥé ţåŕĝéţš ĥéŕé çöḿé ƒŕöḿ îţ. one two three four five six seven eig]
tune-sweep-start = [Šţåŕţ ţĥé šŵééþ one t]
tune-sweep-go-on = [Ĝö öñ ŵîţĥ ţĥé šŵééþ one two]
tune-ready = [Ŕéåðý on]
tune-ready-why = [ţåþ Ļîšţéñ ţö šţåŕţ one two]
tune-ready-why-test = [ţåþ Ļîšţéñ, öŕ ţŕý ţĥé ţéšţ þîåñö one two thre]
tune-listening = [Ļîšţéñîñĝ one]
tune-listening-why = [šţŕîķé å ķéý åñð ļéţ îţ ŕîñĝ one two th]
tune-listening-for = [Ļîšţéñîñĝ ƒöŕ { $key } one two]
tune-listening-for-why = [éṽéŕý šţŕîķé îš ŕéåð åš ţĥîš ķéý one two thr]
tune-measuring = [Ṁéåšûŕîñĝ one]
tune-measuring-ring = [ļéţ îţ ŕîñĝ one]
tune-measuring-rest = [ļîšţéñîñĝ ţö ţĥé ŕéšţ öƒ ţĥé ŕîñĝ one two thre]
tune-measuring-unsure = [çöûļð ƀé { $key }, ŵåîţîñĝ ƒöŕ ţĥé ŵĥöļé ŕîñĝ one two three f]
tune-again = [Šţŕîķé åĝåîñ one]
tune-ignored = [Îĝñöŕéð on]
tune-settled = [Šéţţļéð on]
tune-settled-first = [ƒîŕšţ ļööķ, šûŕé { $sure }, { $give } one two thr]
tune-settled-first-only = [ƒîŕšţ ļööķ, šûŕé { $sure } one two]
tune-settled-full = [ƒûļļ ŕîñĝ { $ring }, šûŕé { $sure }, { $give } one two three]
tune-settled-full-only = [ƒûļļ ŕîñĝ { $ring }, šûŕé { $sure } one two th]
tune-strings-apart = [Šţŕîñĝš åþåŕţ one t]
tune-strings-apart-why = [ƀý { $cents } çéñţš, ţûñé ţĥé ûñîšöñ ƒîŕšţ one two three]
tune-following = [Ƒöļļöŵîñĝ { $key } one tw]
tune-following-live = [ţĥé ñûḿƀéŕ ḿöṽéš ŵîţĥ ţĥé þîñ one two th]
tune-following-wait = [šţŕîķé îţ, öŕ ţûŕñ ţĥé þîñ ŵĥîļé îţ ŕîñĝš one two three]
tune-following-strike = [ļåšţ šţŕîķé { $cents } { $give }, ŕéåð îñ { $seconds } š one two three f]
slow-times = [{ $key } ţööķ { $times }× åš ļöñĝ åš ḿöšţ ļåšţ ţîḿé one two three fo]
slow-goes = [{ $times ->
        [one] ŵéñţ ƀåçķ ţö { $key } öñçé ļåšţ ţîḿé
       *[other] ŵéñţ ƀåçķ ţö { $key } { $times } ţîḿéš ļåšţ ţîḿé
    } on]
slow-left = [{ $key } ŵåš ļéƒţ { $off } ļåšţ ţîḿé one two thr]
tune-check-with = [Çĥéçķ ŵîţĥ { $key } one tw]
tune-checking = [Çĥéçķîñĝ one]
tune-checking-why = [{ $lower } ŵîţĥ { $upper }, ļéţ ţĥéḿ ŕîñĝ one two thre]
tune-checked = [{ $verdict ->
        [right] Ŕîĝĥţ ŵîţĥ { $key }
        [fast] Ƒåšţ ŵîţĥ { $key }
        [slow] Šļöŵ ŵîţĥ { $key }
        [none] Ñö ƀéåţ ŵîţĥ { $key }
       *[short] Ţöö šĥöŕţ
    } on]
tune-checked-why = [{ interval-inside } ƀéåţš { $heard }, { $expected } éẋþéçţéð one two three]
tune-checked-slow = [ţĥé { interval-inside } ĥåŕðļý ƀéåţš, åñð ĥåŕðļý åñý ƀéåţ ŵåš éẋþéçţéð one two three four f]
tune-checked-again = [šţŕîķé ƀöţĥ åĝåîñ, éǫûåļļý ļöûð, åñð ļéţ ţĥéḿ ŕîñĝ one two three four]
tune-probably = [Þŕöƀåƀļý { $key }, { $sure }% šûŕé. Šţŕîķé îţ åĝåîñ. one two three fo]
tune-pitch-moved = [Ţĥé þîţçĥ ḿöṽéð { $cents } çéñţš šîñçé ţĥé ļåšţ šţŕîķé. Šţŕîķé { $key } åĝåîñ. one two three four five s]
refused-no-partials = [îţ ðöéšñ'ţ šöûñð ļîķé å šţŕîñĝ one two thr]
refused-started-later = [ţĥé ñöţé ƀéĝåñ åƒţéŕ ţĥîš šöûñð one two thr]
refused-ringing = [ţĥé ñöţé ŵåš åļŕéåðý ŕîñĝîñĝ one two th]
refused-no-attack = [îţ ƀéĝåñ ţöö šöƒţļý ƒöŕ å šţŕîķé one two thr]
refused-few-partials = [ţöö ļîţţļé öƒ å þîåñö îñ îţ one two t]
refused-too-short = [îţ ŵåš çûţ šĥöŕţ one tw]
refused-dies-fast = [îţ ðîéð åŵåý ţöö ƒåšţ ƒöŕ å þîåñö one two thre]
refused-held = [îţ ĥöļðš îñšţéåð öƒ ƒåðîñĝ one two t]
refused-slides = [îţš þîţçĥ šļîðéš, ļîķé å ṽöîçé one two thr]
refused-no-strike = [îţ ðöéšñ'ţ šöûñð ļîķé å þîåñö šţŕîķé one two three]
refused-not-sure = [ñöţ šûŕé ţĥåţ ŵåš å þîåñö šţŕîķé one two thr]
refused = [ñöţ å þîåñö šţŕîķé one tw]
tune-cents = [çéñţš on]
tune-cents-apart = [çéñţš, šţŕîñĝš åþåŕţ one two]
tune-cents-moving = [çéñţš, šţîļļ ḿöṽîñĝ one two]
unison-listening = [ļîšţéñîñĝ one]
unison-clean = [çļéåñ on]
unison-beating = [ƀéåţîñĝ { $rate } one t]
unison-beating-slowly = [ƀéåţîñĝ šļöŵļý one t]
unison-beating-plain = [ƀéåţîñĝ on]
unison-open = [{ $open } öƒ { $all } šţŕîñĝš one two]
target-equal = [éǫûåļ on]
target-from-equal = [{ $cents } ƒŕöḿ éǫûåļ one tw]
trace-steady = [šţéåðý on]
trace-rising = [ŕîšîñĝ { $cents } çéñţš å šéçöñð one two th]
trace-falling = [ƒåļļîñĝ { $cents } çéñţš å šéçöñð one two th]
tune-any-key = [Åñý ķéý on]
tune-only-key = [Öñļý { $key } one]
tune-picked = [Þîçķéð { $key } one t]
tune-no-keys = [Ñö ķéýš ýéţ one]
tune-keys-summary = [{ $count } öƒ 88 ķéýš, { $good } îñ ţûñé one two thre]
graph-curve = [{ $keys }, { $key } { $cents } one two]
graph-key = [{ $key }, { $hertz } Ĥž one tw]
graph-time = [{ $total }, { $keys } one t]
graph-spectrum = [{ $key }'š þåŕţîåļš, ýéļļöŵ öñéš ðîðñ'ţ ƒîţ one two three]
graph-spectrum-expected = [ŵĥéŕé { $key }'š þåŕţîåļš ƀéļöñĝ one two thr]
graph-partials = [{ $key }, { $fit } öƒ { $of } ƒîţ, { $hertz } Ĥž, šţîƒƒñéšš { $stiffness } çéñţš one two three four fiv]
graph-stiffness = [{ $strings }, ðåšĥéš åŕé ţĥé çûŕṽé, { $low } ţö { $high } çéñţš one two three four]
graph-stiffness-typical = [å ţýþîçåļ þîåñö one t]
graph-sound = [{ $hertz } Ĥž, { $peak } one tw]
graph-sound-peak = [þéåķ { $level } ðƁ one t]
graph-sound-silent = [šîļéñţ on]
graph-filtered = [{ NUMBER($partial, type: "ordinal") ->
        [one] { $partial }šţ þåŕţîåļ öƒ { $key }, { $hertz } Ĥž
        [two] { $partial }ñð þåŕţîåļ öƒ { $key }, { $hertz } Ĥž
        [few] { $partial }ŕð þåŕţîåļ öƒ { $key }, { $hertz } Ĥž
       *[other] { $partial }ţĥ þåŕţîåļ öƒ { $key }, { $hertz } Ĥž
    } on]
graph-filtered-around = [åŕöûñð { $hertz } Ĥž one tw]
graph-rises = [ñöŵ { $now }, ƀåŕ { $bar } one two]
graph-decisions = [šûŕé { $sure } one]
strike-detail = [{ $time }, { $unison } one t]
strike-partial = [{ NUMBER($partial, type: "ordinal") ->
        [one] { $partial }šţ
        [two] { $partial }ñð
        [few] { $partial }ŕð
       *[other] { $partial }ţĥ
    } on]
strike-before = [Ɓéƒöŕé on]
strike-after = [Åƒţéŕ on]
decision-ignored = [Šöûñð îĝñöŕéð one t]
decision-unsure = [{ $key }? on]
decision-unsure-why = [šûŕé { $sure }, ŵåîţîñĝ ƒöŕ å šéçöñð šţŕîķé one two three]
decision-again = [{ $key } åĝåîñ one]
decision-again-why = [šåḿé šţŕîķé, ķéþţ ţĥé ƒîŕšţ ŕéåðîñĝ one two thre]
decision-taken = [{ $key } ţåķéñ one]
decision-taken-both = [{ $key } ţåķéñ, ƀöţĥ šţŕîķéš one two t]
decision-taken-why = [šûŕé { $sure }, { $partials } one two]
decision-weighed = [{ $why }. Ñééðéð { $needed }% one two]
decision-weighed-others = [{ $why }. Ñééðéð { $needed }%, åļšö { $others } one two thre]
decision-other = [{ $key } { $share }% one t]
banner-table = [{ $table ->
        [none] Ţåŕĝéţš çöḿé ƒŕöḿ éǫûåļ ţéḿþéŕåḿéñţ ŵîţĥ ñö šţŕéţçĥ, ñöţ ƒŕöḿ ţĥîš þîåñö'š öŵñ šţŕîñĝš.
        [light] Ţåŕĝéţš çöḿé ƒŕöḿ ţĥé ļîĝĥţ šţŕéţçĥ ţåƀļé, ñöţ ƒŕöḿ ţĥîš þîåñö'š öŵñ šţŕîñĝš.
       *[medium] Ţåŕĝéţš çöḿé ƒŕöḿ ţĥé ḿéðîûḿ šţŕéţçĥ ţåƀļé, ñöţ ƒŕöḿ ţĥîš þîåñö'š öŵñ šţŕîñĝš.
    } on]
banner-table-button = [Ûšé îţš çûŕṽé one t]
banner-raise-needs-sweep = [Ţĥé þîţçĥ ŕåîšé ñééðš å ƀéƒöŕé þåšš öƒ ţĥîš ṽîšîţ. Šŵééþ ţĥé þîåñö ƒîŕšţ. one two three four five si]
banner-raise = [Þîţçĥ ŕåîšé: žéŕö öñ { $key } îš { $over } öƒ îţš ţåŕĝéţ. Îţ ŵåš { $before }. one two three four five]
banner-raise-most = [Þîţçĥ ŕåîšé: žéŕö öñ { $key } îš { $over } öƒ îţš ţåŕĝéţ, ţĥé ḿöšţ åļļöŵéð. Îţ ŵåš { $before }. one two three four five six se]
banner-raise-none = [Þîţçĥ ŕåîšé: žéŕö öñ { $key } îš îţš ţåŕĝéţ. Îţ ŵåš { $before }. one two three four f]
banner-raise-none-most = [Þîţçĥ ŕåîšé: žéŕö öñ { $key } îš îţš ţåŕĝéţ, ţĥé ḿöšţ åļļöŵéð. Îţ ŵåš { $before }. one two three four five si]
banner-plan-button = [Þļåñ o]
banner-lock = [Ţĥé ţûñîñĝ çûŕṽé îšñ'ţ ļöçķéð. Ļöçķ îţ öñ Šŵééþ šö ţåŕĝéţš çöḿé ƒŕöḿ ţĥé šţŕîñĝš ýöû ḿéåšûŕéð. one two three four five six seven]
banner-sweep = [Ţĥé ţûñîñĝ çûŕṽé îšñ'ţ ļöçķéð. Šŵééþ ţĥé þîåñö ƒîŕšţ šö ţåŕĝéţš çöḿé ƒŕöḿ îţš öŵñ šţŕîñĝš. one two three four five six sev]
banner-sweep-button = [Šŵééþ on]
