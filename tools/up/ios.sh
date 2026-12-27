#!/bin/bash
# Trial: an iPhone with 0.16.0 and work in it gets the new version. usage: ios.sh <old .app> <new .app> <folder for pictures>
set -uo pipefail
app=com.jsksell.opentuner.app out=$3; mkdir -p "$out"
device=$(xcrun simctl list devices available -j | python3 -c '
import json, re, sys
print(max((d["name"], d["udid"]) for kind in json.load(sys.stdin)["devices"].values() for d in kind if re.match(r"iPhone \d+ Pro$", d["name"]))[1])')
xcrun simctl boot "$device"; xcrun simctl bootstatus "$device" -b > /dev/null
place() { xcrun simctl get_app_container "$device" $app data; }
open() { rm -f "$(place)/tmp/ready"; xcrun simctl launch --terminate-running-process "$device" $app "$@" > /dev/null; for i in {1..120}; do [ -e "$(place)/tmp/ready" ] && break; sleep 0.25; done; sleep 3; }
shot() { xcrun simctl io "$device" screenshot "$out/$1.png" 2> /dev/null; echo "$1"; }
files() { (cd "$(place)/Library/Application Support" && find records images sounds -type f 2> /dev/null | sort | xargs -I{} md5 -r "{}"); }
xcrun simctl install "$device" "$1"; open -screen today
python3 - > "$(place)/tmp/sample.json" << 'P'
import json, time
records = json.load(open("review/sample-piano.json")); now = time.time() * 1000
records.append({"key": "sync", "text": json.dumps({"v": 1, "server": "tuning.example.com", "library": "made-up", "looked": now, "inStep": now})})
json.dump(records, open("/dev/stdout", "w"))
P
open -sample "$(place)/tmp/sample.json"; open -secret kept-by-the-old-one -screen clients; shot update-1-old-clients
open -screen settings; shot update-1-old-settings; echo "secrets, old app: $(cat "$(place)/tmp/secrets.txt")"
xcrun simctl terminate "$device" $app; files > /tmp/before; wc -l < /tmp/before
xcrun simctl install "$device" "$2"
open -screen clients; shot update-2-new-clients; echo "secrets, new app: $(cat "$(place)/tmp/secrets.txt")"
open -screen settings; shot update-2-new-settings; echo "secrets, second start: $(cat "$(place)/tmp/secrets.txt")"
xcrun simctl terminate "$device" $app; files > /tmp/after; echo "files that changed since:"; diff /tmp/before /tmp/after
gone=$(comm -23 <(awk '{print $2}' /tmp/before | sort) <(awk '{print $2}' /tmp/after | sort)); [ -z "$gone" ] && echo "ok    no file is gone" || echo "GONE $gone"
n=0
for label in "Piano Tuner" "Open Piano"; do
  n=$((n + 1)); cp -R "$2" /tmp/try$n.app
  plutil -replace CFBundleDisplayName -string "$label" /tmp/try$n.app/Info.plist; plutil -replace CFBundleIdentifier -string com.jsksell.try$n /tmp/try$n.app/Info.plist
  codesign -f -s - /tmp/try$n.app && xcrun simctl install "$device" /tmp/try$n.app
done
xcodebuild test-without-building -xctestrun "$(ls apps/ios/build/derived/Build/Products/*.xctestrun)" -destination "id=$device" -only-testing:Review/Review/testHome -resultBundlePath /tmp/home.xcresult > /tmp/home.log 2>&1; tail -5 /tmp/home.log
xcrun xcresulttool export attachments --path /tmp/home.xcresult --output-path /tmp/home > /dev/null
python3 - /tmp/home "$out" << 'P'
import json, pathlib, shutil, sys
folder = pathlib.Path(sys.argv[1])
for test in json.loads((folder / "manifest.json").read_text()):
    for a in test["attachments"]:
        if a["exportedFileName"].endswith(".png"): shutil.copy(folder / a["exportedFileName"], f"{sys.argv[2]}/{a['suggestedHumanReadableName'].split('_')[0]}.png")
P
xcrun simctl listapps "$device" | grep -B2 -A12 "$app" | grep -E 'Name|Executable|Path'
exit 0
