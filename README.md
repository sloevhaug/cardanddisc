# slots

slots is a frontend for the Anbernic RG SP, and for the other 3:2 handhelds slot runs on (RG 34XX, RG 34XXSP). You scroll a shelf of cartridges, press A, and the cart drops into a slot at the bottom of the screen and the game starts.

It is a fork of [slot](https://github.com/slot-cfw/slot) by the slot-cfw project, and nearly all of the code and the Game Boy art are theirs. slots is not affiliated with or endorsed by slot or its author. If you want the real thing, with releases, support and a community, go to upstream.

The name is different because upstream asks forks that add systems to use another one.

---

# What slots adds

slot plays Game Boy, Game Boy Color and Game Boy Advance. slots also plays:

- Super Nintendo, Nintendo Entertainment System and PlayStation, each on its own shelf.
- Console art along the bottom of the screen that changes with the shelf: a top-loading slot for SNES carts, a front loader for NES carts, a disc tray for PSX discs.
- Insert animations and sounds for each: the SNES cart slides into the top slot, the NES cart goes inside the console and seats with a click, the PSX disc drops on the spindle and the lid closes.
- Up and Down switch shelf, with the row of carts sliding off vertically and the next one sliding in. The letter jump moved to Previous Letter and Next Letter, which are L1 and R1 by default and can be rebound in Settings → Controls → Shelf.
- Original art for SNES carts, NES carts and PSX discs.

Everything else is slot as it was at the point of the fork, slot 1.17.0.

---

# Supported systems

| System | Folder | File types | Core | Core licence |
|---|---|---|---|---|
| Game Boy Advance | `Games/GBA` | `.gba` | mGBA, gpSP | MPL-2.0, GPL-2.0 |
| Game Boy Advance Video | `Games/GBAV` | `.gba` | mGBA, gpSP | MPL-2.0, GPL-2.0 |
| Game Boy Color | `Games/GBC` | `.gb`, `.gbc` | mGBA, Gambatte | MPL-2.0, GPL-2.0 |
| Game Boy | `Games/GB` | `.gb`, `.gbc` | mGBA, Gambatte | MPL-2.0, GPL-2.0 |
| Super Nintendo | `Games/SNES` | `.sfc`, `.smc` | Snes9x | Snes9x licence, non-commercial |
| Nintendo Entertainment System | `Games/NES` | `.nes` | FCEUmm | GPL-2.0 |
| PlayStation | `Games/PSX` | `.chd`, `.cue`, `.pbp`, `.m3u` | PCSX ReARMed | GPL-2.0 |

Snes9x is under its own licence, which allows personal, non-commercial use only. A build that includes it must not be sold or bundled into anything sold, so do not sell slots builds or devices loaded with them.

For PlayStation, point slots at the `.cue`, `.chd` or `.m3u`, not at the `.bin`.

---

# Where things go on the card

`slot --init-root <folder>` creates the tree. Replace `<DIR>` below with `GBA`, `GBAV`, `GBC`, `GB`, `SNES`, `NES` or `PSX`.

| What | Where |
|---|---|
| Games | `Games/<DIR>/` |
| Label art | `Labels/<DIR>/<same name as the game>.png` |
| Battery saves, PlayStation memory cards | `Saves/<DIR>/` |
| Save states | `States/<DIR>/`, made for you |
| BIOS files | `BIOS/` |
| Overlays | `Overlays/<DIR>.png` |
| Wallpapers | `Wallpapers/`, per-shelf ones named `<DIR>.png` |

PlayStation BIOS files (`scph5501.bin` and the like) go straight in `BIOS/`. They are optional: with none, PCSX ReARMed uses its built-in replacement, which runs most games but not all.

slots does not ship any BIOS, game or console image. Bring your own.

See the README.txt files in `Labels/`, `Overlays/` and `Wallpapers/` for sizes.

---

# Controls

On the shelf:

| Button | Does |
|---|---|
| Left / Right | Move along the shelf |
| Up / Down | Previous or next shelf |
| L1 / R1 | Previous or next letter |
| A | Insert the cart or disc and start the game |
| Hold A | Insert and start fresh, without loading the save state |
| Y | Favorite or unfavorite |
| X | Take the game off Recents |
| MENU | Settings |

L2 / R2 and START do what they do in slot (collections, GBA and GBAV, the GBA emulator choice). Every shelf key can be rebound in Settings → Controls.

In a game, hold MENU to save a state, eject, and return to the shelf. Tap MENU for the in-game menu. Double tap MENU for the save state switcher. These are slot's, unchanged.

---

# Known limitations

- Nothing in slots has been run on a real RG SP yet. Building and testing was done on Linux with software GL, so the device build, speed, sound, battery and the PlayStation core's speed are all unmeasured.
- No disc swapping: a multi-disc PlayStation game plays one disc at a time and `.m3u` is only a list, with no way to change discs in game.
- `.pbp` files and PAL games are untested.
- Fetching box art, the label studio and the emulator picker are not offered for the new systems. Labels are the PNGs you add yourself, and each system has the one core in the table.
- Fast forward and rewind are not available on PlayStation.
- Gamebit, the web page for managing the card, has not been updated for the new systems and has not been tried with them.
- The Android build is not set up for the new cores.

---

# Building

slots builds from this repository. You need Rust, [Task](https://taskfile.dev), and for the cores a C toolchain and curl. The device build also needs Docker.

| Task | Does |
|---|---|
| `task core` | Build mGBA, Snes9x, FCEUmm and PCSX ReARMed for this host from pinned sources, fetch gpSP and Gambatte, into `vendor/` |
| `task sdcard` | Make an empty content root at `./sdcard` |
| `task run` | Build the cores and the web page (needs Bun), then run slots on this machine against `./sdcard` |
| `task run:bare` | The same without a title bar, for screenshots |
| `task test` | Run the test suite |
| `task lint`, `task lint:device`, `task fmt:check` | Clippy and format checks |
| `task dist:device` | Build the SD card tree for an H700 device such as the RG SP into `./dist-device`, with the aarch64 cores, their source archives and `licenses/`. Needs Docker |
| `task deploy:device` | Build and push onto a device over adb |

`task --list` shows the rest. A missing core runs a test pattern instead of a game. The host core tasks fetch core sources from GitHub; gpSP and Gambatte come from the libretro buildbot.

---

# Licence

slots is GPL-3.0-or-later, the same as slot. See `LICENSE`.

The emulator cores are separate programs under their own licences, and their licence texts are in `licenses/`, and `task dist:device` copies them, with each core's source archive, into `System/licenses/` on the card.

---

# Credits and AI disclosure

slot is by Brandon T. Kowalski and the slot-cfw project, and its skeuomorphic Game Boy art is by [Markus](https://github.com/MarkusMaribu). The cores are mGBA, gpSP, Gambatte, Snes9x, FCEUmm and PCSX ReARMed, and the device runs on BaseOS by pvaibhav.

Upstream's frontend was written with Claude. The changes in this fork were also produced with Claude: the code for the new systems, the SVG art for the carts, discs and console bands, the sounds, and this documentation. Nothing has been tried on the hardware yet.

The images in `.github/resources` are upstream's and show a Game Boy-only slot.
