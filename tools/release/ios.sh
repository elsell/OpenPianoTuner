#!/usr/bin/env bash
# Signs the iOS app and sends it to TestFlight. Only the release workflow runs this, on a Mac that is thrown away afterwards.
# With `--rehearse` it only proves, without any secret, that the app archives for a real device.
# Same six secrets as Stuff Stash; see docs/accounts.md for where each comes from.
set -euo pipefail
cd "$(dirname "$0")/../.."
app=com.jsksell.opentuner.app
version=${VERSION:-0.0.0} # the Deliver workflow works it out (docs/releases.md)

if [ "${1:-}" = --rehearse ]; then
  apps/ios/build-core.sh device
  xcodebuild archive -quiet -project apps/ios/OpenPianoTuner.xcodeproj -scheme OpenPianoTuner -configuration Release -destination 'generic/platform=iOS' \
    -archivePath apps/ios/build/rehearsal.xcarchive MARKETING_VERSION="$version" CURRENT_PROJECT_VERSION=1 CODE_SIGNING_ALLOWED=NO
  built=apps/ios/build/rehearsal.xcarchive/Products/Applications/OpenPianoTuner.app
  plutil -p "$built/Info.plist"; ls -la "$built"
  [ "$(plutil -extract CFBundleIdentifier raw "$built/Info.plist")" = "$app" ]
  [ "$(plutil -extract ITSAppUsesNonExemptEncryption raw "$built/Info.plist")" = false ] # or every build waits for an answer
  echo "The iPhone and iPad app is ready to send as $app." | tee -a "${GITHUB_STEP_SUMMARY:-/dev/null}"
  exit
fi

room=$(mktemp -d); keychain=$room/signing.keychain-db; word=$(openssl rand -hex 24)
trap 'security delete-keychain "$keychain" 2> /dev/null || true; rm -rf "$room" "${installed:-}"' EXIT
umask 077
for part in BUILD_CERTIFICATE_BASE64:identity.p12 BUILD_PROVISION_PROFILE_BASE64:app.mobileprovision APP_STORE_CONNECT_API_KEY_BASE64:key.p8; do
  name=${part%%:*}; printf %s "${!name}" | base64 -d > "$room/${part#*:}"
done

security create-keychain -p "$word" "$keychain"
security set-keychain-settings -lut 7200 "$keychain"
security unlock-keychain -p "$word" "$keychain"
security import "$room/identity.p12" -P "$P12_PASSWORD" -k "$keychain" -T /usr/bin/codesign > /dev/null
security set-key-partition-list -S apple-tool:,apple:,codesign: -k "$word" "$keychain" > /dev/null
security list-keychains -d user -s "$keychain" login.keychain-db

security cms -D -i "$room/app.mobileprovision" > "$room/profile.plist"
read_profile() { /usr/libexec/PlistBuddy -c "Print :$1" "$room/profile.plist"; }
team=$(read_profile TeamIdentifier:0) uuid=$(read_profile UUID)
[ "$(read_profile Entitlements:application-identifier)" = "$team.$app" ] || { echo "The provisioning profile is for another app, not $app." >&2; exit 1; }
[ "$(date -u +%Y%m%d)" -lt "$(date -ju -f '%a %b %d %T %Z %Y' "$(read_profile ExpirationDate)" +%Y%m%d)" ] || { echo "The provisioning profile has expired. Make a new one and replace BUILD_PROVISION_PROFILE_BASE64." >&2; exit 1; }
installed="$HOME/Library/Developer/Xcode/UserData/Provisioning Profiles/$uuid.mobileprovision"
mkdir -p "$(dirname "$installed")"; cp "$room/app.mobileprovision" "$installed"

cat > "$room/options.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<plist version="1.0"><dict>
<key>method</key><string>app-store-connect</string><key>destination</key><string>upload</string>
<key>signingStyle</key><string>manual</string><key>signingCertificate</key><string>Apple Distribution</string>
<key>teamID</key><string>$team</string><key>provisioningProfiles</key><dict><key>$app</key><string>$uuid</string></dict>
<key>manageAppVersionAndBuildNumber</key><false/><key>uploadSymbols</key><true/>
</dict></plist>
PLIST

apps/ios/build-core.sh device
xcodebuild archive -quiet -project apps/ios/OpenPianoTuner.xcodeproj -scheme OpenPianoTuner -configuration Release -destination 'generic/platform=iOS' \
  -archivePath "$room/OpenPianoTuner.xcarchive" MARKETING_VERSION="$version" CURRENT_PROJECT_VERSION="$BUILD_NUMBER" \
  CODE_SIGN_STYLE=Manual CODE_SIGN_IDENTITY='Apple Distribution' DEVELOPMENT_TEAM="$team" PROVISIONING_PROFILE_SPECIFIER="$uuid"
xcodebuild -exportArchive -archivePath "$room/OpenPianoTuner.xcarchive" -exportPath "$room/out" -exportOptionsPlist "$room/options.plist" \
  -authenticationKeyPath "$room/key.p8" -authenticationKeyID "$APP_STORE_CONNECT_KEY_ID" -authenticationKeyIssuerID "$APP_STORE_CONNECT_ISSUER_ID"
echo "Sent Open Piano Tuner $version ($BUILD_NUMBER) to TestFlight. Apple usually takes a few minutes to process it." | tee -a "${GITHUB_STEP_SUMMARY:-/dev/null}"
