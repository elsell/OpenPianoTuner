#!/bin/bash
# Trial only: what the app does before and after it was left and opened again many times. lag.sh iphone|ipad
set -uo pipefail
cd "$(dirname "$0")"
app=com.jsksell.opentuner.app
out=build/lag; mkdir -p $out
find_device() {
  xcrun simctl list devices available -j | python3 -c '
import json, re, sys
found = [(d["name"], d["udid"]) for kind in json.load(sys.stdin)["devices"].values() for d in kind if re.match(sys.argv[1], d["name"])]
print(max(found)[1])' "$1"
}
case "$1" in iphone) model='iPhone \d+ Pro$' ;; ipad) model='iPad Pro 13-inch' ;; esac
device="$(find_device "$model")" || exit 1
date; xcrun simctl boot "$device" &
xcodebuild build -project OpenPianoTuner.xcodeproj -scheme OpenPianoTuner -configuration Debug SWIFT_OPTIMIZATION_LEVEL=-O -destination 'generic/platform=iOS Simulator' \
  -derivedDataPath build/derived ARCHS=arm64 COMPILER_INDEX_STORE_ENABLE=NO -quiet 2>&1 | grep -v "warning\|note\||" | tail -20
date
xcrun simctl bootstatus "$device" -b > /dev/null
xcrun simctl install "$device" build/derived/Build/Products/Debug-iphonesimulator/OpenPianoTuner.app || exit 1
xcrun simctl privacy "$device" grant microphone $app
data="$(xcrun simctl get_app_container "$device" $app data)"
home() { echo "$data"; }
date; xcrun simctl boot "$device" &
open_app() {
  local ready i pid
  ready="$(home)/tmp/ready"; rm -f "$ready"
  pid="$(xcrun simctl launch --terminate-running-process "$device" $app "$@")"; running="${pid##* }"
  for i in {1..240}; do [ -e "$ready" ] && return; kill -0 "$running" || break; sleep 0.25; done
  date; echo "the app didn't get ready: $*"; tail -5 "$data/tmp/probe.log"; sleep 8
  for f in $(find ~/Library/Logs/DiagnosticReports -name 'OpenPianoTuner*' -mmin -1); do head -c 3000 "$f"; done
}
open_app -screen tune; sleep 3
cp ../../review/sample-piano.json "$(home)/tmp/sample.json"
open_app -sample "$(home)/tmp/sample.json"; sleep 3
part() { # name, then how it is opened
  echo; echo "################ $1"; date
  open_app "${@:2}"; sleep 7
  for ((i = 0; i < 6; i++)); do
    if ((i % 2)); then sample "$running" 9 1 -file $out/$1-return$i.txt > $out/said.txt 2>&1 & fi
    ((i % 2)) && sleep 1.5
    xcrun simctl launch "$device" com.apple.Preferences > /dev/null; sleep 2.5
    xcrun simctl launch "$device" $app > /dev/null; sleep 4
    if ((i % 2)); then wait %% 2> /dev/null; tail -2 $out/said.txt; sleep 1; fi
  done
  xcrun simctl io "$device" screenshot $out/$1-after.png 2> /dev/null
  kill -0 "$running" || echo "THE APP CLOSED"
  grep -v "no fit" "$(home)/tmp/probe.log"
  echo; echo "######## $1"; python3 ../../tools/tree.py $out/$1-return*.txt
}
part new -tab tune
part old -tab tune -old
part blank -blank
part today -tab today
part microphone -tab tune -act '{"do":"app.toggleMic"}'
