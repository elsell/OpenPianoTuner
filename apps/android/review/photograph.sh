#!/usr/bin/env bash
# Photographs the installed debug app on the running emulator, so that it can be looked at. It checks nothing by itself.
# photograph.sh phone|tablet FOLDER
set -uo pipefail
kind=$1 out=$2/$1
here=$(cd "$(dirname "$0")" && pwd)
mkdir -p "$out"

# show SCREEN THEME [more for am start]
show() { adb shell "am start -W -n com.jsksell.openpianotuner.app/org.openpianotuner.app.MainActivity --es screen $1 --es theme $2 --el pace 400 ${*:3}" > /dev/null; sleep 2; }
shot() { adb exec-out screencap -p > "$out/$1.png"; echo "$1"; }
# A tab as it looks in use: where it listens, the test piano has just been struck.
tab() {
  case $1 in
    tune) show tune "$2" --es act "'{\"do\":\"test.strike\"}'" ;;
    check | octave) show "$1" "$2" --es act "'{\"do\":\"$1.strike\"}'" ;;
    *) show "$1" "$2" ;;
  esac
}
dump() { adb shell uiautomator dump /sdcard/view.xml > /dev/null 2>&1; adb exec-out cat /sdcard/view.xml | python3 "$here/find.py" "$@"; }
# Finds something by its words or its label, and touches the middle of it.
tap() { local at; at=$(dump "$1") || { echo "  NOT ON SCREEN: $1"; return; }; adb shell input tap $at; sleep 1.5; }
# Says in the log whether these words are on screen now.
see() { if dump "$1" > /dev/null; then echo "  sees: $1"; else echo "  DOES NOT SEE: $1"; fi; }
# Every word on screen and where it is, in the log: left, top, right, bottom in pixels.
words() { echo "words on $1"; dump; }
# In the middle, or so many eighths from the left: on a tablet a sheet stands at the side.
swipe_up() { local s x; s=$(adb shell wm size | tail -1 | grep -oE '[0-9]+x[0-9]+'); x=$((${s%x*} * ${1:-4} / 8)); adb shell input swipe $x $((${s#*x} * 4 / 5)) $x $((${s#*x} * 3 / 5)) 300; sleep 1; }
turn() { adb shell settings put system user_rotation "$1"; sleep 3; }

# The business side, where the app opens: its tabs, their pages and what opens over them.
business() {
  for s in today clients pianos earnings; do show $s light; shot business-$s; done
  show today light
  for s in clientInfo card visit inspection invoice report shop prices paying invoicePage due activity clientEdit pastWork addressLists newPiano part photo invoiceAdd invoiceLine nudge pay payment refund price reminder; do show $s light; shot business-$s; done
  show pastWork light --es act "'{\"do\":\"past.setText\",\"value\":\"Date|Customer|Charge|Notes\\n2/23/2025|Ada Bell|75.00|Tuning\\n2/7/2026|Ruth Hale|150.00|Tuning; A=435. Payment via Venmo\\n4/4/2026|Eli Ford|0.00|Follow-up\\nsoon|Eli Ford|80.00|Tuning\"}'"
  shot business-past-found; see "3 visits for 3 clients, \$225.00 in all"; tap "Add 3 visits"; shot business-past-added; see "3 visits are in the app now."
  tap "3 visits"; shot business-past-ask; tap "Take out"; see "It is all out again."
  # what can't be undone is asked about first, over the sheet it is on
  show report light; swipe_up; shot business-report-payments; show payment light; swipe_up; tap "Delete this payment"; shot business-ask-payment; tap Cancel; see "Delete this payment"
  tap "Delete this payment"; tap Delete; shot business-payment-deleted; see "Take payment"
  show clientEdit light; for i in 1 2; do swipe_up; done; tap "Delete this client"; shot business-ask-client; adb shell input keyevent BACK; sleep 1; see "Delete this client"
  # leaving the tuning after a strike leads to its visit, and from there to a day with work in it
  show tune light --es act "'{\"do\":\"test.strike\"}'"; sleep 2; tap "Leave the tuning"; shot business-left-tuning; see "Go on tuning"; see "Service notes"
  adb shell input keyevent BACK; sleep 1; shot business-at-work; see "Notes, photos and invoice"
  tap "Go on tuning"; shot business-back-at-work; see "Leave the tuning"
  adb shell input keyevent BACK; sleep 1; see "Go on tuning"
  show pay light --es act "'{\"do\":\"pay.setHow\",\"value\":\"venmo\"}'"; shot business-pay-venmo; swipe_up; swipe_up; shot business-pay-venmo-further
  [ "$kind" = phone ] || return
  show pay light; tap Cash; shot business-pay-cash; tap "20%"; shot business-pay-tip; see "Tip"
  for s in today clientInfo card visit earnings invoice invoicePage pay; do show $s dark; shot business-$s-dark; done
  for s in today clients pianos clientInfo card visit inspection part earnings report invoice pay paying shop due reminder; do show $s light --es language en-XA; shot business-language-$s; done
  show earnings light --es language en-US --es act "'{\"do\":\"pay.quick\"}'"; shot business-pay-quick
  show today light --es language ar-XB; shot business-right-to-left
  show card light --es language en-US; swipe_up; swipe_up; tap "Last tuned before this app"; shot business-day; adb shell input keyevent BACK; sleep 1
  show today light; tap "Clients"; shot business-touch-1-clients; tap "Ruth Hale"; shot business-touch-2-client; see "Directions"
  tap "Practice piano"; shot business-touch-3-card; tap "Go on tuning"; shot business-touch-4-tuning; see "Octave"; see "Leave the tuning"
  tap "Leave the tuning"; shot business-touch-5-left
  show today light; tap "Clients"; tap "Ruth Hale"; tap "Practice piano"; tap "Back"; see "Directions"; adb shell input keyevent BACK; sleep 1; see "Find"; adb shell input keyevent BACK; sleep 1; see "Start tuning"
  show visit light; swipe_up; swipe_up; shot business-visit-photos; show part light; tap "Choose photos"; sleep 2; shot business-choose; adb shell input keyevent BACK; sleep 1
}

# An address that is suggested while it is typed, with the list of a small state from where the real app gets it.
addresses() {
  adb shell settings put secure show_ime_with_hard_keyboard 1
  show clients light --es act "'{\"do\":\"clients.new\"}'"
  for i in 1 2 3 4 5 6; do dump Address > /dev/null && break; sleep 2; done # what is typed into nothing presses buttons
  tap Address; adb shell input text '12%sch'; sleep 2; shot address-1-offer
  tap "Suggest addresses as I type"; shot address-2-lists
  for i in $(seq 30); do dump Vermont > /dev/null && break; swipe_up 7; done
  tap Vermont; sleep 4; shot address-3-list-kept
  adb shell input keyevent BACK; sleep 1.5
  tap Address; adb shell input keyevent MOVE_END; adb shell input text 'urch%sst,%sburl'; sleep 2; shot address-4-suggested; see "Burlington, VT 05401"
  tap "Burlington, VT 05401"; shot address-5-picked; words "the form with an address"
}

adb shell settings put global animator_duration_scale 0
adb shell settings put system accelerometer_rotation 0
adb logcat -c

# Before anything was heard, and then a piano that is already swept and tuned.
show tune light; sleep 5
if [ "$kind" = phone ]; then for s in today clients pianos tune sweep check octave client; do show $s light; shot new-$s; done; fi
show tune light -S --ez sample true; sleep 5

if [ "${ONLY:-}" = addresses ]; then addresses; elif [ "${ONLY:-}" = business ]; then business; else
business
addresses
for t in light dark; do for s in tune sweep check octave client; do tab $s $t; shot $s-$t; done; done
if [ "$kind" = phone ]; then
  tab tune light
  for s in settings account newPianos advanced methods stiffness plan pitchRaise temperament piano pianoSettings testPiano; do show $s light; shot $s-light; swipe_up; swipe_up; shot $s-light-further; done
  for s in recording lastTuning newPiano checks; do show $s light; shot $s-light; done
  tab tune dark
  for s in settings testPiano; do show $s dark; shot $s-dark; done

  adb shell settings put system font_scale 1.6; sleep 3
  for s in tune sweep check; do tab $s light; shot $s-large-text; done
  show settings light; shot settings-large-text
  adb shell settings put system font_scale 1.0; sleep 3

  # The made-up languages of words/README.md: long words, and right to left.
  for l in en-XA ar-XB; do
    for s in tune sweep check octave client; do
      show $s light --es language $l; case $s in tune) a=test ;; *) a=$s ;; esac
      case $s in tune | check | octave) show $s light --es language $l --es act "'{\"do\":\"$a.strike\"}'" ;; esac
      shot language-$l-$s
    done
    for s in settings account newPianos advanced methods stiffness plan pitchRaise temperament piano pianoSettings testPiano recording lastTuning; do show $s light --es language $l; shot language-$l-$s; done
    for g in key rises beats; do show tune light --es language $l --es act "'{\"do\":\"tune.showGraph\",\"value\":\"$g\"}'"; shot language-$l-graph-$g; done
  done
  show tune light --es language en-US --es act "'{\"do\":\"tune.showGraph\",\"value\":\"curve\"}'"

  # Every graph of Tune, small and large, each reached by a swipe from the one before.
  tab tune light
  for g in Curve Key Time Spectrum Spectrogram Partials Stiffness Sound "One partial" Strikes Decisions Trace Beats; do
    n=$((${n:-0} + 1)) file=graph-$(printf %02d $n)-$(tr 'A-Z ' 'a-z-' <<< "$g")
    # Struck again, so that there is something to see.
    tab tune light; shot $file-small
    tap "Make $g larger"; shot $file-large; see "Make $g smaller"
    tap "Make $g smaller"
    middle=$(dump "Make $g larger") && adb shell input swipe 900 $((${middle#* } + 150)) 200 $((${middle#* } + 150)) 250; sleep 1
  done

  # Does touching it work?
  tab tune light; words tune; see "Cents of this key over the last six seconds. Tap to enlarge"
  tap Beats; shot touch-1-beats; see "The strings of this key beating against each other. Tap to enlarge"
  tap Check; shot touch-2-check-tab; see "Upper key"
  tap "Practice piano"; tap Settings; shot touch-3-settings; see "New pianos"
  tap Close; shot touch-4-closed; see "Upper key"
  tap "Practice piano"; shot touch-5-pianos; see "New piano"
  adb shell input keyevent BACK; sleep 1.5; shot touch-6-back; see "Upper key"
  show tune light; tap "Test piano"; tap Strike; tap Beats; shot touch-7-behind-test-piano; see "The strings of this key beating against each other. Tap to enlarge"; see Strike
  tap Trace; tap Close

  # The small keyboard: a finger lands, leaves it and slides on.
  show check light; keys=$(dump "The two keys of this check. Tap a key to make it the upper one, or slide along to the one you want") && adb shell input swipe 200 ${keys#* } 800 $((${keys#* } + 200)) 600; sleep 1; shot touch-8-slid
  show methods light; tap "Show this sweep"; shot touch-9-sweep-on-curves; for i in 1 2 3 4 5; do swipe_up; done; tap "Light stretch table"; shot touch-10-table

  show tune light; tap "Tuning plan"; shot touch-11-plan; see "Pitch raise"

  # What Android finds by the app's own name: the file it shares, and the way back from signing in.
  show pianoSettings light; for i in 1 2 3; do swipe_up; done; tap "Export this piano"; shot touch-12-share
  adb shell input keyevent BACK; sleep 1.5
  adb shell "am start -W -a android.intent.action.VIEW -c android.intent.category.BROWSABLE -d 'opentuner://signed-in?error=trial'" | grep -E 'Status|Activity'; sleep 1; shot touch-13-back-from-sign-in

  turn 1
  for s in tune sweep check octave client; do tab $s light; shot $s-lying; done
  show methods light; shot methods-lying
  show testPiano light; shot testPiano-lying
  turn 0
else
  tab tune light
  for s in settings account advanced methods testPiano; do show $s light; shot $s-light; done
  tap Close; words tune; tap Sweep; shot touch-1-sweep-tab; see "Strike this key"
  turn 1
  for s in tune sweep check client; do tab $s light; shot $s-standing; done
  show testPiano dark; shot testPiano-standing
  turn 0
fi
show tune light -S --ez sample true --ez signedIn true; sleep 5
for s in settings account; do show $s light; shot $s-signed-in; done
fi
adb logcat -d > "$out/logcat.txt"
grep -A25 -E 'Process: com.jsksell.openpianotuner.app|ANR in com.jsksell.openpianotuner.app' "$out/logcat.txt" | head -80
adb shell dumpsys gfxinfo com.jsksell.openpianotuner.app | sed -n '/Total frames/,/99th/p'
exit 0
