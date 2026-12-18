# Comparison of the zelazo viewer with the Slint one

`just compare` renders the same fixture files (`just fixture`, three small DICOM files in `tmp/compare/fixture`) in both applications and sends the pictures to data_storer as two snapshots of the project `dcmki-viewer-screens` with one comparison page: the pixel difference and the screen keys `<group>/<screen>--dark`. The address is read from `DATA_STORER` (host:port), else `127.0.0.1:8787` and the docker gateway are tried; it is never written into the repository. `just screens` renders only the zelazo side, to look at it (`tmp/compare/zelazo`).

- `scripts/compare/slint_shots.sh` starts the Slint viewer on Xvfb (1700x1000, no window manager, so the script gives the window the keyboard focus) and clicks the toolbar by position, a fresh start per picture. The Slint toolbar is centred, so the positions of the buttons depend on the file name: the script is calibrated for the fixture files and must be adjusted when they change.
- `scripts/compare/zelazo_shots.sh` renders the same screens with `--png --screen NAME` (the CPU reference renderer, no window).
- `scripts/compare/upload.py` packs both sets and uploads them.

Screens: `empty`, `file` (single and multi frame), `directory` (the file list open), `about`, `tags/search` (query `patient`), `tags/hidden`.

## How to read it

The remaining difference is mostly text: the two toolkits use different fonts and rasterise differently, so every line of text differs by a few pixels. Anything above that is worth looking at. The last run had 7 screens with at most about 3 percent of differing pixels.

## Open differences

- The `ℹ` of the About button is a text glyph in the Slint viewer and is missing on systems whose font lacks it (Xvfb); the zelazo viewer draws an SVG icon.
- The About text names zelazo, not Slint, and its shortcut line says that the wheel scrolls and Ctrl + wheel zooms.
- The picture is smoothed in the Slint viewer and nearest-pixel scaled in the zelazo one (the video path of zelazo has its own switch, see `docs/EXTERNAL_DEPS.md`).
- Scroll bars, text fields and buttons are zelazo's own widgets in the colors of the Slint ones; their shapes and metrics differ in detail.
