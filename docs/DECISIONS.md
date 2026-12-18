# Decisions

## Goals

- Lightweight and portable: a single binary with no installer, for quick previews of DICOM files without costly software.
- Opens images, PDFs and the tag list of one file; the visual field (perimetry) reports get a dedicated view.

## Technology

- `dicom` and `dicom-dictionary-std` read the objects; pixel data is decoded by `imagia` (no `dicom-pixeldata`, no `image`) with only the needed codecs enabled: keeps the binary small and covers more transfer syntaxes (JPEG-LS, JPEG 2000, HTJ2K). Not handled since the switch: Palette Color, big endian pixel data, Modality and VOI LUT sequences (the window falls back to the frame's own range). Why: size matters more than rare codecs.
- PDFs are rendered by `hayro`, SVG by `resvg`: both are pure Rust, so there is no system library to install.
- GUI on zelazo, with the file dialogs through the XDG portal (`file-portal`): no GTK dependency.
- Errors are modelled with `thiserror` in `src/error.rs`; file errors carry the path.

## Windows integration

- The `.dcm` association is written per user by a script (`scripts/windows/`), never machine wide: no administrator rights needed.
- Files without an extension (common in PACS exports) are handled through a context-menu entry rather than guessed by name.

## GUI

- zelazo is a path dependency on `~/Projekty/Rust/zelazo`, as in `onvif_manager` and `cedinia_zelazo`. Why: the viewer finds gaps in zelazo and needs fixes at once; it moves to the git dependency when the project is released.
- The loader, the tag model, the directory list and the scan stay free of any UI type (`src/lib.rs` modules). Why: they are testable without a window.
- The app starts with an empty window when no path is given. Why: the viewer is also launched from a shortcut or a file manager without arguments.
