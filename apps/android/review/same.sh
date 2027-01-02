#!/usr/bin/env bash
# Trial only: where everything stands on the screens that fit their window, in the app of main and in the changed one.
set -uo pipefail
pkg=com.jsksell.openpianotuner.app main=$pkg/org.openpianotuner.app.MainActivity out=$RUNNER_TEMP/same
mkdir -p "$out"
start() { adb shell "am start -W -n $main $*" > /dev/null; }
look() { # app, name
  local i
  for i in 1 2 3; do adb shell uiautomator dump /sdcard/d.xml > /dev/null 2>&1 && break; sleep 1; done
  adb shell cat /sdcard/d.xml | python3 -c '
import re, sys
for n in re.findall(r"<node .*?>", sys.stdin.read()):
    a = dict(re.findall(r"(\S+?)=\"(.*?)\"", n))
    print(a.get("bounds"), a.get("text"), a.get("content-desc"))' > "$out/$2.$1"
}
for app in main new; do
  adb uninstall $pkg > /dev/null 2>&1; adb install -g "$RUNNER_TEMP/$app.apk" | tail -1
  for shape in 1080x2400,420,1.0 1080x1920,420,1.0 1080x1920,480,1.3 720x1280,320,1.0 1920x1080,420,1.0 1600x2560,320,1.0 2560x1600,320,1.0 1080x2000,420,1.6; do
    IFS=, read -r size dots type <<< "$shape"
    adb shell "am force-stop $pkg; wm size $size; wm density $dots; settings put system font_scale $type"; sleep 2
    adb shell pm clear $pkg > /dev/null; adb shell pm grant $pkg android.permission.RECORD_AUDIO
    start "--ez sample true --es screen tune"; sleep 6
    for screen in tune sweep check octave; do start "--es screen $screen"; sleep 2; look $app "$size-$type-$screen"; done
  done
done
for f in "$out"/*.main; do
  n=${f%.main}
  if cmp -s "$f" "$n.new"; then echo "same: $(basename "$n"), $(wc -l < "$f") things"; else echo "DIFFERENT: $(basename "$n")"; diff "$f" "$n.new" | head -12; fi
done
