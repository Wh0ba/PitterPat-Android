# Security

## Report a problem

Please [report it privately on GitHub](https://github.com/RephlexZero/pitterpat/security/advisories/new) rather than in a public issue. Say what you did, what happened and which system you use.

Only the [latest release](https://github.com/RephlexZero/pitterpat/releases/latest) gets fixes. Pitterpat offers it to you when it comes out.

## Check a download

Every release has a `SHA256SUMS` file. The install commands and the updater compare the download with it and stop if it differs. That catches a damaged file.

Releases after 0.2.0 also have a build attestation, signed when GitHub builds them. It shows that a file came from this repository's own workflow and from which commit. With the [GitHub CLI](https://cli.github.com):

```sh
gh attestation verify pitterpat-linux-x64.tar.gz --repo RephlexZero/pitterpat
```

The install commands do not check the attestation, because that needs the GitHub CLI. The programs have no Windows or Apple developer signature.

## What it does

**Online.** When it starts and once an hour, it asks GitHub which release is the newest. The request says only that it comes from `pitterpat`, though GitHub sees your network address, as any website does. "Check for updates" in the tray, or `pitterpat updates off`, stops it. When you agree to an update, it downloads exactly the version you agreed to, from GitHub and only over HTTPS. On Mac and Linux the install script that came with your version does that. On Windows the program does it itself: it compares the checksum, tries the new version, puts it in place of the old one and starts it. There are no accounts, no statistics and no crash reports.

**Mouse.** It reads where the pointer is, whether the main button is down and how far the wheel turns. On Wayland the button and the wheel come from the mouse devices in `/dev/input`, if your account may read them, and the kernel is asked to leave out everything else. None of it is saved or sent.

**Windows.** To hide from full screen, it looks at which windows cover a screen. It does not read their titles or contents and takes no pictures of the screen.

**Rights.** It runs as you and never asks for administrator rights.

**Starting with the computer.** It asks once, and does it only if you say yes. You can change it in the tray.

**Settings page.** "Settings…" in the tray opens the website in your browser. While that page is in use, Pitterpat listens on `127.0.0.1`, which other computers can't reach. It answers only requests that carry a random key made for that visit, and stops after half an hour without one. The website runs only its own files, contacts nothing but itself and that address, and won't show the settings inside another site's page.

**Other programs.** It runs `curl` to look for a new version and, on Windows, to fetch it. It updates with `tar` on Windows and your system's shell elsewhere, and uses your desktop's own tools to open a page, play a sound or change the cursor. On Windows it takes `curl` and `tar` from the system folder, so a file left in your downloads can't stand in for them.

## What it doesn't do

It never reads the keyboard, the clipboard, your documents or your browser.

## What it is made from

Every outside package comes from crates.io at an exact version with a checksum. New versions wait two weeks before they are suggested here, except security fixes. A scan looks for known problems on every push and once a week. The tools that build the website have fixed versions and checksums too, and the install scripts are published straight from this repository, by a job that runs none of those tools.

## What it can't protect you from

- **A bad package that nobody has noticed yet.** Some packages run code while the program is built, so one could change a download, and the attestation would still be valid.
- **A break-in at GitHub.** The checksum comes from the same place as the download, so someone who took over this repository could change both. The attestation shows which workflow built a file, but the updater doesn't check it.
- **Other people logged in to the same computer.** While the settings page opens, they may be able to see its key in the list of running programs. With it they could change your settings or start the official update, and nothing else.
- **Other programs that run as you.** On GNOME and KDE, one could take Pitterpat's place on the desktop's message bus and be told where the pointer is. Such a program can already do far more than that.

## What it writes

| System | Where | What |
|---|---|---|
| Windows | `%LOCALAPPDATA%\Programs\Pitterpat` | The program |
| | `%APPDATA%\pitterpat` | Settings |
| | Start menu, and `Path` for your account | A shortcut, and the program's folder |
| | `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` | Only if it starts with the computer |
| Mac | `~/Applications/Pitterpat.app`, `~/.local/bin/pitterpat` | The program, and a link to it |
| | `~/Library/Application Support/pitterpat` | Settings, and the update script |
| | `~/Library/LaunchAgents` | One file, only if it starts with the computer |
| Linux | `~/.local/bin/pitterpat` | The program |
| | `~/.config/pitterpat` | Settings, the update script, and on KDE the script that finds the pointer |
| | `~/.local/share/applications`, `~/.local/share/icons` | Its menu entry and icon, and a cursor theme if you choose one |
| | `~/.local/share/gnome-shell/extensions` | On GNOME, the extension that finds the pointer |
| | `~/.config/autostart` | One file, only if it starts with the computer |
| | `~/.config/environment.d` | On COSMIC, one file if you choose a cursor |

It also saves a 3D model where you tell it to, when you use `pitterpat stl`.

## Remove it

The uninstall commands in the [README](README.md#install) delete everything in that table and put your own cursor back. The script that KDE loads stops when you log out.
