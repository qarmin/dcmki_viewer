# Architecture

A library with the part that has no user interface (`src/lib.rs`: `loader`, `tags`, `directory`, `visual_field`, `error`) and two frontends over it:

- the Slint application (`src/main.rs`, `src/file_ops.rs`, `src/slint_glue.rs`, `ui/`, compiled by `build.rs`), the binary `dcmki_viewer`, behind the default feature `slint-ui` (the library alone builds with `--no-default-features`, without Slint, rfd, arboard and the logger). It is wired to the Rust side through callbacks (`on_file_selected`, `on_frame_selected`, `on_filter_dir_files`, `on_export_tags`, `on_save_current_frame`, ...);
- the zelazo application (`zelazo_gui/`, see below), the binary `dcmki_viewer_zelazo`, its own cargo workspace.

`src/fixture.rs` (feature `fixture`) writes three small DICOM files (a three frame image, a single image, one in a subdirectory) for tests and for the screen comparison.

## Modules

- `src/main.rs` creates the window, sets up logging (`filter_log` drops noisy records) and registers the UI callbacks; it holds no decoding logic.
- `src/loader/` turns a path into a `FileData` (`types.rs`): decoded frames or a `LazyPixelDecoder`, the tag list (`TagEntry`), the SOP class name and an image summary. `dicom.rs` reads the object, `pixel.rs` decodes one frame with `imagia` (frame bytes from the object, gray frames windowed to 8 bits from Rescale, Window Center/Width and Photometric Interpretation), `pdf.rs` renders encapsulated PDFs page by page with `hayro`.
- `src/visual_field/` renders Ophthalmic Visual Field Static Perimetry objects to images. `data.rs` extracts the report model from the DICOM object, `panels.rs`, `patterns.rs`, `grayscale.rs`, `layout.rs` and `svg_helpers.rs` build one SVG, `render.rs` rasterises it with `resvg`.
- `src/tags.rs` the tag model (`TagItem`), filtering, collapsing and formatting of the tag tree; no clipboard, each frontend copies by itself.
- `src/scan.rs` the directory scan off the UI thread: the walk (`collect_paths`, progress and a stop flag) and then the classes of the files read on all cores (`scan_directory`), progress through a callback and to the log every two seconds, the result with counts and time (`ScanOutput`). Both frontends use it.
- `src/directory.rs` the directory list: filtering, sorting and the group header rows (`DirRow`).
- `src/file_ops.rs` (Slint only) glue between the window and the loader: loading a file into the window, the asynchronous directory scan; `src/slint_glue.rs` the conversions to Slint types and the clipboard.
- `src/error.rs` the single error type.

## Data flow

1. A file is opened from the command line, a dialog or the directory list. `loader::load` reads the DICOM object and looks at the SOP class and the content.
2. Three content kinds (`ContentKind`): pixel data (decoded into `DynamicImage` frames), an encapsulated PDF (one frame per page), a visual field report (one rendered image per report from `visual_field::render`).
3. Small files are decoded up front into `FileData::frames`. Large multi-frame files keep the undecoded object in a `LazyPixelDecoder` and decode exactly one frame at a time; only one decoded frame is alive, the caller drops the previous one.
4. Frames are converted to Slint images (`dynamic_image_to_slint`, small thumbnails for the frame strip) and handed to the window together with the tag list.
5. Opening a directory scans it recursively on a background thread (`file_ops::apply_directory_async`); `scan_single_file` reads only the SOP class and content kind (files without an extension are accepted when the `DICM` preamble is present), and entries reach the UI thread through an `mpsc` channel, so the list fills while the scan runs.

## The zelazo frontend (`zelazo_gui/`)

Own cargo workspace (own `Cargo.lock` and `target/`), depends on the library by path with `default-features = false` and on zelazo by path (`../../zelazo`, the local checkout). Elm style: `Viewer` (state, `lib.rs`), `Msg` (`msg.rs`), `update` (`update.rs`), `view` (`views/`: `toolbar`, `picture` with the frame strip, `tags`, `files`, `overlays` with the menus, About and the scan screen). `look/` holds the theme (`dcmki.toml`, the colors of the Slint files), tokens, icons (`assets/icons`, the same SVG files as `ui/icons`) and the small widgets; `look/windowed.rs` is a list of rows of different heights that builds only the visible ones.

- Pictures go through the video hub (`zelazo::video::Videos`): the current frame is the source `frame`, a thumbnail `thumb-N`, shown by `Element::video` inside `picture_box` and `zoom_view`.
- A directory is scanned by a `Task::stream` running `scan_directory` (progress `Msg::ScanProgress`, result `Msg::ScanDone`, `Msg::StopScan` and a scan number that drops stale answers); a file is read by a `Task::run` (`Msg::Loaded`), so no step blocks the window. The result is a sentence in the file panel (`Directory::note`: how many files were imported, how many without an image, that nothing was found, or that the scan was stopped). `Viewer::open_blocking` does the same synchronously for pictures and tests.
- `cli.rs` is the command line: `PATH`, `--png FILE --screen NAME`, `--stdio`, `--explore`, the window. `tests/app.rs` drives the app in the harness over the fixture files.
