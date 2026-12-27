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
for d in $phone $pad; do xcrun simctl bootstatus $d -b > /dev/null; xcrun simctl install $d apps/ios/build/derived/Build/Products/Debug-iphonesimulator/OpenTuner.app; done
look $phone iphone-1-before
tools/trial/publish.sh good trial-screens-ios; sleep 310
look $phone iphone-2-newer-screens; look $pad ipad-2-newer-screens
tools/trial/publish.sh undrawable trial-screens-ios; sleep 310
look $phone iphone-3-with-a-pack-it-cannot-draw
xcrun simctl spawn $phone log show --last 3m --predicate 'subsystem == "org.opentuner.app"' 2> /dev/null | tail -5
