#!/bin/bash
# Photographs the app on an iPhone or an iPad simulator into build/review, so that it can be looked at without a Mac.
# review.sh iphone|ipad [pictures|graphs|touches|languages|business|owner], or all of them when it isn't said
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
import json, re, sys
found = [(d["name"], d["udid"]) for kind in json.load(sys.stdin)["devices"].values() for d in kind if re.match(sys.argv[1], d["name"])]
print(max(found)[1])' "$1"
}
case "${1:-iphone}" in
  iphone) name=iphone model='iPhone \d+ Pro$' touches=(testGraphs testTouches testSideways testWorkingDay) ;;
  ipad) name=ipad model='iPad Pro 13-inch' touches=(testSideways testWorkingDay) ;;
esac
device="$(find_device "$model")" || { echo "no such simulator" >&2; exit 1; }
xcrun simctl boot "$device" &

xcodebuild build-for-testing -project OpenTuner.xcodeproj -scheme OpenTuner -destination 'generic/platform=iOS Simulator' \
  -derivedDataPath build/derived ARCHS=arm64 COMPILER_INDEX_STORE_ENABLE=NO -quiet || exit 1

open_app() { # device, then what the app is started with. Comes back once the app has something to show
  local ready i pid
  ready="$(xcrun simctl get_app_container "$1" $app data)/tmp/ready"
  rm -f "$ready"
  pid="$(xcrun simctl launch --terminate-running-process "$1" $app "${@:2}")"
  running="${pid##* }"
  for i in {1..120}; do [ -e "$ready" ] && return; sleep 0.25; done
  echo "the app didn't get ready: ${*:2}" >&2
}
photograph() { # device, the picture's name, then what the app is started with
  open_app "$1" "${@:3}"
  sleep 3 # a strike is heard about a second in, and is worth looking at two seconds later
  xcrun simctl io "$1" screenshot "$out/$2.png" 2> /dev/null
  kill -0 "$running" 2> /dev/null && return
  echo "$2: THE APP CLOSED BY ITSELF"
  sleep 5 # the report takes a moment
  find ~/Library/Logs/DiagnosticReports -name 'OpenTuner*' -mmin -2 -exec cp {} "$out/" \;
  failed=1
}
tune=(-screen tune -act '{"do":"test.strike"}')
check=(-screen check -act '{"do":"check.strike"}')
octave=(-screen octave -act '{"do":"octave.strike"}')
prepare() { # device
  xcrun simctl bootstatus "$1" -b > /dev/null
  xcrun simctl status_bar "$1" override --time 9:41 --batteryState charged --batteryLevel 100 --cellularBars 4
  xcrun simctl install "$1" $products/Debug-iphonesimulator/OpenTuner.app || return 1
  open_app "$1" -screen welcome
  sleep 3 # the first start after a boot is slow
}
fill() { # device, signed-in or nothing, then which samples. From then on it has a made-up piano that has been worked on
  local sample
  sample="$(xcrun simctl get_app_container "$1" $app data)/tmp/sample.json"
  python3 - "${2:-}" "${@:3}" > "$sample" << 'P'
import json, sys, time
records = [r for name in sys.argv[2:] or ["piano"] for r in json.load(open(f"../../review/sample-{name}.json"))]
if sys.argv[1]:
    now = time.time() * 1000
    records.append({"key": "sync", "text": json.dumps({"v": 1, "server": "tuning.example.com", "library": "made-up", "looked": now, "inStep": now})})
    records.append({"key": "sign-in", "text": json.dumps({"pass": "made-up"})})
json.dump(records, sys.stdout)
P
  open_app "$1" -sample "$sample"
  sleep 2
}
photograph_all() { # device, its name
  local device="$1" name="$2" screen
  photograph "$device" "$name-tune" "${tune[@]}"
  photograph "$device" "$name-check" "${check[@]}"
  photograph "$device" "$name-octave" "${octave[@]}"
  photograph "$device" "$name-tune-graph" -screen tune -act '{"do":"tune.sizeGraph","value":"spectrogram"}'
  for screen in sweep client piano pianoSettings newPiano settings account newPianos advanced methods stiffness plan pitchRaise temperament lastTuning testPiano recording selfCheck checks; do
    photograph "$device" "$name-$screen" -tab tune -screen $screen
  done
  photograph "$device" "$name-methods-sweep" -screen methods -act '{"do":"methods.setShowSweep","value":true}'
  xcrun simctl ui "$device" appearance dark
  photograph "$device" "$name-tune-dark" "${tune[@]}"
  photograph "$device" "$name-check-dark" "${check[@]}"
  photograph "$device" "$name-settings-dark" -screen settings
  xcrun simctl ui "$device" appearance light
  xcrun simctl ui "$device" content_size accessibility-large
  photograph "$device" "$name-tune-large-text" "${tune[@]}"
  photograph "$device" "$name-settings-large-text" -screen settings
  xcrun simctl ui "$device" content_size large
  fill "$device" signed-in
  for screen in settings account; do photograph "$device" "$name-$screen-signed-in" -screen $screen; done
  fill "$device"
  xcrun simctl terminate "$device" $app
}
photograph_languages() { # device, its name. The made-up languages of words/README.md: long words, and right to left
  local language screen as
  for language in en-XA ar-XB; do
    as="$2-language-$language"
    photograph "$1" "$as-tune" "${tune[@]}" -AppleLanguages "($language)"
    photograph "$1" "$as-check" "${check[@]}" -AppleLanguages "($language)"
    photograph "$1" "$as-octave" "${octave[@]}" -AppleLanguages "($language)"
    for graph in key rises beats; do photograph "$1" "$as-graph-$graph" -screen tune -act '{"do":"tune.showGraph","value":"'$graph'"}' -AppleLanguages "($language)"; done
    for screen in sweep client piano pianoSettings settings account newPianos advanced methods stiffness plan pitchRaise temperament testPiano recording lastTuning; do
      photograph "$1" "$as-$screen" -tab tune -screen $screen -AppleLanguages "($language)"
    done
  done
}
photograph_business() { # device, its name. The business side, where the app opens: its tabs, their pages and what opens over them
  local screen language
  local all="today clients pianos earnings clientInfo card visit inspection invoice report shop prices paying invoicePage due activity clientEdit newPiano part photo invoiceAdd invoiceLine nudge pay payment refund price reminder"
  for screen in $all; do
    photograph "$1" "$2-business-$screen" -screen $screen
    [ "$2" = ipad ] || photograph "$1" "$2-business-language-$screen" -screen $screen -AppleLanguages "(en-XA)"
  done
  # leaving the tuning after a strike leads to its visit, and from there to a day with work in it
  local wait='{"do":"tune.setWave","value":"trace"}'
  photograph "$1" "$2-business-left-tuning" -screen tune -act "$(printf '%s\n' '{"do":"tune.skipSweep"}' '{"do":"test.strike"}' "$wait" "$wait" "$wait" "$wait" "$wait" '{"do":"app.leave"}')"
  photograph "$1" "$2-business-at-work" -screen today
  photograph "$1" "$2-business-pay-venmo" -screen pay -act '{"do":"pay.setHow","value":"venmo"}'
  photograph "$1" "$2-business-pay-cash" -screen pay -act '{"do":"pay.setTip","value":"20"}'$'\n{"do":"pay.setHow","value":"cash"}'
  photograph "$1" "$2-business-pay-quick" -screen earnings -act '{"do":"pay.quick"}'
  xcrun simctl ui "$1" appearance dark
  photograph "$1" "$2-business-pay-venmo-dark" -screen pay -act '{"do":"pay.setHow","value":"venmo"}'
  for screen in today clientInfo card visit earnings invoice invoicePage; do photograph "$1" "$2-business-$screen-dark" -screen $screen; done
  xcrun simctl ui "$1" appearance light
  photograph "$1" "$2-business-today-right-to-left" -screen today -AppleLanguages "(ar-XB)"
  photograph "$1" "$2-business-card-right-to-left" -screen card -AppleLanguages "(ar-XB)"
  xcrun simctl ui "$1" content_size accessibility-large
  photograph "$1" "$2-business-today-large-text" -screen today
  photograph "$1" "$2-business-visit-large-text" -screen visit
  xcrun simctl ui "$1" content_size large
  # last, since it stays paid
  photograph "$1" "$2-business-pay-done" -screen pay -act '{"do":"pay.setHow","value":"check"}'$'\n{"do":"pay.done"}'
}
photograph_owner() { # device, its name. A piano owner's side, and what comes from them in the tuner's app
  local screen language
  fill "$1" "" owner
  for screen in home ownVisits ownInvoices ownVisit ownPhoto ownInvoice hear ask ownSettings; do photograph "$1" "$2-owner-$screen" -screen $screen; done
  photograph "$1" "$2-owner-selfCheck" -screen home -act '{"do":"client.startSelfCheck"}'
  xcrun simctl ui "$1" appearance dark
  for screen in home ownVisit ask; do photograph "$1" "$2-owner-$screen-dark" -screen $screen; done
  xcrun simctl ui "$1" appearance light
  if [ "$2" = iphone ]; then
    for language in en-XA ar-XB; do
      for screen in home ownVisit ownInvoice ask; do photograph "$1" "$2-owner-language-$language-$screen" -screen $screen -AppleLanguages "($language)"; done
    done
    xcrun simctl ui "$1" content_size accessibility-large
    photograph "$1" "$2-owner-home-large-text" -screen home
    xcrun simctl ui "$1" content_size large
    touch_it "$1" "$2-owner" -only-testing:Review/Review/testOwner || failed=1
  fi
  fill "$1" "" piano shared
  for screen in clients clientInfo sharing; do photograph "$1" "$2-shared-$screen" -screen $screen; done
  photograph "$1" "$2-shared-letter" -screen clientInfo -act '{"do":"letter.open","id":"my5vdim0bl39l"}'
  fill "$1"
}
photograph_graphs() { # device, its name. Every graph of Tune: small, large and, where it zooms, closer
  local device="$1" name="$2" strike='{"do":"test.strike"}' n=0 graph as
  for graph in curve key time spectrum spectrogram partials stiffness sound filtered rises decisions trace beats; do
    n=$((n + 1)); as="$name-graph-$(printf %02d $n)-$graph"
    photograph "$device" "$as-small" -screen tune -act "$strike"$'\n{"do":"tune.showGraph","value":"'"$graph"'"}'
    photograph "$device" "$as-large" -screen tune -act "$strike"$'\n{"do":"tune.sizeGraph","value":"'"$graph"'"}'
    case $graph in key | decisions) continue ;; esac
    photograph "$device" "$as-closer" -screen tune -act "$strike"$'\n{"do":"tune.sizeGraph","value":"'"$graph"'"}'$'\n{"do":"tune.zoomGraph","graph":"'"$graph"'","by":3,"x":0.6,"y":0.5,"dx":0,"dy":0}'
  done
}
touch_it() { # device, its name, then the parts of Review to run
  local device="$1" name="$2" log="build/$2-touches.log" result
  rm -rf "build/$name.xcresult"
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
  sips -r 270 "$out/$name"-sideways-*.png > /dev/null 2>&1 # they come out as the device lies, not as it is held
  if [ $result = 0 ]; then echo "$name: touches worked"; else echo "$name: touches FAILED"; grep -E "error: |^Test Case|t = .*(Tap|Swipe|Pinch|Waiting)" "$log" | tail -60; fi
  return $result
}
part="${2:-all}" failed=0
prepare "$device" || exit 1
if [[ $part = all || $part = owner ]]; then # the first question, and an owner without a technician
  photograph "$device" "$name-new-welcome" -screen welcome
  photograph "$device" "$name-new-home" -screen welcome -act '{"do":"role.choose","value":"owner"}'
  photograph "$device" "$name-new-join" -screen join
fi
open_app "$device" -screen welcome -act '{"do":"role.choose","value":"tuner"}'
if [ "$name" = iphone ] && [[ $part = all || $part = pictures ]]; then # before anything was heard
  for screen in today clients pianos tune sweep octave newPiano; do photograph "$device" "new-$screen" -screen $screen; done
fi
fill "$device"
[[ $part = all || $part = pictures ]] && { photograph_all "$device" "$name" || failed=1; }
[[ $part = all || $part = languages ]] && { photograph_languages "$device" "$name" || failed=1; }
[[ $part = all || $part = business ]] && { photograph_business "$device" "$name" || failed=1; }
[[ $part = all || $part = owner ]] && { photograph_owner "$device" "$name" || failed=1; }
[[ $part = all || $part = touches ]] && { touch_it "$device" "$name" "${touches[@]/#/-only-testing:Review/Review/}" || failed=1; }
[[ $part = all || $part = graphs ]] && { photograph_graphs "$device" "$name" || failed=1; }
exit $failed
