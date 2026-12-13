# Architecture

One binary crate. The Slint UI (`ui/`, compiled by `build.rs`) is wired to the Rust side in `src/main.rs` through callbacks (`on_file_selected`, `on_frame_selected`, `on_filter_dir_files`, `on_export_tags`, `on_save_current_frame`, ...).

## Modules

- `src/main.rs` creates the window, sets up logging (`filter_log` drops noisy records) and registers the UI callbacks; it holds no decoding logic.
- `src/loader/` turns a path into a `FileData` (`types.rs`): decoded frames or a `LazyPixelDecoder`, the tag list (`TagEntry`), the SOP class name and an image summary. `dicom.rs` reads the object, `pixel.rs` decodes one frame with `imagia` (frame bytes from the object, gray frames windowed to 8 bits from Rescale, Window Center/Width and Photometric Interpretation), `pdf.rs` renders encapsulated PDFs page by page with `hayro`.
- `src/visual_field/` renders Ophthalmic Visual Field Static Perimetry objects to images. `data.rs` extracts the report model from the DICOM object, `panels.rs`, `patterns.rs`, `grayscale.rs`, `layout.rs` and `svg_helpers.rs` build one SVG, `render.rs` rasterises it with `resvg`.
- `src/tags.rs` filtering, collapsing, formatting and clipboard copy of the tag tree.
- `src/file_ops.rs` glue between UI and loader: loading a file into the window, the directory list (grouping by SOP class, filtering, sorting), saving frames and exporting tags.
- `src/error.rs` the single error type.

## Data flow

1. A file is opened from the command line, a dialog or the directory list. `loader::load` reads the DICOM object and looks at the SOP class and the content.
2. Three content kinds (`ContentKind`): pixel data (decoded into `DynamicImage` frames), an encapsulated PDF (one frame per page), a visual field report (one rendered image per report from `visual_field::render`).
3. Small files are decoded up front into `FileData::frames`. Large multi-frame files keep the undecoded object in a `LazyPixelDecoder` and decode exactly one frame at a time; only one decoded frame is alive, the caller drops the previous one.
4. Frames are converted to Slint images (`dynamic_image_to_slint`, small thumbnails for the frame strip) and handed to the window together with the tag list.
5. Opening a directory scans it recursively on a background thread (`file_ops::apply_directory_async`); `scan_single_file` reads only the SOP class and content kind (files without an extension are accepted when the `DICM` preamble is present), and entries reach the UI thread through an `mpsc` channel, so the list fills while the scan runs.
