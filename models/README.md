# Supplied 3D models

Third-party meshes the offline Blender pipeline in `tools/console_render/` renders into the app's sprites.
They are not loaded by the app at runtime.

| File | Sketchfab title | Used for | Licence |
| --- | --- | --- | --- |
| `snes_cart.glb` | Super Nintendo Cartridge | SNES cartridge sprites (`cart.py`) | to be confirmed by owner — private hobby repo, not redistributed |
| `nes_cart.glb` | Summer Island Battle Tactics NES Cart | NES cartridge sprites (`cart.py`) | to be confirmed by owner — private hobby repo, not redistributed |
| `psx_case.glb` | PS1 Case - Deathtrap Dungeon 1998 | PS1 jewel case proportions (`case.py`) | to be confirmed by owner — private hobby repo, not redistributed |

The textures baked into these files carry a placeholder label, a game's cover art and console wordmarks. The
renders paint all of that out, so none of it appears in the app.
