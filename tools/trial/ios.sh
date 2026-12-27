#!/usr/bin/env bash
set -uo pipefail
out=$1; mkdir -p "$out"; app=com.jsksell.opentuner.app
look() { # device, name
  xcrun simctl terminate "$1" $app 2> /dev/null; sleep 1
  xcrun simctl launch "$1" $app -screen tune > /dev/null; sleep 12
  xcrun simctl terminate "$1" $app; sleep 1
  xcrun simctl launch "$1" $app -screen tune -act '{"do":"app.open","screen":"settings"}' > /dev/null; sleep 9
  xcrun simctl io "$1" screenshot "$out/$2.png" 2> /dev/null; echo "took $2"
  sleep 4
}
find_device() { xcrun simctl list devices available -j | python3 -c 'import json,re,sys
f=[(d["name"],d["udid"]) for k in json.load(sys.stdin)["devices"].values() for d in k if re.match(sys.argv[1],d["name"])]; print(max(f)[1])' "$1"; }
phone=$(find_device 'iPhone \d+ Pro$') pad=$(find_device 'iPad Pro 13-inch')
for d in $pad; do xcrun simctl bootstatus $d -b > /dev/null; xcrun simctl install $d apps/ios/build/derived/Build/Products/Debug-iphonesimulator/OpenTuner.app; done
tools/trial/publish.sh good trial-screens-ios; sleep 310
for i in 1 2 3; do
  look $pad ipad-$i
  echo "--- kept after $i"; data=$(xcrun simctl get_app_container $pad $app data); find "$data" -name '*screens*' | head; grep -rlE '"newest"' "$data/Library" 2> /dev/null | head -3 | while read -r f; do head -c 200 "$f"; echo; done
done
