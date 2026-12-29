#!/bin/bash
set -e
cd "$(dirname "$0")"
[[ -s ../build/PitterPat.apk ]] || bash ../build.sh
[[ -s ../build/PitterPat-Follow.apk ]] || EDITION=follow bash ../build.sh
[[ -s ../native-out/host/libpitterpat.so ]] || bash ../native-build.sh host
mkdir -p lib
if [[ ! -f lib/ready ]]; then
 python3 fetch.py
 curl -fLsS https://repo.maven.apache.org/maven2/junit/junit/4.13.2/junit-4.13.2.jar -o lib/junit4.jar
 r=16-robolectric-13921718-i7
 curl -fLsS "https://repo.maven.apache.org/maven2/org/robolectric/android-all-instrumented/$r/android-all-instrumented-$r.jar" -o "android-all-instrumented-$r.jar"
 touch lib/ready
fi
export PATH="$PWD/../toolchain/java/bin:$PATH"
SDK="${ANDROID_HOME:-../toolchain}"
BT=$SDK/build-tools/35.0.0
PLATFORM=$SDK/platforms/android-35/android.jar
src=../app/src/main
mkdir -p classes/com/android/tools/test_config gen
if [[ -f $src/java/com/wh0ba/pitterpat_android/PetService.java ]]; then
 "$BT/aapt2" compile --dir "$src/res" -o res.zip
 "$BT/aapt2" link -I "$PLATFORM" --manifest "$src/AndroidManifest.xml" --java gen -A "$src/assets" -o base.apk res.zip
 printf 'android_resource_apk=%s/base.apk\nandroid_merged_manifest=%s/%s/AndroidManifest.xml\nandroid_custom_package=com.wh0ba.pitterpat_android\n' "$PWD" "$PWD" "$src" > classes/com/android/tools/test_config.properties
 javac -cp "$PLATFORM" -d classes $(find gen "$src/java" -name '*.java')
fi
javac -cp "$PLATFORM:lib/*:classes" -d classes Smoke.java UiCheck.java PackageCheck.java
java -Djava.library.path="$PWD/../native-out/host" -Drobolectric.offline=true -Drobolectric.dependency.dir=. -cp 'classes:lib/*:android-all-instrumented-16-robolectric-13921718-i7.jar' org.junit.runner.JUnitCore com.wh0ba.pitterpat_android.PackageCheck com.wh0ba.pitterpat_android.Smoke com.wh0ba.pitterpat_android.UiCheck
