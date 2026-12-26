#!/usr/bin/env bash
# Photographs the installed debug app on the running emulator, so that it can be looked at. It checks nothing by itself.
# photograph.sh phone|tablet FOLDER
set -uo pipefail
kind=$1 out=$2/$1
here=$(cd "$(dirname "$0")" && pwd)
mkdir -p "$out"

open() { adb shell am start -W -n org.opentuner.app/.MainActivity --es screen "$1" --es theme "$2" --el pace 400 > /dev/null; sleep "${3:-2}"; }
shot() { adb exec-out screencap -p > "$out/$1.png"; echo "$1"; }
# Finds something by its words or its label, and touches the middle of it.
tap() {
  adb shell uiautomator dump /sdcard/view.xml > /dev/null 2>&1
  local at; at=$(adb exec-out cat /sdcard/view.xml | python3 "$here/find.py" "$1") || { echo "not on screen: $1"; return; }
  adb shell input tap $at; sleep 1.5
}
# Says in the log whether these words are on screen now.
see() {
  adb shell uiautomator dump /sdcard/view.xml > /dev/null 2>&1
  if adb exec-out cat /sdcard/view.xml | python3 "$here/find.py" "$1" > /dev/null; then echo "  sees: $1"; else echo "  DOES NOT SEE: $1"; fi
}
# Every word on screen and where it is, in the log: left, top, right, bottom in pixels.
words() {
  echo "words on $1"
  adb shell uiautomator dump /sdcard/view.xml > /dev/null 2>&1
  adb exec-out cat /sdcard/view.xml | python3 "$here/find.py"
}
swipe_up() { local s; s=$(adb shell wm size | tail -1 | grep -oE '[0-9]+x[0-9]+'); adb shell input swipe $((${s%x*} / 2)) $((${s#*x} * 3 / 4)) $((${s%x*} / 2)) $((${s#*x} / 5)) 300; sleep 1.2; }

adb shell settings put global animator_duration_scale 0
adb shell settings put system accelerometer_rotation 0
adb logcat -c

if [ "$kind" = phone ]; then
  open tune light 6
  for t in light dark; do
    for s in tune sweep check octave client; do open $s $t; shot $s-$t; done
    for s in settings piano methods testPiano; do
      open tune $t 1; open $s $t; shot $s-$t
      swipe_up; swipe_up; shot $s-$t-further
    done
  done
  for s in recording lastTuning selfCheck; do open tune light 1; open $s light; swipe_up; shot $s-light; done

  open tune light
  adb shell settings put system font_scale 1.6; sleep 4
  for s in tune sweep client; do open $s light; shot $s-large-text; done; open tune light; words "tune, large text"
  open settings light; swipe_up; shot settings-large-text
  adb shell settings put system font_scale 1.0; sleep 4

  # Does touching it work?
  open tune light; words tune; see "Cents of this key over the last six seconds"
  tap Beats; shot touch-1-beats; see "The strings of this key beating against each other"
  tap Check; shot touch-2-check-tab; see "Upper key"
  tap Settings; shot touch-3-settings; see "This piano"; words settings
  tap Close; shot touch-4-closed; see "Upper key"
  tap "Practice piano"; shot touch-5-pianos; see "Church hall upright"
  adb shell input keyevent BACK; sleep 1.5; shot touch-6-back; see "Upper key"
  open tune light; adb shell settings put system user_rotation 1; sleep 4; shot tune-lying; open sweep light; shot sweep-lying
  adb shell settings put system user_rotation 0; sleep 3
else
  open tune light 6
  for t in light dark; do for s in tune sweep check octave client; do open $s $t; shot $s-$t; done; done
  for s in settings testPiano methods; do open tune light 1; open $s light; shot $s-light; done
  open tune dark 1; open testPiano dark; shot testPiano-dark
  tap Close; words tune; tap Sweep; shot touch-1-sweep-tab; see "Strike this key"
  adb shell settings put system user_rotation 1; sleep 4
  for s in tune sweep client; do open $s light; shot $s-standing; done
  open settings light; shot settings-standing
  adb shell settings put system user_rotation 0
fi
adb logcat -d > "$out/logcat.txt"
grep -A25 -E 'Process: org.opentuner|ANR in org.opentuner' "$out/logcat.txt" | head -80
adb shell dumpsys gfxinfo org.opentuner.app | sed -n '/Total frames/,/99th/p'
exit 0
