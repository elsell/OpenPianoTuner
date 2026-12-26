#!/bin/bash
# Photographs the app on an iPhone and an iPad simulator into build/review, so that it can be looked at without a Mac.
# Run build-core.sh first. Whatever goes wrong on the way, the pictures taken so far stay there.
set -uo pipefail
cd "$(dirname "$0")"
out="$PWD/build/review"
app=com.jsksell.opentuner.app
products=build/derived/Build/Products
rm -rf "$out" build/*.xcresult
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

open_app() { # device, then what the app is started with. Comes back once the app has something to show
  local ready i
  ready="$(xcrun simctl get_app_container "$1" $app data)/tmp/ready"
  rm -f "$ready"
  xcrun simctl launch --terminate-running-process "$1" $app "${@:2}" > /dev/null
  for i in {1..120}; do [ -e "$ready" ] && return; sleep 0.25; done
  echo "the app didn't get ready: ${*:2}" >&2
}
photograph() { # device, the picture's name, then what the app is started with
  open_app "$1" "${@:3}"
  sleep 3 # a strike is heard about a second in, and is worth looking at two seconds later
  xcrun simctl io "$1" screenshot "$out/$2.png" 2> /dev/null
}
tune=(-screen tune -act '{"do":"test.strike"}')
check=(-screen check -act '{"do":"check.strike"}')
octave=(-screen octave -act '{"do":"octave.strike"}')
photograph_all() { # device, its name
  local device="$1" name="$2" screen sample
  xcrun simctl bootstatus "$device" -b > /dev/null
  xcrun simctl status_bar "$device" override --time 9:41 --batteryState charged --batteryLevel 100 --cellularBars 4
  xcrun simctl install "$device" $products/Debug-iphonesimulator/OpenTuner.app || return 1
  open_app "$device" -screen tune
  sleep 3 # the first start after a boot is slow

  # Before anything was heard, and from then on with a made-up piano that has been worked on.
  if [ "$name" = iphone ]; then
    for screen in tune sweep octave; do photograph "$device" "new-$screen" -screen $screen; done
  fi
  sample="$(xcrun simctl get_app_container "$device" $app data)/tmp/sample.json"
  cp ../../review/sample-piano.json "$sample"
  open_app "$device" -sample "$sample"
  sleep 2

  photograph "$device" "$name-tune" "${tune[@]}"
  photograph "$device" "$name-check" "${check[@]}"
  photograph "$device" "$name-octave" "${octave[@]}"
  photograph "$device" "$name-tune-graph" -screen tune -act '{"do":"tune.sizeGraph","value":"spectrogram"}'
  for screen in sweep client piano settings methods lastTuning testPiano recording selfCheck; do
    photograph "$device" "$name-$screen" -screen $screen
  done
  xcrun simctl ui "$device" appearance dark
  photograph "$device" "$name-tune-dark" "${tune[@]}"
  photograph "$device" "$name-check-dark" "${check[@]}"
  photograph "$device" "$name-settings-dark" -screen settings
  xcrun simctl ui "$device" appearance light
  xcrun simctl ui "$device" content_size accessibility-large
  photograph "$device" "$name-tune-large-text" "${tune[@]}"
  photograph "$device" "$name-settings-large-text" -screen settings
  xcrun simctl ui "$device" content_size large
  xcrun simctl terminate "$device" $app
}
touch_it() { # device, its name, then the parts of Review to run
  local device="$1" name="$2" log="build/$2-touches.log" result
  xcodebuild test-without-building -xctestrun "$(ls $products/*.xctestrun)" -destination "id=$device" "${@:3}" \
    -test-timeouts-enabled YES -maximum-test-execution-time-allowance 420 -resultBundlePath "build/$name.xcresult" > "$log" 2>&1
  result=$?
  rm -rf "build/$name-touches"
  xcrun xcresulttool export attachments --path "build/$name.xcresult" --output-path "build/$name-touches" > /dev/null
  python3 - "build/$name-touches" "$out/$name" << 'P'
import json, pathlib, shutil, sys
folder = pathlib.Path(sys.argv[1])
for test in json.loads((folder / "manifest.json").read_text()):
    for a in test["attachments"]:
        if a["exportedFileName"].endswith(".png"):
            shutil.copy(folder / a["exportedFileName"], f"{sys.argv[2]}-{a['suggestedHumanReadableName'].split('_')[0]}.png")
P
  sips -r 270 "$out/$name"-sideways-*.png > /dev/null # they come out as the device lies, not as it is held
  if [ $result = 0 ]; then echo "$name: touches worked"; else echo "$name: touches FAILED"; tail -40 "$log"; fi
  return $result
}
look() { # device, its name, then the parts of Review to run
  photograph_all "$1" "$2"
  touch_it "$@"
}
look "$phone" iphone -only-testing Review/Review/testGraphs -only-testing Review/Review/testTouches -only-testing Review/Review/testSideways & one=$!
look "$pad" ipad -only-testing Review/Review/testSideways & two=$!
failed=0
wait $one || failed=1
wait $two || failed=1
exit $failed
