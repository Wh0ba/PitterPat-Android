# PitterPat Android 0.4.3 verification

## Build
- Package `com.wh0ba.pitterpat_android`, versionCode 8, versionName 0.4.3. Minimum API 26; target API 35.
- Android SDK 35/build-tools 35.0.0 and JDK 21.0.13.1 built both APKs from current source. The unchanged Rust engine binaries for all four Android ABIs were reused directly from the verified 0.4.2 APK and compared byte-for-byte. Rust 1.101.0 rebuilt the host JNI library for tests.
- Both APKs pass independent signature v2/v3, ZIP alignment, 16 KiB ELF alignment, manifest, permission, catalog and edition checks.
- New signing-certificate SHA-256: a6eabef09b2f743ddd141e6d28bd91998cd250a161ccd18f9c4d2ef471692271. The previous signer was unavailable, so the prebuilt APKs cannot update earlier prebuilt releases in place. Private credentials are excluded.

## Results
| Suite | Result |
| --- | --- |
| Standalone random roaming | Passed: 100 randomly selected safe waypoints, configured deadline, stall recovery, cancellation, tiny viewport, double-tap timing/distance/reset |
| Native motion, JNI and catalog | 6 passed plus 49-species/193-coat/368-move sweep |
| Android 15 simulated framework | 14 passed on sequential rerun; first concurrent run had one stationary-hold exact 499 ms boundary test failure |
| Android 16 simulated framework | 15 passed |
| Signed APK verification | Both editions passed |

Both Android suites exercise real double-tap activation, native movement, automatic expiration, touch cancellation, disabled gesture, and a persisted duration slider, alongside the existing furniture, speech bubble, notification, lock-screen and motion tests. The Android 15 stationary-hold assertion passed on the sequential rerun. No physical handset test was performed.

## Digests

```
1bff96cff3fc30317f2b521e2d2ec622d9171edd8cde3850bb1215d252d373ee  PitterPat-0.4.3.apk
fa7ddc702597dd2c9a421f2bc57586a113caaae985b6a424b7bc6c9ae5aeb778  PitterPat-0.4.3-Follow.apk
```
