#!/usr/bin/env bash
set -uo pipefail
out=$1; mkdir -p "$out"; app=com.jsksell.openpianotuner.app
adb logcat -c
net() { adb shell svc wifi $1; adb shell svc data $1; sleep 6; }
look() {
  adb shell am force-stop $app; sleep 1
  adb shell am start -W -n $app/org.opentuner.app.MainActivity --es screen tune --es theme light > /dev/null; sleep 12
  adb shell "am start -W -n $app/org.opentuner.app.MainActivity --es screen settings" > /dev/null; sleep 4
  adb exec-out screencap -p > "$out/$1.png"
  adb shell uiautomator dump /sdcard/v.xml > /dev/null 2>&1; x=$(adb exec-out cat /sdcard/v.xml)
  case $x in *"Changed without a new version"*) echo "$1: NEW screens" ;; *"Changed by someone"*) echo "$1: TAMPERED" ;; *) echo "$1: own screens" ;; esac
  sleep 5
}
net disable; look 1-first-start-without-a-connection
tools/trial/publish.sh good trial-screens-android
net enable; look 2-newer-screens
net disable; look 3-without-a-connection; net enable
tools/trial/publish.sh torn trial-screens-android; sleep 310; look 4-after-a-torn-pack
tools/trial/publish.sh undrawable trial-screens-android; sleep 310; look 5-with-a-pack-it-cannot-draw; look 6-and-again
adb logcat -d | grep -E "OpenTuner|FATAL|AndroidRuntime" | head -40
