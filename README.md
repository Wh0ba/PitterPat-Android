# PitterPat for Android 0.4.5

[Abdulwahab Fanar · Wh0ba](https://github.com/Wh0ba) · [Android repository](https://github.com/Wh0ba/PitterPat-Android)

## Original project and credits

**Original repository:** [RephlexZero/pitterpat](https://github.com/RephlexZero/pitterpat) by RephlexZero and contributors.

PitterPat for Android is an unofficial port of Pitterpat. The original project is the source of the Pitterpat name and the Rust pet engine and gait data used here. The Android integration and Android-specific features are maintained by Abdulwahab Fanar ([Wh0ba](https://github.com/Wh0ba)). The port is based on [upstream commit `cd3a80d`](https://github.com/RephlexZero/pitterpat/tree/cd3a80d5feecbf893aef629dfd109b03680def15), including Rust core 0.7.0.

GPL-3.0-only. See [LICENSE](LICENSE) and [upstream/LICENSE](upstream/LICENSE). The vendored glam crate includes its own license.

## Install on Android 8 or newer

Choose **one** standalone APK. Both include ARM64, ARMv7, x86 and x86-64. Both use com.wh0ba.pitterpat_android, version code 10, and the same signing identity as each other. This application ID replaces the old io.pitterpat ID; Android treats it as a separate application, so preferences are not migrated automatically. Stop or uninstall the old app if you no longer need it. Both supplied 0.4.5 editions use the same signing certificate as the supplied 0.4.3 and 0.4.4 builds and can update those in place, preserving settings. Installing one edition over the other replaces it.

| File | Touch following |
| --- | --- |
| PitterPat-0.4.5.apk | Recommended for direct installation. Follows touches in PitterPat and supports dragging over other apps. The Accessibility service is excluded. |
| PitterPat-0.4.5-Follow.apk | Adds optional Accessibility for following taps on controls in other apps. |

Save the APK to Downloads. Open it in Files and choose Install or Update. If prompted, allow that source to install apps only if you trust it. You can revoke the source permission afterwards. No installer permission within PitterPat is needed. Keep Play Protect enabled.

If Android says “Controlled by restricted setting” or “App was denied access” when you enable Display over other apps (or optional Accessibility), the APK has installed but Android is restricting the capability. If you trust the build, open Settings → Apps → PitterPat → App info → More (⋮) → Allow restricted settings, follow the device prompts, and then enable the overlay. This is a user-controlled permission and varies by device; the app cannot grant it to itself. See [Google’s restricted settings help](https://support.google.com/android/answer/12623953). Keep Play Protect enabled.

Google documents [additional checks on downloaded applications declaring Accessibility](https://developers.google.com/android/play-protect/warning-dev-guidance) in some markets. A generic installation error can have other causes. If installation fails, compare the downloaded size and SHA-256 digest with your release, check available storage, device administration and the installed package's signing identity. Rebuilding with a new key prevents an in-place update. The supplied 0.4.5 APKs retain the 0.4.3 and 0.4.4 signing identity; prebuilt 0.4.2 and older APKs cannot be updated in place. Uninstalling removes local preferences. If you independently signed the previous app with a key you own, build the source using that same key to preserve data.

For diagnosis only, reproduce the failure with Files and immediately inspect the installer messages locally on a connected computer with Android Platform Tools. This checks the failed attempt without installing a replacement. Share only the relevant error code and remove personal information.

    adb logcat -d -t 1000 | grep -iE 'com\.wh0ba\.pitterpat_android|INSTALL_FAILED|INSTALL_PARSE_FAILED|PackageInstaller'

## Play with your pet

1. Choose a pet and press Start overlay. Android asks for display over other apps. Allow notifications to keep Show, Hide and Stop available.
2. By default, only a small moving hitbox on the pet’s head accepts direct touches. The rest of the animated pet is a non-touchable overlay, so the app underneath can receive taps and swipes. The Look → Pet opacity slider sets 20–100% (default 100%). On Android 12 and newer, the actual tap-through overlay is limited to the device’s maximum obscuring opacity (normally 80%); the slider shows the effective value and the pet uses the highest safe opacity without an extra fade. Android 8–11 and ordinary full-body interaction can use 100% opacity. Double-tap the head to roam, hold it to show the picnic and house, or drag from it to move the pet. A single tap on the head is still consumed by PitterPat. Turn off Setup → Head-only touch (body tap-through) to restore the original full-body input. No additional permissions or Accessibility service are needed for the head hotspot. Some protected Android screens can still block overlays.
3. Double-tap the pet’s head to start wandering to randomly chosen places on the screen. Tap or hold it again to stop. Under Motion → Random roaming, you can turn the gesture off or choose a duration from 5 to 300 seconds (default 30). The pet chooses fresh destinations on arrival or if it gets stuck, follows its normal walking speed and stops at the timer. Hiding, locking, screen changes or shaking to trigger a reaction also stop roaming.
4. Hold the pet’s head without moving for at least 500 ms. Moving before that restarts the hold timer. Once revealed, the targets stay available while you drag to either of them. A picnic table opens on the upper left and a small house on the upper right. Release in place or drop the pet on the table for a four-bite meal. The pet stays there and cycles through rest animations. Tap the head to leave.
5. Drag or fling the pet toward the house to hide it. Tap the ongoing notification or its Show action to restore it. Setup → Keep controls notification visible is enabled by default and restores the notification after a swipe while the service is running. It does not restart a stopped service or override Android notification permission/channel settings. On Android 14 and newer, non-dismissible foreground notifications cannot be guaranteed; turn off the option to allow swiping it away. If notifications are disabled, open PitterPat and tap Resume. No top-corner touch targets are used.
6. Setup → Show on lock screen is off by default. When enabled, the pet is silent and passive while locked. The app requests no keyguard dismissal and stops drawing when the display is off. Some systems suppress overlays while locked. The notification includes a static gallery portrait of the species in its first coat. Android controls whether this is shown. The setting also permits public notification content.
7. In the Follow edition, read Setup → Set up following before enabling Accessibility. It allows screen content access. The service uses bounds of clicked controls, skips password, editable and invisible nodes, and does not record or send touches. It may miss swipes, blank areas and protected screens. Disable it in system Accessibility settings at any time.

- Choose pet opens a searchable gallery of 49 species. Look offers 193 coat choices across the species, seven accessories plus None, three outlines and a 48–240 dp scale setting. Screen space limits the effective size. Surprise me picks a random combination.
- The pig is excluded from the Android gallery and random selection. Older saved pig selections revert to the default ginger cat; all other species keep their existing IDs.
- Tricks lists the current animal's actions and a den demonstration. The 368 menu entries include moves shared across species. Physics, species gaits, flight, swimming, play, rest, and the voice synthesis come from the original core. The thumbnails are static. The preview and overlay run live simulations.
- Motion controls five follow speeds, nap delay, frame limit, sounds and 12 touch marker combinations. Frame rate is a ceiling. The Android renderer targets at least 30 fps during visible naps and stops when hidden. Rendering uses an internal resolution of 72–160 pixels per unit scaled for the display.
- Motion reactions use the accelerometer: a gentle shake wakes the pet, a double shake surprises it, stronger shaking can make it dizzy, and repeated shaking makes it tumble and recover. Optional gravity makes the pet move toward the low edge of a tilted phone. Reactions are enabled by default, gravity is off by default. Motion settings include sensitivity, cooldown, optional vibration and whether reactions are disabled while locked. A shake can interrupt a picnic.
- The overlay listens to the accelerometer only when the pet is visible and the screen is on; sensor values are processed locally, never recorded or transmitted. A device without an accelerometer retains normal overlay behavior.
- Look → Picnic and house sizes provides actual illustration previews and independent numeric sliders for the table (36–144 dp, default 76 dp) and house (28–112 dp, default 56 dp). Both defaults are about 30% smaller than 0.4.0. In head-only mode furniture is drawn on the same passive surface as the pet, avoiding stacked-window opacity and preserving visibility when dragging. Targets retain their aspect ratios and fit available space; tap/drop hitboxes and the seated picnic view use the same geometry.
- Setup → Islamic Adhkar (الأذكار) optionally displays one of سبحان الله, الحمدلله, or استغفر الله at random near the pet. The coat-colored speech bubble uses a complementary light/dark text color selected for readability and a tail aimed toward the rendered head. If there is no room above the head on the screen, it waits until another scheduled caption rather than appearing below. A live bubble preview and numeric slider let you choose 12–48 sp (default 22 sp). Choose three randomized frequency ranges (15–45 seconds, 30–90 seconds, or 1–3 minutes). The text is shown for about 3.5 seconds and never appears while locked, hidden, or off-screen. The caption is silent, uses Android Arabic shaping, and does not intercept touches. In head-only mode its window stays above the passive pet window to avoid combining obscuring opacity.
- Setup offers optional startup after reboot and experimental full-screen hiding on Android 11+. Full-screen detection uses the status bar insets Android reports to the overlay. It starts off because this signal varies by device.
## Platform differences

This is a single-pet app, as in the upstream desktop tray. The Android controls replace the tray and browser-based settings bridge. The native cursor designs briefly mark touch targets instead of replacing Android's system cursor. Hardware mouse and scroll input, touch capture across apps, full-screen detection and window placement depend on Android. The Windows OBS capture window, desktop updater, and desktop autostart mechanism do not run on Android. Setup provides a link to desktop releases and Android has a separate opt-in boot receiver. No automatic APK downloads. No network permission.

The manifest declares SYSTEM_ALERT_WINDOW, FOREGROUND_SERVICE, FOREGROUND_SERVICE_SPECIAL_USE, POST_NOTIFICATIONS, RECEIVE_BOOT_COMPLETED and VIBRATE (for optional reaction feedback). The optional Accessibility service is protected by BIND_ACCESSIBILITY_SERVICE. The boot receiver checks the user's preference and overlay access before starting. HONOR and other manufacturers can restrict background startup.

## Build

On x86_64 Linux install Bash, binutils, tar, zip, coreutils, JDK 21, Rust with the Android targets, Android SDK platform 35, build-tools 35.0.0 and NDK r28c (28.2.13676358). The tested Rust compiler is 1.101.0. The standalone build uses rustc, aapt2, javac, D8, zipalign and apksigner. No Gradle step is required.

    export ANDROID_HOME="$HOME/Android/Sdk"
    export ANDROID_NDK_HOME="$ANDROID_HOME/ndk/28.2.13676358"
    rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android i686-linux-android
    bash build.sh
    EDITION=follow SKIP_NATIVE=1 bash build.sh

Outputs are build/PitterPat.apk and build/PitterPat-Follow.apk. Use SKIP_NATIVE only after a successful native build and while native sources are unchanged. The build creates a development keystore at ~/.android/pitterpat-test.p12 if none exists. To sign with your own durable private key instead, set PITTERPAT_KEYSTORE to its path, PITTERPAT_KEY_ALIAS to its alias, and PITTERPAT_STORE_PASS and PITTERPAT_KEY_PASS to the passwords through your local environment or a secure CI secret store. Never commit these secrets. Builds with a different signing key cannot update the supplied APK in place. The native build checks the vendored glam archive against its upstream checksum. The optional thumbnail generator has its own README in catalog/.

## Checks

    bash native-build.sh check
    bash tests/test.sh
    bash api36/test.sh
    python3 tests/verify_apks.py

Run `bash tests/roam.sh` for the standalone waypoint/tap logic checks. Run the remaining checks after building the APK. Tests also need Python 3, curl and unzip. The first Android test runs download Robolectric, JUnit and Android simulation dependencies. The Rust checks exercise every species, coat, accessory and outline, all listed moves, voice samples, motion and hiding. The Java suites cover Android 15 and 16 with a host build of the JNI library. The API 36 suite parses both signed APKs. Both suites run the shared Java sources with support for the optional service. See native/README.md for the JNI contract. For device checks try tapping/swiping a button beneath the pet’s body, double-tapping the head, switching to full-body mode, feeding, tapping to leave, dropping and flinging to the house, notification recall, different animals, lock/unlock, rotation and an accessible button in a second app.


## Publishing your own builds

Keep private signing material outside the repository. The included build script creates a development key for local tests. For public distribution use your own durable private signing key and keep secure backups. Use the same release signer and increase versionCode on subsequent releases. The development key used for these prebuilt APKs is excluded.

The root directory is the Android project. The upstream directory is a pinned copy of the desktop engine project. No Android Studio project import or Gradle sync is required. The bundled SDK-independent code builds with the command-line tools above. Attach signed APKs separately to your GitHub release.
