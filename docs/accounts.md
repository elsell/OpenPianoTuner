# Getting Open Piano Tuner onto TestFlight and Google Play

Do this once. After that, every change on `main` reaches your testers by itself. You can do all of it from Linux and a browser.
Allow about an hour, plus the time Apple or Google take to approve a new account.

**What it costs** (checked December 26, 2026)

| | Price | |
|---|---|---|
| Apple Developer Program | 99 USD a year | One membership covers all your apps. If you already send another app to TestFlight, you have it. |
| Google Play Console | 25 USD once | Covers all your apps. |
| Building and photographing the apps on GitHub | Free | While the repository is public. |

Without paying either, you can still run the web app, install the Android app straight from a file, and look at the
pictures of both apps that GitHub takes.

**Never paste a key, password or certificate** into a chat, an issue or a file in this repository. They go in two places only:
your password manager, and GitHub's secrets page.

---

## Before you start: the app's name tag

Apple knows the app by `com.jsksell.opentuner.app`, Google Play by `com.jsksell.openpianotuner.app`. Neither can change once the first
build is uploaded, so check the spelling when you register it.

## Part 1: Apple

### 1. Membership

*Skip this if you already have one.* Go to [developer.apple.com/programs/enroll](https://developer.apple.com/programs/enroll/).
You need an Apple Account with two-factor sign-in, your legal name, and a card in that name.

### 2. Register the app

1. Open [Identifiers](https://developer.apple.com/account/resources/identifiers/list) and press **+**.
2. Choose **App IDs**, then **App**.
3. Description `Open Piano Tuner`, bundle ID **Explicit**, `com.jsksell.opentuner.app`. Leave every capability off. **Register**.
4. Open [App Store Connect](https://appstoreconnect.apple.com/apps), press **+**, then **New App**.
5. Platform iOS, name `Open Piano Tuner` (only the store shows it), bundle ID `com.jsksell.opentuner.app`,
   SKU `openpianotuner`, full access. **Create**.

### 3. A key that lets GitHub upload

*If another app of yours already has one and you still have its `.p8` file, use that and skip to step 4.*

1. In App Store Connect open **Users and Access**, then **Integrations**, then **App Store Connect API**, then **Team Keys**.
2. Press **+**, name it `GitHub`, access **App Manager**. **Generate**.
3. Write down the **Issuer ID** above the list and the **Key ID** in the row.
4. **Download** the `.p8` file. Apple lets you do that once. Keep it in your password manager.

### 4. A signing certificate

*One Apple Distribution certificate signs all your apps. If you still have the `.p12` file and its password from another app,
use them and skip to step 5.*

On your Linux machine, in a private folder outside any repository:

```sh
openssl req -new -newkey rsa:2048 -nodes -keyout distribution.key -out distribution.csr -subj "/CN=Open Piano Tuner"
```

1. Open [Certificates](https://developer.apple.com/account/resources/certificates/list), press **+**, choose **Apple Distribution**.
2. Upload `distribution.csr`, then **Download** the `.cer` file into the same folder.
3. Join the two into one file. It asks you to make up a password; keep it.

```sh
openssl x509 -inform der -in distribution.cer -out distribution.pem
openssl pkcs12 -export -legacy -inkey distribution.key -in distribution.pem -out distribution.p12
```

`-legacy` matters: a Mac can't read the newer format.

### 5. A profile that ties the certificate to the app

1. Open [Profiles](https://developer.apple.com/account/resources/profiles/list), press **+**.
2. Under Distribution choose **App Store Connect**, then `com.jsksell.opentuner.app`, then the certificate from step 4.
3. Name it `Open Piano Tuner`, **Generate**, **Download**.

It lasts a year. When it runs out, the Deliver run says so, and you repeat only this step.

### 6. Give them to GitHub

With the `gh` command signed in, in the folder with the files:

```sh
base64 -w0 distribution.p12          | gh secret set BUILD_CERTIFICATE_BASE64 -R elsell/OpenPianoTuner
base64 -w0 *.mobileprovision               | gh secret set BUILD_PROVISION_PROFILE_BASE64 -R elsell/OpenPianoTuner
base64 -w0 AuthKey_XXXXXXXXXX.p8     | gh secret set APP_STORE_CONNECT_API_KEY_BASE64 -R elsell/OpenPianoTuner
gh secret set P12_PASSWORD -R elsell/OpenPianoTuner                 # it asks; type the password from step 4
gh secret set APP_STORE_CONNECT_KEY_ID -R elsell/OpenPianoTuner     # it asks; the Key ID from step 3
gh secret set APP_STORE_CONNECT_ISSUER_ID -R elsell/OpenPianoTuner  # it asks; the Issuer ID from step 3
```

### 7. The first build

1. On GitHub open **Actions**, **Deliver**, **Run workflow**.
2. About 20 minutes later the build shows under **TestFlight** in App Store Connect. Apple processes it for a few minutes.
3. Press **+** next to **Internal Testing**, make a group with yourself in it, and leave automatic distribution on.
4. Install **TestFlight** from the App Store on your iPhone and iPad. Open Piano Tuner appears there, and so does every build after it.

People outside your team can join later through an external group. Apple reviews the first build for that.

## Part 2: Google

### 1. Account

Go to [play.google.com/console/signup](https://play.google.com/console/signup). A **personal** account is fine. Google asks for
your legal name, may ask for photo ID, and wants you to confirm that you have a real Android device.

Good to know: a personal account made after November 13, 2023 can use internal testing straight away, but before an app may go
public it needs a closed test with at least 12 people for 14 days in a row.

### 2. Create the app

In Play Console press **Create app**. Name `Open Piano Tuner`, package name `com.jsksell.openpianotuner.app`, type App, free. The
declarations on that page are yours to read and tick.

### 3. An upload key

This proves that an update comes from you. In your private folder; it asks you to make up a password:

```sh
keytool -genkeypair -storetype PKCS12 -keystore upload.p12 -alias upload -keyalg RSA -keysize 4096 -validity 10000 -dname "CN=Open Piano Tuner"
```

Keep `upload.p12` and its password. (`keytool` comes with Java.)

### 4. A robot account that lets GitHub upload

1. In [Google Cloud](https://console.cloud.google.com/projectcreate) create a project called `open-piano-tuner`. It's free and needs no card.
2. Open the [Google Play Android Developer API](https://console.cloud.google.com/apis/library/androidpublisher.googleapis.com)
   and press **Enable**.
3. Open [Service accounts](https://console.cloud.google.com/iam-admin/serviceaccounts), **Create service account**, name it
   `github`, and skip the optional steps.
4. Open it, **Keys**, **Add key**, **Create new key**, **JSON**. A file downloads. Treat it like a password.
5. In Play Console open **Users and permissions**, **Invite new users**, and paste the service account's email address. Under app
   permissions add Open Piano Tuner and allow **Release apps to testing tracks**.

### 5. Give them to GitHub

```sh
base64 -w0 upload.p12 | gh secret set ANDROID_UPLOAD_KEY_BASE64 -R elsell/OpenPianoTuner
gh secret set ANDROID_UPLOAD_KEY_PASSWORD -R elsell/OpenPianoTuner   # it asks
gh secret set GOOGLE_PLAY_SERVICE_ACCOUNT_JSON -R elsell/OpenPianoTuner < the-file-from-step-4.json
```

### 6. The first build

1. On GitHub open **Actions**, **Deliver**, **Run workflow**.
2. In Play Console open **Testing**, **Internal testing**. The build waits there as a draft. Add yourself under **Testers**, then
   start the rollout. If Google says that the first bundle has to be uploaded by hand, ask for the file and upload it on that page.
3. Open the link under **How testers join your test** on your Android device.

Builds after that go out by themselves.

## Part 3: Newer screens without a new version

Do this once, and most screens and all words can change on people's phones without a new version of the app ([screens.md](screens.md)). It
costs nothing and needs no account. In your private folder:

```sh
openssl genpkey -algorithm ed25519 -out screens.pem
gh secret set SCREENS_SIGNING_KEY -R elsell/OpenPianoTuner < screens.pem
```

Keep `screens.pem` in your password manager. Apps trust the key from the first version that is built after this. Before the app goes to
the public App Store, put the sentence from screens.md into the notes for App Review.

## If a key gets out

Revoke it first, then make a new one: Apple's in App Store Connect under Integrations, the certificate under Certificates, Google's
under the service account's Keys. A lost Android upload key can be replaced from Play Console. For `SCREENS_SIGNING_KEY`, repeat part 3 and send
out a new version.

---

Sources for the prices and rules: [Apple's enrollment page](https://developer.apple.com/help/account/membership/program-enrollment/),
[Play Console's sign-up page](https://support.google.com/googleplay/android-developer/answer/6112435?hl=en),
[Google's testing rules](https://support.google.com/googleplay/android-developer/answer/14151465?hl=en),
[GitHub's billing page](https://docs.github.com/en/billing/concepts/product-billing/github-actions).
