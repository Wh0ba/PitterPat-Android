# PitterPat Android 0.4.5 verification

## Build
- Package `com.wh0ba.pitterpat_android`, versionCode 10, versionName 0.4.5. Minimum API 26; target API 35.
- Android SDK 35/build-tools 35.0.0 and JDK 21.0.13.1 built both APKs from the GitHub checkout. All four native libraries are byte-identical to the 0.4.4 release; the host JNI library was rebuilt for the preceding simulation run from unchanged native source.
- Both APKs pass independent signature v2/v3, ZIP alignment, 16 KiB ELF alignment, manifest, permission, catalog and edition checks.
- Signing-certificate SHA-256: a6eabef09b2f743ddd141e6d28bd91998cd250a161ccd18f9c4d2ef471692271 (same as supplied 0.4.3 and 0.4.4 APKs). Private credentials are excluded.

## Results
| Suite | Result |
| --- | --- |
| Standalone random roaming logic | Passed |
| Android 15 simulated framework | 17 passed |
| Android 16 simulated framework | 18 passed |
| Signed APK verification | Both editions passed |

The new simulations verify the persisted opacity slider, maximum-safe body opacity with head-only touch, immediate lower opacity changes, full opacity in full-body mode, and unified drop-target rendering without dimming or separate overlapping windows. Existing native movement, direct head gestures, full-body interaction, speech, notification and motion regressions passed.

Android 12+ imposes a maximum obscuring opacity for untrusted application overlays. The requested value is capped only in passive touch-through modes, and the effective opacity is shown in the UI. Real third-party app input routing on a physical phone remains untested.

## Digests

```
52a68dbdaee15c434f0c31cc4c21182c7430b50897d9cb407a25ee1b8e385e8d  PitterPat-0.4.5.apk
70aa091db27c816871c09fa8679c9dd85babe22efcb6506ee1f05e275af8ca00  PitterPat-0.4.5-Follow.apk
```
