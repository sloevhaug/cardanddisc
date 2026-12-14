# Console renders

The SNES, NES and PS1 consoles on the shelf are offline Blender (Cycles, CPU) renders of 3D models,
composited by the 2D draw code in `crates/slot-ui/src/console_chrome.rs`. The renders are committed
(`assets/console_*.png`), so the app builds without Blender.

## Models and licences

All three consoles are built from primitives in Blender (`snes.py`, `nes.py`, `psx.py`) with real-world
millimetre proportions. No third-party mesh ships in this repository and none carries a logo or wordmark.

| Console | Source | Licence |
| --- | --- | --- |
| SNES (PAL style) | built here, `snes.py` | same as the repository |
| NES-001 front loader | built here, `nes.py` | same as the repository |
| PS1 SCPH-100x | built here, `psx.py` | same as the repository |

Downloaded models were looked for first. `RetroXR/RetroXR` (commit d41cffb1c5edf858ea2467c1f54011059f819b16;
code GPL-3.0, assets under their own licence files) lists a CC-BY-4.0 "Nintendo Entertainment System" by
greenestbanana (`consoles/nes/nes_console.glb`) and a CC-BY-4.0 "Sony Playstation" by Rusty Hardy
(`consoles/playstation/ps1_console.glb`), both from Sketchfab. The `.glb` files are Git LFS objects and
could not be fetched from the build environment, so they are not used. No SNES model with a usable
licence was found. If they are fetched later, CC-BY requires crediting the authors above.

## Setup

    python3 -m pip install bpy numpy pillow

`bpy` needs Python 3.13 (Blender 5.3).

## Commands

Render the layers (about 20 minutes on CPU for all three at full quality; `--quick` for a 14-sample preview):

    cd tools/console_render
    python3 -I build.py snes nes psx [--quick]

This writes layers, masks and the fitted camera matrices to `.cache/` (ignored by git).

Pack the sprites, build the dock strips and regenerate the Rust table:

    python3 -I pack.py

This writes `assets/console_*.png` and `crates/slot-ui/src/console_art.rs`, and prints the texture memory.

## How it fits together

- `common.py`: materials, lights, the camera (30 degree elevation, 110 mm lens) and the projection fit.
- `layers.py`: per-layer renders. A complete render gives colour, holdout renders give each layer's alpha.
- `snes.py`, `nes.py`, `psx.py`: the models. Moving parts take a parameter: `flap` (SNES dust flaps),
  `door_deg` and `tray` (NES), `lid_deg` (PS1).
- `build.py`: which layers and frames each console renders.
  - PS1: `body` (body and well), 16 `lid` frames. The disc is drawn between them by the app.
  - NES: `body`, 3 `tray` frames, `shell`, 12 `door` frames. The cart is drawn between `body`/`tray` and `shell`/`door`.
  - SNES: `body`, 5 `flaps` frames, `front`. The cart is drawn between the flaps and `front`.
- `pack.py`: crops layers, packs frame sequences into vertical atlases, builds the 720x58 idle strip
  (themed dock plate plus the top of the console) and writes `console_art.rs`.

Media (cart faces, discs) are placed with the same camera: `build.py` fits a 3x4 projection matrix to
Blender's `world_to_camera_view` (reprojection error below 0.02 px, asserted) and `pack.py` emits it as
`CAMERA` in `console_art.rs`. The Rust code projects millimetre points (slot positions, spindle, cart
rectangles) through it, so no corner is hand-placed.
