# External dependencies

Bugs, gaps, inconveniences and pitfalls in external dependencies and tools, each with the place of its workaround here. Nothing is reported automatically: the maintainer reports (style: the `gh-issue-style` skill), and after reporting the status changes to `reported - <link>`.

Statuses: `to report`, `to confirm`, `reported - <link>`, `fixed upstream` (the workaround goes when this project has moved to the release), `pitfall` (not a bug, behavior to know and work around).

## imagia 0.3.0

Report at: https://github.com/qarmin/imagia

| # | What | Where here (workaround) | Status |
|---|---|---|---|
| IM-1 | There is no call that turns a DICOM object and a frame number into a display-ready image. `dicom_rs::Adapter` only takes encapsulated syntaxes and writes native bytes, `dicom::decode_frame` needs a `FrameShape` the caller assembles from the tags (the helper that does it in `dicom_rs.rs` is private). A public `FrameShape` from a `PixelDataObject`, or a `display_frame(obj, index)` that also windows, would remove the whole module. | `src/loader/pixel.rs` | to report |
| IM-2 | `dicom::window::Display` is built by hand: Modality LUT and VOI LUT sequences are not read from the object, and only the first of several Window Center/Width pairs is available. Rescale and the first window are taken from the tags here. | `src/loader/pixel.rs` `display` | to report |
| IM-3 | `decode_frame` does not apply Palette Color (comes back as gray indices; `dicom::palette::Palette::apply` exists but the viewer does not read the palette tags yet). | not supported by the viewer now, see TODO | pitfall |
| IM-4 | No solid-colour constructor and no RGBA constructor taking ownership with a short name. `Image::save(path)` exists but needs a known extension, so `loader::save_png` still writes PNG whatever the user typed. | `visual_field/render.rs`, `loader/pdf.rs` | to report |

## zelazo (git dependency, see Cargo.lock for the commit)

Never reported upstream without asking the owner.

| # | What | Where here (workaround) | Status |
|---|---|---|---|
| ZE-2 | An application bitmap (a decoded DICOM frame, a thumbnail) can only be shown through the video hub: `Videos::publish` of an RGBA `VideoFrame` and `Element::video`. There is no `Element::image` for raw RGBA pixels, only for SVG assets. | `src/update.rs` `publish`, sources `frame` and `thumb-N` | to report |
| ZE-3 | `Style::pixelated()` on a video node works for the GPU renderers; the CPU renderer scales video by the switch `ZELAZO_CPU_VIDEO` for the whole process (documented in `zelazo-shell` options). | `src/views/picture.rs` sets `pixelated()` | pitfall |
| ZE-7 | `ViewCx::window_size` and `App::window_resized` are both there; the second returns an `Option<Msg>` and takes `&self`, the first only a tuple. Easy to take for the other (a compile error found it). | `src/views/mod.rs` reads `cx.window_size()` | pitfall |
| ZE-8 | `Task` returned by `update` is not run when the application is started in `run_app`: a task needed at startup (open the file given on the command line) must be sent in the `prepare` closure with `Harness::send`. Dropping the task leaves the application waiting for a message that never comes. | `src/cli.rs` | pitfall |
| ZE-9 | In a test every test of one binary runs in parallel, so a fixture written by each of them races; write it once (`OnceLock`). | `tests/app.rs` | pitfall |

## dicom-parser 0.10.1 (dicom-rs)

| # | What | Where here (workaround) | Status |
|---|---|---|---|
| DP-1 | A corrupt file (the fuzz corpus extensionless files in the dicom-rs repository) makes `StatefulDecoder::read_value_strs` reserve the declared length (up to 4 GB) with an infallible `reserve` and fill it, so `open_file` aborts the process on a memory limit or uses gigabytes per file (26 GB peak when scanning that repository on 24 threads, killed by the OOM service). The other readers use `try_reserve_exact` and return an error. Wish: `try_reserve` there and a cap by the bytes left in the source. | none, a scan of such a directory can exhaust the memory | to report |
