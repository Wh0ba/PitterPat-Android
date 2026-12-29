---
summary: How the app learns where the pointer is, when it is clicked or held and when the wheel turns on each desktop, and which source wins when there are several
tags: app, wayland, x11, windows, macos
related: Hiding-From-Full-Screen.md
updated: 2026-12-27
---

# Finding the pointer

Every system implements `Stage` in `crates/app/src/stage.rs`; `pointer`, `clicked`, `held` and `scrolled` are the methods that matter here.

| System | Position | Click and hold |
|---|---|---|
| Windows | `GetCursorPos` | `GetAsyncKeyState`, left and right swapped if the user swapped them |
| macOS | `NSEvent::mouseLocation`, flipped so y grows downwards | `NSEvent::pressedMouseButtons` |
| X11 | `query_pointer` on the root window | the same reply |
| Wayland | see below | `mouse.rs` reads `/dev/input`, which works only if the user may read it |

Scrolling is counted in notches, positive when the page moves down.

| System | Scroll |
|---|---|
| Windows | Raw input for the mouse only, read once a frame with `GetRawInputBuffer`. The wait leaves raw input out, so a moving mouse never wakes the program |
| macOS | A global monitor for scroll events, which needs no permission. It follows natural scrolling; 40 points of a touchpad make a notch |
| X11 | XInput 2 raw presses of buttons 4 and 5, which touchpads and fine wheels also send, one per notch |
| Wayland | The wheel in `/dev/input`. The kernel is asked to send nothing but the left button and the wheel |

Windows, macOS and X11 listen to the wheel only while the animal can be seen: `show` starts it and `hide` stops it. A nap keeps it on, but reads it at the slow pace of a nap.

What can't be felt: touchpad scrolling and tapping on Wayland, because touchpads report fingers there and not a wheel; natural scrolling on Wayland, which happens after `/dev/input`; anything on GNOME except the button, which its extension reports; and the wheel over Wayland windows from the X11 stage.

`linux/mod.rs` picks Wayland when `WAYLAND_DISPLAY` is set and falls back to XWayland when the compositor offers no overlay layers, as GNOME doesn't. `PITTERPAT_BACKEND=x11` or `wayland` forces one.

On Wayland the first source with an answer wins:

1. Hyprland's own socket, asked for `cursorpos`.
2. `relay.rs`, a D-Bus service that `kwin.js` or `gnome.js` reports to. GNOME needs one logout before it loads its extension.
3. The pointer seen by `wayland.rs` itself: cursor capture sessions where the compositor has them.

The X11 stage also listens to the relay and prefers it, because XWayland only sees the pointer over X11 windows. GNOME's reports carry the size of its stage, which `x11.rs` uses to convert to X11 pixels.
