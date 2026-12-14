# Labels

Add a .png to GBA, GBAV, GB, GBC, SNES, NES or PSX, named after the ROM.
Labels are the same on every device.

  Games/GBA/Metroid Fusion.gba  ->  Labels/GBA/Metroid Fusion.png
  Games/SNES/Example.sfc        ->  Labels/SNES/Example.png

  Cart              Shape    Size
  GBA               1.94:1   1280 x 661
  Game Boy          1.13:1   1024 x 901
  Game Boy Color    1.12:1   1024 x 901
  Super Nintendo    2.2:1    1280 x 580
  NES               1.4:1    1024 x 731
  PlayStation       1:1      1024 x 1024

Other sizes are scaled to fill the label and cropped from the centre. A PlayStation
label is printed on the disc, so only the round part of it shows.
SNES, NES and PlayStation labels are always your own files: slots does not
fetch art or make labels for them.
For the Game Boy family, Cart Studio makes these: https://studio.slot-cfw.fyi


# Shells

cart_shell.txt sets a cart's shell, one line per game:

  Metroid Fusion = auto 6a3fa0 solid

  Outline   auto, notched or rounded
  Colour    hex RGB
  Finish    solid, clear or glitter
