# Decisions

## Goals

- Lightweight and portable: a single binary with no installer, for quick previews of DICOM files without costly software.
- Opens images, PDFs and the tag list of one file; the visual field (perimetry) reports get a dedicated view.

## Technology

- Slint with the `winit` backend and both `femtovg` and software renderers: the viewer has to start on machines without a usable GPU. Why: the target users are clinicians on arbitrary workstations.
- `dicom` and `dicom-dictionary-std` read the objects; pixel data is decoded by `imagia` (no `dicom-pixeldata`, no `image`) with only the needed codecs enabled: keeps the binary small and covers more transfer syntaxes (JPEG-LS, JPEG 2000, HTJ2K). Not handled since the switch: Palette Color, big endian pixel data, Modality and VOI LUT sequences (the window falls back to the frame's own range). Why: size matters more than rare codecs.
- PDFs are rendered by `hayro`, SVG by `resvg`: both are pure Rust, so there is no system library to install.
- `rfd` uses the XDG portal on Linux instead of GTK: no GTK dependency.
- Errors are modelled with `thiserror` in `src/error.rs`; file errors carry the path.

## Windows integration

- The `.dcm` association is written per user by a script (`scripts/windows/`), never machine wide: no administrator rights needed.
- Files without an extension (common in PACS exports) are handled through a context-menu entry rather than guessed by name.

## Frontends

- The loader, the tag model and the directory list are a library without a user interface (`src/lib.rs`), and Slint is behind the feature `slint-ui`. Why: a second frontend (zelazo) needs the same decoding and the same tag logic, and must not pull Slint in.
- `zelazo_gui/` is its own cargo workspace, not a member of a workspace of the root: the root package stays a single crate with the Slint build untouched, and the zelazo crate has its own lock file and target directory. Why: zelazo is a path dependency on a moving local checkout, and its build must not disturb the shipping binary.
- zelazo is a path dependency on `~/Projekty/Rust/zelazo`, as in `onvif_manager` and `cedinia_zelazo`. Why: the port finds gaps in zelazo and needs fixes at once; it moves to the git dependency when the project is released.
- The zelazo frontend copies the look of the Slint one (same tokens, same sizes, same panels) so that the two can be compared pixel by pixel (`docs/COMPARISON.md`); where zelazo cannot do the same, the difference is listed there and in `docs/EXTERNAL_DEPS.md`.
- The whole Slint UI is dark, so it sets `Palette.color-scheme` to dark: the standard widgets (buttons, search field) would otherwise follow a light system scheme.
- Open: TODO decision - once the zelazo frontend is at parity, either replace the Slint one or ship both (the Slint one starts without a GPU on any workstation, which is the reason for it today).
