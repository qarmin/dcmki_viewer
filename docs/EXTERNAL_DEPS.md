# External dependencies

Bugs, gaps, inconveniences and pitfalls in external dependencies and tools, each with the place of its workaround here. Nothing is reported automatically: the maintainer reports (style: the `gh-issue-style` skill), and after reporting the status changes to `reported - <link>`.

Statuses: `to report`, `to confirm`, `reported - <link>`, `fixed upstream` (the workaround goes when this project has moved to the release), `pitfall` (not a bug, behavior to know and work around).

## imagia 0.2.0

Report at: https://github.com/qarmin/imagia

| # | What | Where here (workaround) | Status |
|---|---|---|---|
| IM-1 | There is no call that turns a DICOM object and a frame number into a display-ready image. `dicom_rs::Adapter` only takes encapsulated syntaxes and writes native bytes, `dicom::decode_frame` needs a `FrameShape` the caller assembles from the tags (the helper that does it in `dicom_rs.rs` is private). A public `FrameShape` from a `PixelDataObject`, or a `display_frame(obj, index)` that also windows, would remove the whole module. | `src/loader/pixel.rs` | to report |
| IM-2 | `dicom::window::Display` is built by hand: Modality LUT and VOI LUT sequences are not read from the object, and only the first of several Window Center/Width pairs is available. Rescale and the first window are taken from the tags here. | `src/loader/pixel.rs` `display` | to report |
| IM-3 | `decode_frame` refuses or mishandles what `dicom-pixeldata` handled: Planar Configuration 1 native frames (must be interleaved first), Palette Color (comes back as gray indices), big endian pixel data (refused). | `src/loader/pixel.rs` `interleave`; palette and big endian are not supported by the viewer now | to report |
| IM-4 | No convenience for the GUI/file edges: no `Image::save_png(path)` or `save(path)` by extension (needs `to_png` + `fs::write`), no solid-colour constructor (`Image::from_u8` with a repeated pixel), no RGBA constructor taking ownership with a short name. | `loader::save_png`, `file_ops::placeholder_image`, `visual_field/render.rs`, `loader/pdf.rs` | to report |
| IM-5 | `Filter` is only at `imagia::ops::Filter`, not at the crate root next to `Image` and `Decode`; found by a compile error. | `src/loader/mod.rs` | to report |

## zelazo (path dependency on `~/Projekty/Rust/zelazo`, commit 0c170e80)

Used by `zelazo_gui/`. Never reported upstream without asking the owner.

| # | What | Where here (workaround) | Status |
|---|---|---|---|
| ZE-1 | `virtual_list` takes rows of one height; the tag list (28 and 64 pixel rows) and the file list (26 and 36) have two. Wish: row heights given as a slice (prefix sums) or a function. | `zelazo_gui/src/look/windowed.rs` builds the visible rows between two spacers from `ViewCx::scroll` and `ViewCx::viewport` | to report |
| ZE-2 | An application bitmap (a decoded DICOM frame, a thumbnail) can only be shown through the video hub: `Videos::publish` of an RGBA `VideoFrame` and `Element::video`. There is no `Element::image` for raw RGBA pixels, only for SVG assets. | `zelazo_gui/src/update.rs` `publish`, sources `frame` and `thumb-N` | to report |
| ZE-3 | `Style::pixelated()` is documented for images and has no effect on a video node; the CPU renderer scales video by the switch `ZELAZO_CPU_VIDEO` for the whole process. The Slint viewer switches to pixels above 300 percent zoom. | `zelazo_gui/src/views/picture.rs` sets `pixelated()` anyway; no effect | to confirm |
| ZE-4 | `FileDialog` has no suggested file name for a save dialog (`dicom_tags.txt`, `frame.png`). | none, the user types the name | to report |
| ZE-5 | `Element::style(..)` replaces the whole style, so `line(..).style(Style::default().text_align(..))` silently drops the typography and the color the helper had set. Wish: a `style_with` that merges, or `text_align` as an `Element` method. | the text is centred by its parent's `align_items` instead | pitfall |
| ZE-6 | `zoom_view` zooms with Ctrl + wheel and scrolls with the plain wheel; the Slint viewer zooms with the plain wheel and keeps the point under the pointer. No switch for the wheel's meaning. | accepted difference, `docs/COMPARISON.md` | to report |
| ZE-7 | `ViewCx::window_size` and `App::window_resized` are both there; the second returns an `Option<Msg>` and takes `&self`, the first only a tuple. Easy to take for the other (a compile error found it). | `zelazo_gui/src/views/mod.rs` reads `cx.window_size()` | pitfall |
| ZE-8 | `Task` returned by `update` is not run when the application is started in `run_app`: a task needed at startup (open the file given on the command line) must be sent in the `prepare` closure with `Harness::send`. Dropping the task leaves the application waiting for a message that never comes. | `zelazo_gui/src/cli.rs` | pitfall |
| ZE-9 | In a test every test of one binary runs in parallel, so a fixture written by each of them races; write it once (`OnceLock`). | `zelazo_gui/tests/app.rs` | pitfall |

## Slint 1.19

| # | What | Where here (workaround) | Status |
|---|---|---|---|
| SL-1 | `ListView.viewport-y` and `viewport-height` are deprecated in favour of `content-y` and `content-height`. | `ui/components/right_panel.slint` | fixed here |
| SL-2 | Standard widgets follow the system color scheme, so a dark-only UI gets light buttons and fields on a light desktop (and under Xvfb). | `ui/main.slint` sets `Palette.color-scheme` | fixed here |
| SL-3 | `xdotool` typing needs the keyboard focus, which nothing gives to a window on Xvfb without a window manager (`PointerRoot`). | `scripts/compare/slint_shots.sh` calls `xdotool windowfocus` | pitfall |
