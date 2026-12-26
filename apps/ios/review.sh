#!/bin/bash
# Photographs the app on an iPhone and an iPad simulator into build/review, so that it can be looked at without a Mac.
# Run build-core.sh first.
set -uo pipefail
cd "$(dirname "$0")"
out="$PWD/build/review"
app=org.opentuner.app
rm -rf "$out"
mkdir -p "$out"

find_device() {
  xcrun simctl list devices available -j | python3 -c '
import json, sys
found = [d["udid"] for kind in json.load(sys.stdin)["devices"].values() for d in kind if d["name"].split(" (")[0] == sys.argv[1]]
print(found[-1])' "$1"
}
phone="$(find_device 'iPhone 17 Pro')" && pad="$(find_device 'iPad Pro 13-inch')" || { echo "no such simulator" >&2; exit 1; }
for device in "$phone" "$pad"; do xcrun simctl boot "$device" & done

xcodebuild build-for-testing -project OpenTuner.xcodeproj -scheme OpenTuner -destination 'generic/platform=iOS Simulator' \
  -derivedDataPath build/derived ARCHS=arm64 COMPILER_INDEX_STORE_ENABLE=NO -quiet || exit 1
products=build/derived/Build/Products

photograph() { # device, its name, then name:arguments for each picture
  local device="$1" name="$2"; shift 2
  xcrun simctl bootstatus "$device" -b > /dev/null
  xcrun simctl status_bar "$device" override --time 9:41 --batteryState charged --batteryLevel 100 --cellularBars 4
  xcrun simctl install "$device" "$products/Debug-iphonesimulator/OpenTuner.app"
  xcrun simctl launch "$device" $app > /dev/null; sleep 8 # the first start after a boot is slow
  for shot in "$@"; do
    xcrun simctl launch --terminate-running-process "$device" $app ${shot#*:} > /dev/null
    sleep 3
    xcrun simctl io "$device" screenshot "$out/$name-${shot%%:*}.png" 2> /dev/null
  done
  xcrun simctl ui "$device" content_size accessibility-large
  xcrun simctl launch --terminate-running-process "$device" $app -screen tune > /dev/null; sleep 3
  xcrun simctl io "$device" screenshot "$out/$name-tune-large-text.png" 2> /dev/null
  xcrun simctl ui "$device" content_size large
  xcrun simctl terminate "$device" $app
}
shots=(
  "tune:-screen tune -theme light" "tune-dark:-screen tune -theme dark" "sweep:-screen sweep" "check:-screen check"
  "octave:-screen octave" "client:-screen client" "piano:-screen piano" "settings:-screen settings" "settings-dark:-screen settings -theme dark"
  "methods:-screen methods" "testPiano:-screen testPiano" "recording:-screen recording" "selfCheck:-screen selfCheck"
)
photograph "$phone" iphone "${shots[@]}"
photograph "$pad" ipad "${shots[@]}"

touch_it() { # device, its name, which part of Review
  xcodebuild test-without-building -xctestrun "$(ls $products/*.xctestrun)" -destination "id=$1" -only-testing "Review/Review/$3" \
    -resultBundlePath "build/$2-$3.xcresult" > "$out/$2-$3.log" 2>&1
  local result=$?
  xcrun xcresulttool export attachments --path "build/$2-$3.xcresult" --output-path "build/$2-$3" > /dev/null
  python3 - "build/$2-$3" "$out/$2" << 'P'
import json, pathlib, shutil, sys
folder = pathlib.Path(sys.argv[1])
for test in json.loads((folder / "manifest.json").read_text()):
    for a in test["attachments"]:
        if a["exportedFileName"].endswith(".png"):
            shutil.copy(folder / a["exportedFileName"], f"{sys.argv[2]}-{a['suggestedHumanReadableName'].split('_')[0]}.png")
P
  grep '^LOOK' "$out/$2-$3.log" | sed "s/^LOOK/$2/"
  [ $result = 0 ] && echo "$2 $3: worked" || { echo "$2 $3: FAILED"; tail -30 "$out/$2-$3.log"; failed=1; }
}
failed=0
rm -rf build/*.xcresult
xcrun simctl io "$phone" recordVideo --codec h264 --force "$out/iphone-touches.mp4" 2> /dev/null &
film=$!
touch_it "$phone" iphone testTouches
kill -INT $film; wait $film
for way in testUpright testSideways; do
  touch_it "$phone" iphone $way
  touch_it "$pad" ipad $way
done
exit $failed
