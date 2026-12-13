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
