# Pitterpat

[![Tests](https://github.com/RephlexZero/pitterpat/actions/workflows/site.yml/badge.svg?branch=main)](https://github.com/RephlexZero/pitterpat/actions/workflows/site.yml) [![Code and dependency scan](https://github.com/RephlexZero/pitterpat/actions/workflows/scan.yml/badge.svg?branch=main)](https://github.com/RephlexZero/pitterpat/actions/workflows/scan.yml)

![Small pastel animals on a hill under the word Pitterpat](assets/card.png)

A small animal that trots after your cursor. It naps when you stop, plays when you wander off, hides when you watch something full screen, and lives in your tray. Free and open source, for Windows, Mac and Linux.

**[Try it in your browser](https://rephlexzero.github.io/pitterpat/)**

## Install

Windows, in PowerShell:

```powershell
irm https://rephlexzero.github.io/pitterpat/install.ps1 | iex
```

Mac and Linux, in a terminal:

```sh
curl -fsSL https://rephlexzero.github.io/pitterpat/install.sh | sh
```

Both need no administrator rights, check the download against its checksum, and put one small program in your own folder. You can also take a file from the [latest release](https://github.com/RephlexZero/pitterpat/releases/latest).

Pitterpat looks for a new version when it starts and once an hour. When there is one it asks, and one click installs it. "Check for updates" in the tray menu turns that off.

To remove it:

```sh
curl -fsSL https://rephlexzero.github.io/pitterpat/install.sh | sh -s uninstall
```

```powershell
$env:PITTERPAT_ACTION = 'uninstall'; irm https://rephlexzero.github.io/pitterpat/install.ps1 | iex
```

## Is it safe?

You don't have to take our word for it. All the source is here, and GitHub builds every download from it with [this workflow](.github/workflows/release.yml). Releases after 0.2.0 carry a signed record of that. To check a file you downloaded, use the [GitHub CLI](https://cli.github.com):

```sh
gh attestation verify pitterpat-windows-x64.zip --repo RephlexZero/pitterpat
```

It passes only if the file is exactly what GitHub built from this repository.

The programs are not code-signed, because the certificates cost money every year. Windows SmartScreen and macOS Gatekeeper may therefore warn about a file you downloaded with a browser. That warning means they don't know who made it, not that they found something.

If Microsoft Defender calls it a trojan, that may be a mistake: new programs without a signature are sometimes taken for one. Don't assume it, though. Leave Defender on, compare your file with `SHA256SUMS` on the release page, and [tell us](https://github.com/RephlexZero/pitterpat/issues) the exact name it gave. You can also ask [Microsoft to look at the file](https://www.microsoft.com/en-us/wdsi/filesubmission).

[SECURITY.md](SECURITY.md) lists what Pitterpat reads, writes and fetches, how to remove every trace of it, and how to report a problem privately.

## Use

**Settings…** in the tray menu opens the website connected to your Pitterpat, and what you change there shows on your desktop at once: animal, coat, accessory, size, outline, cursor, follow speed, nap delay, frame limit, sounds, updates and starting with the computer. The page talks straight to the app on your own computer and sends nothing to a server. Your browser may ask whether the page can reach apps on this device; choose Allow.

Most of it is in the tray menu too, along with tricks and pause. The same from a terminal:

```sh
pitterpat settings                    # open the settings page
pitterpat wear fox.arctic.scarf.120   # animal, coat, accessory, size
pitterpat cursor chevron.sky          # or dot.coral, or off
pitterpat list                        # everything it can wear
pitterpat pause
pitterpat updates off                 # never go online
pitterpat stl fox.stl                 # a 3D-printable model
pitterpat help
```

There are fifty animals: cat, shiba, fox, bunny, panda, capybara, axolotl, frog, duck, penguin, wolf, stoat, ferret, mouse, rat, hedgehog, birb, parrot, gecko, bearded dragon, tortoise, cow, pig, sheep, goat, horse, donkey, chicken, orangutan, monkey, bear, whale shark, shark, dolphin, orca, manta ray, manatee, seal, sea lion, sea otter, sea turtle, octopus, squid, jellyfish, seahorse, eel, clownfish, tang, goldfish and pufferfish. Each has its own coats, so the bear can be brown, black or polar, and does what its owners would hope for. Cats loaf, make biscuits and curl into a shrimp, wolves awoo, frogs puff up their throats, rabbits binky, shibas sploot, pigs wallow, goats faint, donkeys refuse to budge, orangutans shelter under a leaf, monkeys see no evil, bears scratch their backs, seals balance a ball, sea otters crack clams on their chests, pufferfish puff up, squid squirt ink and octopuses wear a shell as a hat. Birds fly to anywhere far away and walk the last bit; penguins get there on their bellies. Sea animals swim through the air as if it were water.

Stroke one with the cursor. Click and it paws at the spot, or click twice to play. Drag one and it dangles from the cursor until you let go. Scrolling pulls the floor from under it, and whirling the cursor round makes it dizzy enough to trip. Follow speed goes from a dawdle to instant, where it stays right beside the cursor.

When a window goes full screen the animal gets out of the way: foxes dig a burrow, ducks dive into a pond, penguins slip under the ice, horses leap into the hay, clownfish snuggle into an anemone and cats, of course, find a box. It comes back when the window does.

Everything is kept in `settings.conf`, which is reloaded as soon as you save it: `~/.config/pitterpat` on Linux, `~/Library/Application Support/pitterpat` on Mac, `%APPDATA%\pitterpat` on Windows.

## Film it with OBS

On Windows, OBS can record or stream the animal as a source of its own, with a transparent background:

1. Tick **OBS mode** in the tray menu or on the settings page, or run `pitterpat obs on`.
2. In OBS, add a **Window Capture** and choose `pitterpat.exe`.
3. Set its **Capture Method** to **Windows 10 (1903 and up)**. The automatic choice shows only black.
4. Put the source above your game.

In this mode the animal keeps going while something is full screen. It stays behind it, so you don't see it but your viewers do. It also has a button in the taskbar, because Windows lets OBS film only windows that have one.

## Where it works

| | Pet | Cursor styles |
|---|---|---|
| Windows 10 and 11 | yes | yes |
| macOS 11 and later | yes | no, macOS doesn't let apps change the cursor |
| GNOME | yes, after logging out and in once | yes |
| COSMIC | yes | after logging out and in |
| KDE, Hyprland, Sway | yes | yes |
| Xfce, Cinnamon, MATE | yes | yes |

Hiding from full-screen windows works on all of them. OBS mode is only for Windows.

Wayland hides the cursor from other programs. On GNOME, Pitterpat adds a small shell extension that tells it where the cursor is; on KDE it loads a KWin script. On other desktops it uses a transparent layer that passes clicks through.

Tested so far: COSMIC, GNOME and the Windows build under Wine. The Mac build and the other desktops compile but nobody has reported back yet, so [please do](https://github.com/RephlexZero/pitterpat/issues).

## How it moves

Each animal is a small physics simulation with the proportions and weight of the real one. It is told the order in which that animal puts its feet down at each pace, and has a few reflexes for balance. A neural network with 2,673 weights does the rest, 60 times a second. Evolution strategies trained it: try thousands of slightly different networks, keep the direction that moved more naturally, repeat 2,600 times. So the cat walks one foot at a time and trots on diagonal pairs, the rabbit pushes off with both hind legs and lands on its front ones, and the penguin waddles. Flying, belly-sliding and swimming are plain equations, not a network: sharks, eels and fish sweep their tails from side to side, dolphins and manatees beat theirs up and down, mantas, turtles and sea lions row with their fins, and octopuses, squid and jellyfish squeeze, shoot off and glide. The training runs on a CPU, in about two minutes an animal:

```sh
cargo run --release -p pitterpat-gym -- fox 2600
```

Naps, tricks and stretches are posed by hand and blended in with springs. Ears, tails and bellies hang from springs of their own, so they carry on when the animal stops.

The models are not meshes in files. Each is a few dozen rounded shapes in [`animals/`](crates/core/src/animals), melted together, skinned to 33 bones laid out like the real skeleton, with elbows, hocks, a spine and a jaw where they belong, and painted with soft gradients and an ink outline by a small software renderer. The app and the website share all of it.

It uses about 11 MB of memory on Linux and, on a Ryzen 5800X, up to 10% of one core while running or flying, 2% while napping and nothing while paused or hidden. It never reads your keyboard, and only goes online to ask GitHub for a newer version.

## Build

```sh
cargo run --release -p pitterpat
cd crates/web && trunk serve
```

[AGENTS.md](AGENTS.md) explains the layout and how to add an animal.

## Thanks

To Neko, who has chased cursors since the 1980s. The website's typeface is [Grandstander](https://github.com/Etcetera-Type-Co/Grandstander), under the [Open Font License](crates/web/fonts/OFL.txt).

## Licence

Copyright (C) 2026 RephlexZero. Pitterpat is free software under the [GNU General Public License, version 3](LICENSE): use it, change it and share it, but anyone who passes on a version must pass on its source under the same licence. It comes with no warranty.

Versions up to 0.3.0 were published under the MIT licence, and copies of those keep it.
