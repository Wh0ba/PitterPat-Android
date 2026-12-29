#!/usr/bin/env bash
# Standalone APK build. Requires Bash, zip, JDK 17+ and Android SDK 35.
set -euo pipefail
cd "$(dirname "$0")"
SDK="${ANDROID_HOME:-${ANDROID_SDK_ROOT:-$PWD/toolchain}}"
BT="$SDK/build-tools/${BUILD_TOOLS_VERSION:-35.0.0}"
PLATFORM="$SDK/platforms/android-35/android.jar"
if [[ -x "$PWD/toolchain/java/bin/javac" ]]; then
  export JAVA_HOME="$PWD/toolchain/java"
  export PATH="$JAVA_HOME/bin:$PATH"
fi
if [[ ! -f "$PLATFORM" || ! -x "$BT/aapt2" ]]; then
  echo "Set ANDROID_HOME to the SDK with platforms;android-35 and build-tools;35.0.0 installed." >&2
  exit 1
fi
if [[ "${SKIP_NATIVE:-0}" != 1 ]]; then bash native-build.sh; fi
test -s native-out/lib/arm64-v8a/libpitterpat.so
src=app/src/main
mkdir -p build
tmp="$(mktemp -d "$PWD/build/apk.XXXXXXXX")"
trap 'rm -rf "$tmp"' EXIT
mkdir "$tmp"/{gen,classes,dex}
edition="${EDITION:-standard}"
cp "$src/AndroidManifest.xml" "$tmp/AndroidManifest.xml"
cp -r "$src/res" "$tmp/res"
cp -r "$src/java" "$tmp/java"
case "$edition" in
  standard)
    output=PitterPat.apk
    sed -i '/<service android:name=".FollowService"/,/<\/service>/d' "$tmp/AndroidManifest.xml"
    rm "$tmp/java/com/wh0ba/pitterpat_android/FollowService.java" "$tmp/res/xml/follow.xml"
    sed -i '/name="description"/d' "$tmp/res/values/strings.xml"
    ;;
  follow) output=PitterPat-Follow.apk ;;
  *) echo 'Choose standard or follow for EDITION' >&2; exit 2 ;;
esac
"$BT/aapt2" compile --dir "$tmp/res" -o "$tmp/res.zip"
"$BT/aapt2" link -I "$PLATFORM" --manifest "$tmp/AndroidManifest.xml" \
  --min-sdk-version 26 --target-sdk-version 35 --java "$tmp/gen" \
  -A "$src/assets" -o "$tmp/base.apk" "$tmp/res.zip"
find "$tmp/java" "$tmp/gen" -type f -name '*.java' -print0 |
  xargs -0 javac -encoding UTF-8 -source 8 -target 8 -Xlint:-options \
    -bootclasspath "$PLATFORM:$BT/core-lambda-stubs.jar" -d "$tmp/classes"
jar cf "$tmp/app.jar" -C "$tmp/classes" .
"$BT/d8" --release --min-api 26 --lib "$PLATFORM" --output "$tmp/dex" "$tmp/app.jar"
(cd "$tmp/dex" && zip -q -9 ../base.apk classes*.dex)
(cd native-out && zip -q -9 "$tmp/base.apk" lib/*/libpitterpat.so)
"$BT/zipalign" -P 16 -f 4 "$tmp/base.apk" "$tmp/aligned.apk"

# Use the same private signer for every update. Never commit the keystore or passwords.
# Default is a local development identity; set these environment variables for a release key.
key="${PITTERPAT_KEYSTORE:-$HOME/.android/pitterpat-test.p12}"
alias="${PITTERPAT_KEY_ALIAS:-pitterpat}"
export PITTERPAT_STORE_PASS="${PITTERPAT_STORE_PASS:-android}"
export PITTERPAT_KEY_PASS="${PITTERPAT_KEY_PASS:-$PITTERPAT_STORE_PASS}"
if [[ ! -f "$key" ]]; then
  if [[ -n "${PITTERPAT_KEYSTORE:-}" ]]; then
    echo "The specified signing keystore does not exist: $key" >&2
    exit 1
  fi
  (umask 077
   mkdir -p "$(dirname "$key")"
   keytool -genkeypair -keystore "$key" -alias "$alias" -storetype PKCS12 \
    -keyalg RSA -keysize 3072 -validity 10000 -dname 'CN=PitterPat Local Test' \
    -storepass:env PITTERPAT_STORE_PASS -keypass:env PITTERPAT_KEY_PASS)
fi
"$BT/apksigner" sign --ks "$key" --ks-pass env:PITTERPAT_STORE_PASS --ks-key-alias "$alias" \
  --key-pass env:PITTERPAT_KEY_PASS --out "$tmp/PitterPat.apk" "$tmp/aligned.apk"
"$BT/apksigner" verify --verbose --print-certs "$tmp/PitterPat.apk"
"$BT/zipalign" -P 16 -c 4 "$tmp/PitterPat.apk"
mv "$tmp/PitterPat.apk" "build/$output"
echo "Built build/$output"
