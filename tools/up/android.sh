#!/usr/bin/env bash
# Trial: a phone with 0.16.0 and work in it gets the new version. usage: android.sh <old apk> <new apk> <folder for pictures>
set -uo pipefail
app=com.jsksell.openpianotuner.app out=$3; mkdir -p "$out"
shot() { adb exec-out screencap -p > "$out/$1.png"; echo "$1"; }
dump() { adb shell uiautomator dump /sdcard/view.xml > /dev/null 2>&1; adb exec-out cat /sdcard/view.xml | python3 apps/android/review/find.py "$@"; }
files() { adb shell "run-as $app sh -c 'cd /data/data/$app; find files shared_prefs -type f | sort | xargs md5sum'"; }
s=$(adb shell wm size | tail -1 | grep -oE '[0-9]+x[0-9]+'); w=${s%x*} h=${s#*x}
adb install -g "$1"
old() { adb shell "am start -W -n $app/org.opentuner.app.MainActivity $*" > /dev/null; sleep 4; }
old -S --ez sample true --ez signedIn true --es screen today; sleep 5
old --es screen due --es act "'{\"do\":\"due.setRemind\",\"value\":true}'"; shot update-1-old-reminders
old --es screen clients; shot update-1-old-clients
old --es screen settings; shot update-1-old-settings
adb shell input keyevent HOME; sleep 2
adb shell input swipe $((w / 2)) $((h * 4 / 5)) $((w / 2)) $((h / 5)) 200; sleep 3; shot update-1-old-all-apps
at=$(dump OpenTuner) && { adb shell input draganddrop $at $((w / 2)) $((h / 2)) 2500; sleep 3; }
adb shell input keyevent HOME; sleep 2; shot update-1-old-home
adb shell am force-stop nothing; sleep 1
echo "alarms before:"; adb shell dumpsys alarm | grep -A3 "$app" | grep -E 'tag=|ReminderReceiver|when=' | sort | uniq -c | head
files > /tmp/before; wc -l < /tmp/before
adb install -r "$2"; sleep 8
echo "alarms after, before the app was opened:"; adb shell dumpsys alarm | grep -A3 "$app" | grep -E 'tag=|ReminderReceiver|when=' | sort | uniq -c | head
files > /tmp/updated; diff /tmp/before /tmp/updated && echo "ok    the update alone changed no file"
adb shell input keyevent HOME; sleep 3; shot update-2-new-home
at=$(dump "Open Piano Tuner") && { echo "the icon is still on the Home screen"; adb shell input tap $at; sleep 6; shot update-2-new-opened-from-icon; }
adb shell am force-stop $app; sleep 1
new() { adb shell "am start -W -n $app/org.openpianotuner.app.MainActivity $*" > /dev/null; sleep 4; }
new --es screen clients; shot update-2-new-clients
new --es screen settings; shot update-2-new-settings
new --es screen due; shot update-2-new-reminders
files > /tmp/after; echo "files that changed since:"; diff /tmp/before /tmp/after
gone=$(comm -23 <(awk '{print $2}' /tmp/before | sort) <(awk '{print $2}' /tmp/after | sort)); [ -z "$gone" ] && echo "ok    no file is gone" || echo "GONE $gone"
adb shell "am start -W -a android.intent.action.VIEW -c android.intent.category.BROWSABLE -d 'opentuner://signed-in?error=trial'" | grep -E 'Status|Activity'
adb logcat -d | grep -E 'FATAL|OpenPianoTuner|Unable to' | head -20
exit 0
