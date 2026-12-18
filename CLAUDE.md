# dcmki_viewer

Lightweight DICOM viewer for quickly previewing files: images, PDFs and DICOM tags, with a visual field (perimetry) view. GUI on the zelazo framework, no installer. `README.md` describes usage and the Windows file association.

## Where things are

- `src/main.rs` entry point, `src/lib.rs` the crate root with the `Viewer` app. UI-free core: `src/loader/` DICOM loading and decoding, `src/visual_field/` visual field reports, `src/tags.rs`, `src/directory.rs`, `src/scan.rs` (directory scan off the UI thread), `src/error.rs`. UI: `src/msg.rs`, `src/state.rs`, `src/update.rs`, `src/views/`, `src/look/` (theme, icons), `src/cli.rs`, `src/keys.rs`. Icons in `assets/icons/`.
- zelazo is a path dependency on `~/Projekty/Rust/zelazo` (`../zelazo`); without that checkout the project does not build.
- `tests/app.rs` drives the app in the zelazo harness over the fixture files (`src/fixture.rs`, feature `fixture`).
- `scripts/` helper scripts (Windows `.dcm` association, `compare/screens.sh` screens of the app under Xvfb).

## Docs

- `docs/DECISIONS.md` design decisions with the reason for each, non-goals and open questions; read before changing the design.
- `docs/TODO.md` what is missing, to fix or to verify, grouped by area; read when picking the next task and update it in the same commit as the work.
- `docs/ARCHITECTURE.md` modules, data flow and formats; read before touching more than one module.
- `docs/EXTERNAL_DEPS.md` problems in external projects (imagia, zelazo), workarounds and their status; add an entry as soon as you hit one.

## Workflow

Global rules apply. `just run [path]` and `just runr [path]` start the viewer, with no path it opens an empty window. While editing run `just fix-noformat` and check only what the change touches; `just fix` and `just lint` before a commit. Lints come from `Cargo.toml` (suppress only with `#[expect(lint, reason = "...")]`).
