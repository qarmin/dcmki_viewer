# dcmki_viewer

Lightweight DICOM viewer for quickly previewing files: images, PDFs and DICOM tags, with a visual field (perimetry) view. Slint UI, no installer. `README.md` describes usage and the Windows file association.

## Where things are

- `src/main.rs` entry point, `src/loader/` DICOM loading and decoding, `src/visual_field/` visual field reports, `src/tags.rs` tag listing, `src/file_ops.rs` file operations, `src/error.rs` error types.
- `src/lib.rs` is the library without a UI (loader, tags, directory list); the Slint app is behind the feature `slint-ui`. `ui/` Slint sources, `build.rs` compiles them. `scripts/` helper scripts (Windows `.dcm` association, `compare/` the screen comparison).
- `zelazo_gui/` the viewer on zelazo, its own cargo workspace (see its `CLAUDE.md`); zelazo is a path dependency on `~/Projekty/Rust/zelazo`.
- `README.md` what it is, for whom, quick start.

## Docs

- `docs/DECISIONS.md` design decisions with the reason for each, non-goals and open questions; read before changing the design.
- `docs/TODO.md` what is missing, to fix or to verify, grouped by area; read when picking the next task and update it in the same commit as the work.
- `docs/ARCHITECTURE.md` modules, data flow and formats; read before touching more than one module.
- `docs/COMPARISON.md` how the zelazo viewer is compared with the Slint one in data_storer (`just compare`) and what still differs.
- `docs/EXTERNAL_DEPS.md` problems in external projects (imagia, zelazo, Slint), workarounds and their status; add an entry as soon as you hit one.

## Workflow

Global rules apply. The zelazo frontend has its own `justfile` (`just zelazo <recipe>` from the root). While editing run `just fix-noformat` and check only what the change touches; `just fix` and `just lint` before a commit. Lints come from `Cargo.toml` (suppress only with `#[expect(lint, reason = "...")]`).
