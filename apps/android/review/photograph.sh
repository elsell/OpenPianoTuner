#!/usr/bin/env bash
# Photographs the installed debug app on the running emulator, so that it can be looked at. It checks nothing by itself.
# photograph.sh phone|tablet FOLDER
set -uo pipefail
kind=$1 out=$2/$1
here=$(cd "$(dirname "$0")" && pwd)
mkdir -p "$out"

# show SCREEN THEME [more for am start]
show() { adb shell "am start -W -n com.jsksell.openpianotuner.app/org.opentuner.app.MainActivity --es screen $1 --es theme $2 --el pace 400 ${*:3}" > /dev/null; sleep 2; }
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
swipe_up() { local s; s=$(adb shell wm size | tail -1 | grep -oE '[0-9]+x[0-9]+'); adb shell input swipe $((${s%x*} / 2)) $((${s#*x} * 4 / 5)) $((${s%x*} / 2)) $((${s#*x} * 3 / 5)) 300; sleep 1; }
turn() { adb shell settings put system user_rotation "$1"; sleep 3; }

adb shell settings put global animator_duration_scale 0
adb shell settings put system accelerometer_rotation 0
adb logcat -c

act() { show "$1" "${3:-light}" --es act "'$2'"; }
key() { local t=${3:-light}; act tune "{\"do\":\"test.setKey\",\"value\":\"$1\"}" $t; act tune "{\"do\":\"test.setOff\",\"value\":$2}" $t; act tune "{\"do\":\"test.setSpread\",\"value\":0}" $t; act tune "{\"do\":\"test.strike\"}" $t; sleep 2; }
show tune light; sleep 5; shot 1-gate
show newPiano light; shot 2-new-piano
show tune light -S --ez sample true; sleep 5
key 49 0; shot 3-check-offered
key 52 6; shot 4-slow-key
key 49 0 dark; shot 3-check-offered-dark
show check light; shot 5-check
show checks light; shot 6-saved-checks
show news light; shot 7-news
show piano light; shot 8-piano
act client '{"do":"client.startSelfCheck"}'; sleep 1
for i in 1 2 3 4 5 6 7 8 9; do adb shell "am start -W -n com.jsksell.openpianotuner.app/org.opentuner.app.MainActivity --el pace 60 --es act '{\"do\":\"test.strike\"}'" > /dev/null; sleep 5; done
shot 9-self-check
tap "Send it to your tuner"; sleep 2; shot 9-sent; adb shell input keyevent BACK; sleep 1
show piano light; tap "Open a client's self-check"; sleep 2; shot 10-picker; adb shell input keyevent BACK
turn 1; key 49 0; shot 3-check-offered-turned; turn 0
adb logcat -d > "$out/logcat.txt"
grep -A25 -E 'Process: com.jsksell.openpianotuner.app|ANR in com.jsksell.openpianotuner.app' "$out/logcat.txt" | head -60
exit 0
