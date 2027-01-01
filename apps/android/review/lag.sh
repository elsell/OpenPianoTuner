#!/usr/bin/env bash
# Trial only: frames and processor time before and after the app was left and opened again.
set -uo pipefail
pkg=com.jsksell.openpianotuner.app main=$pkg/org.openpianotuner.app.MainActivity
start() { adb shell "am start -W -n $main $*" > /dev/null; }
strike() { start "--es act '{\"do\":\"test.strike\"}'"; }
cpu() { adb shell "cat /proc/\$(pidof $pkg)/stat" | awk '{print ($14+$15)*10}'; }
measure() {
  adb shell dumpsys gfxinfo $pkg reset > /dev/null; adb logcat -c
  local from; from=$(cpu)
  for i in 1 2 3 4; do [ "$2" = sound ] && strike; sleep 3; done
  echo "== $1: processor $(( $(cpu) - from )) ms in 12 s"
  adb shell dumpsys gfxinfo $pkg | grep -E "Total frames|Janky frames:|50th|90th|95th|99th|Missed Vsync|Slow UI" | sed 's/^/   /'
  adb logcat -d -s probe:I | tail -4 | cut -c34-
  adb shell dumpsys meminfo $pkg | grep -E "TOTAL PSS|Views:" | sed 's/^/   /'
}
again() { for ((i = 0; i < $1; i++)); do adb shell input keyevent HOME; sleep "$2"; start; sleep "$2"; done; }
start "--ez sample true --es screen tune"; sleep 8
for mode in sound silence; do
  measure "$mode, before" $mode
  again 10 1; measure "$mode, after 10 switches" $mode
done
strike; again 15 0.2; measure "sound, after 15 quick switches" sound
start "--es act '{\"do\":\"app.toggleMic\"}'"; sleep 2; measure "microphone on, before" silence
again 10 1; measure "microphone on, after 10 switches" silence
adb shell "for i in 1 2 3 4 5 6 7 8; do input keyevent HOME; am start -n $main; done" > /dev/null; sleep 3
measure "after 8 switches without a pause" silence
