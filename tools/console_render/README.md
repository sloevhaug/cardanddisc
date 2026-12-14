# Console renders

The SNES, NES and PS1 consoles on the shelf are offline Blender (Cycles, CPU) renders of 3D models,
composited by the 2D draw code in `crates/slot-ui/src/console_chrome.rs`. The renders are committed
(`assets/console_*.png`), so the app builds without Blender.

## Models and licences

All three consoles are built from primitives in Blender (`snes.py`, `nes.py`, `psx.py`) with real-world
millimetre proportions. No third-party console mesh ships in this repository and none carries a logo or wordmark.
The cartridges and the PS1 jewel case are different: they come from three models supplied by the owner and kept
in `models/` (see `models/README.md` for titles and licence status).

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
    python3 -I build.py snes nes psx snes_cart nes_cart psx_case [--quick]

This writes layers, masks and the fitted camera matrices to `.cache/` (ignored by git).

Pack the sprites, build the dock strips and regenerate the Rust table:

    python3 -I pack.py

This writes `assets/console_*.png` and `crates/slot-ui/src/console_art.rs`, and prints the texture memory.
`python3 -I pack.py carts` packs only the cartridge and case sprites (`assets/snes_cart*.png`, `assets/nes_cart*.png`,
`assets/snes_cart_label.png`, `assets/psx_case*.png`, `assets/console_psx_*.png`) into `crates/slot-ui/src/cart_art.rs`,
so the console layers need not be rendered again.

## How it fits together

- `common.py`: materials, lights, the camera (30 degree elevation, 110 mm lens) and the projection fit.
- `layers.py`: per-layer renders. A complete render gives colour, holdout renders give each layer's alpha.
- `snes.py`, `nes.py`, `psx.py`: the models. Moving parts take a parameter: `flap` (SNES dust flaps),
  `door_deg` and `tray` (NES), `lid_deg` (PS1).
- `build.py`: which layers and frames each console renders.
  - PS1: `body` (body and well), 16 `lid` frames. The case (tray, disc, cover) and the disc are drawn between them by the app.
  - NES: `body`, 3 `tray` frames, `shell`, 12 `door` frames. The cart is drawn between `body`/`tray` and `shell`/`door`.
  - SNES: `body`, 5 `flaps` frames, `front`. The cart is drawn between the flaps and `front`.
- `pack.py`: crops layers, packs frame sequences into vertical atlases, builds the 720x58 idle strip
  (themed dock plate plus the top of the console) and writes `console_art.rs`.

Media (cart faces, discs) are placed with the same camera: `build.py` fits a 3x4 projection matrix to
Blender's `world_to_camera_view` (reprojection error below 0.02 px, asserted) and `pack.py` emits it as
`CAMERA` in `console_art.rs`. The Rust code projects millimetre points (slot positions, spindle, cart
rectangles) through it, so no corner is hand-placed.

## Cartridges

`cart.py` renders the SNES and NES cartridge from `models/*.glb`. Each is a flat, front-on, orthographic view with a
soft studio light, so the app can paste the game's label over it as a plain rectangle.

- The label baked into the model's texture is painted out first: the SNES keeps its black PAL surround and loses
  the white panel, the text and the logos; the NES loses its label island and the strip of it on the top edge. The
  normal and roughness maps are flattened under the label too, so no relief of the old art survives.
- A probe render (the label texels in pure magenta, emission only) gives the label rectangle in sprite pixels.
  `pack.py` emits it, with the sprite size, as `CART_LABEL` and `CART_SIZE` in `cart_art.rs`; `cart.rs` takes its
  label constants from there.
- The gloss overlay (recess shadow, edge light, a faint glare) is drawn from the label rectangle in `pack.py`.
- The SNES is rendered 14 degrees from above (orthographic) so its raised shoulders, top notches and curved bottom are in the alpha silhouette and its top
  bevel reads. The label is the model's whole recessed panel (rounded corners in `assets/snes_cart_label.png`). The NES
  label is cropped 14 px below the top edge, where the model's label wraps over it.

## PS1 jewel case

`case.py` builds the case from `models/psx_case.glb`'s proportions (142 x 125 mm, ridged black spine strip, clear
cover with a blank insert) and renders, with a frontal perspective camera (`CAMERA` in `cart_art.rs::psx`):

- `psx_case.png` (+ `psx_case_gloss.png`): the closed case from the front. The shelf sprite; the app pastes the
  game's label art (or the handwritten title) over the insert rectangle `CASE_LABEL`.
- `console_psx_tray.png`: the open case without its cover (black tray with hub and ridges), drawn under the disc.
- `console_psx_case_back.png`: the cover seen from inside, drawn once it has swung past 90 degrees.

There are no cover frames: `console_chrome.rs` rotates the front sprite about the left hinge (`HINGE_Y`) in ten
perspective-correct column strips. The disc rests at `DISC_AT` in the tray and flies from there to the spindle.
`python3 -I build.py psx_case && python3 -I pack.py carts` regenerates all of it without re-rendering the consoles.
