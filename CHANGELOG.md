# Changelog

## 0.4.5 — Pet opacity
- Look → Pet opacity slider, 20–100% with a live preview and effective opacity readout.
- Head-only mode uses the maximum permitted opacity for tap-through instead of a fixed 72% fade. Android 12+ limits untrusted overlays to the device's maximum; older Android and full-body interaction allow full opacity.
- Picnic/house drop targets share the pet's passive surface in head-only mode, avoiding overlapping-window dimming.
- Same signing identity as 0.4.3 and 0.4.4, versionCode 10.

## 0.4.4 — Head-only hitbox
- The animated body is tap-through by default; a separate small transparent touch window follows the native projected head crown.
- Direct head taps, double-taps, stationary holds, drag/drop, picnic dismissal and home throws retain their existing gestures. Setup offers a switch back to whole-body interaction.
- Bounds and opacity are constrained for Android's overlay touch-security rules; head input is removed on hide, lock, fullscreen cover and service shutdown. No added permissions.
- Same application ID and signer as supplied 0.4.3 APKs; versionCode 9.

## 0.4.3 — Random roaming
- Double-tap the pet to explore the screen using freshly randomized waypoints and its native movement animations.
- Motion settings: double-tap roaming toggle and numeric 5–300 second duration slider (default 30 seconds).
- Tap or hold to interrupt; automatically stop at the deadline or when hidden, locked, or rebuilt. Shake reactions interrupt roaming; gravity and external follow targets do not compete with it.
- Same application ID, versionCode 8. The supplied APKs have a **new signing identity**; an earlier prebuilt APK cannot be upgraded in place.

## 0.4.2 — Stationary hold & coat-colored speech bubbles

- Reveal picnic/house only after holding the pet still for 500 ms; dragging before this restarts the timer. Revealed targets stay until release.
- Adhkar appears in a rounded, coat-colored speech bubble above the projected head, with a complementary high-contrast text color and directional tail.
- Keeps 0.4.1 size sliders and notification recall. Same application ID and signer, versionCode 7.

## 0.4.1 — Size controls & notification recall

- Smaller default picnic table (76 dp) and house (56 dp).
- Independent width sliders with live furniture previews and numeric labels, plus a 12–48 sp Adhkar slider with live Arabic preview.
- Optional automatic restoration of the existing pet-control notification after a swipe, enabled by default; respects Stop and Android notification permissions.
- Same application ID and signer as the Wh0ba 0.4.0 release, versionCode 6.

## 0.4.0 — Physics & Reactions

- Android application ID: `com.wh0ba.pitterpat_android` (new app identity).

- Adds accelerometer-driven gentle, double, strong and repeated shake reactions in the Rust engine.
- Adds optional gravity/tilt movement, adjustable sensitivity and reaction cooldown, optional vibration, and lock-screen reaction control.
- Reactions can interrupt meals in picnic mode; preserves house hiding and notification recall.
- Adds optional random Islamic Adhkar in outlined Arabic text with four sizes and three frequency ranges.
- Removes the pig from the Android pet selection.
- Preserves standard and optional Follow editions, Android 8+ support, and developer attribution.

**Installation:** The two supplied APKs use the same signer and the new application ID. Android recognizes the older io.pitterpat package as a separate app; stop or uninstall it before running the new overlay to avoid duplicate pets. Keep Play Protect enabled. The standard edition does not declare the optional Accessibility service.
