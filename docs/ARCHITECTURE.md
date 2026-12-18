# Architecture

A crate with a library part that has no user interface (`loader`, `tags`, `directory`, `scan`, `visual_field`, `error`) and the zelazo application over it (`Viewer` in `src/lib.rs`, binary `dcmki_viewer`).

`src/fixture.rs` (feature `fixture`) writes three small DICOM files (a three frame image, a single image, one in a subdirectory) for tests and for the screens.

## Modules

- `src/main.rs` sets up logging (`filter_log` drops noisy records) and calls `run`; it holds no logic.
- `src/loader/` turns a path into a `FileData` (`types.rs`): decoded frames or a `LazyPixelDecoder`, the tag list (`TagEntry`), the SOP class name and an image summary. `dicom.rs` reads the object, `pixel.rs` decodes one frame with `imagia` (frame bytes from the object, gray frames windowed to 8 bits from Rescale, Window Center/Width and Photometric Interpretation), `pdf.rs` renders encapsulated PDFs page by page with `hayro`.
- `src/visual_field/` renders Ophthalmic Visual Field Static Perimetry objects to images. `data.rs` extracts the report model from the DICOM object, `panels.rs`, `patterns.rs`, `grayscale.rs`, `layout.rs` and `svg_helpers.rs` build one SVG, `render.rs` rasterises it with `resvg`.
- `src/tags.rs` the tag model (`TagItem`), filtering, collapsing and formatting of the tag tree; no clipboard.
- `src/scan.rs` the directory scan off the UI thread: the walk (`collect_paths`, level by level on all cores with rayon, symlinks to directories not followed, progress and a stop flag) and then the classes of the files read on all cores (`scan_directory`), progress through a callback and to the log every two seconds, the result with counts and time (`ScanOutput`).
- `src/directory.rs` the directory list: filtering, sorting and the group header rows (`DirRow`).
- `src/error.rs` the single error type.

## Data flow

1. A file is opened from the command line, a dialog or the directory list. `loader::load` reads the DICOM object and looks at the SOP class and the content.
2. Three content kinds (`ContentKind`): pixel data (decoded into `DynamicImage` frames), an encapsulated PDF (one frame per page), a visual field report (one rendered image per report from `visual_field::render`).
3. Small files are decoded up front into `FileData::frames`. Large multi-frame files keep the undecoded object in a `LazyPixelDecoder` and decode exactly one frame at a time; only one decoded frame is alive, the caller drops the previous one.
4. Frames are published to the video hub (current frame and small thumbnails for the frame strip) and the tag list goes to the tag panel.
5. Opening a directory scans it on a background task (see below); files without an extension are accepted when the `DICM` preamble is present.

## The application

Zelazo by path (`../zelazo`, the local checkout). Elm style: `Viewer` (state, `lib.rs`), `Msg` (`msg.rs`), `update` (`update.rs`), `view` (`views/`: `toolbar`, `picture` with the frame strip, `tags`, `files`, `overlays` with the menus, About and the scan screen). `look/` holds the theme (`dcmki.toml`), tokens, icons (`assets/icons`) and the small widgets; `look/windowed.rs` is a list of rows of different heights that builds only the visible ones.

- Pictures go through the video hub (`zelazo::video::Videos`): the current frame is the source `frame`, a thumbnail `thumb-N`, shown by `Element::video` inside `picture_box` and `zoom_view`.
- A directory is scanned by a `Task::stream` running `scan_directory` (progress `Msg::ScanProgress`, result `Msg::ScanDone`, `Msg::StopScan` and a scan number that drops stale answers); a file is read by a `Task::run` (`Msg::Loaded`), so no step blocks the window. The result is a sentence in the file panel (`Directory::note`: how many files were imported, how many without an image, that nothing was found, or that the scan was stopped). `Viewer::open_blocking` does the same synchronously for pictures and tests.
- `cli.rs` is the command line: `PATH`, `--png FILE --screen NAME`, `--stdio`, `--explore`, the window. `tests/app.rs` drives the app in the harness over the fixture files.
