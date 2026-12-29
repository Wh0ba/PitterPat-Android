# PitterPat Android 0.4.4 verification

## Build
- Package `com.wh0ba.pitterpat_android`, versionCode 9, versionName 0.4.4. Minimum API 26; target API 35.
- Android SDK 35/build-tools 35.0.0 and JDK 21.0.13.1 built both APKs from the GitHub checkout. The unchanged Rust engine binaries for all four Android ABIs were reused from the verified 0.4.3 APK and compared byte-for-byte. Rust 1.101.0 rebuilt the host JNI library for simulation tests.
- Both APKs pass independent signature v2/v3, ZIP alignment, 16 KiB ELF alignment, manifest, permission, catalog and edition checks.
- Signing-certificate SHA-256: a6eabef09b2f743ddd141e6d28bd91998cd250a161ccd18f9c4d2ef471692271 (same as the supplied 0.4.3 APKs). Private credentials are excluded.

## Results
| Suite | Result |
| --- | --- |
| Standalone random roaming logic | Passed: random waypoints, duration, cancellation and double-tap recognition |
| Android 15 simulated framework | 16 passed |
| Android 16 simulated framework | 17 passed |
| Signed APK verification | Both editions passed |

The simulations verify that the passive body has FLAG_NOT_TOUCHABLE, a separate small head window receives touch input and follows native movement, a double-tap initiates roaming, a hold opens the picnic, the head can dismiss the picnic, hiding removes the input window, and returning to full-body touch restores normal flags. The new mode's saved toggle defaults to head-only. The existing legacy full-body gesture and feature regressions also pass. Android 12+ opacity limits are accounted for by keeping the body beneath the system limit and avoiding or reducing overlapping passive overlay opacity.

Real input routing to third-party apps on a physical handset has not yet been tested. Android can still suppress overlays on protected surfaces.

## Digests

```
1fc65539f9d91bd9c4e2d427eaaf5c6fe8b40a8d24962153bceb2297f4906877  PitterPat-0.4.4.apk
f626af1670769ff8e387c662a9d117ce34e750d1af031befe0b2196daf6a0133  PitterPat-0.4.4-Follow.apk
```
