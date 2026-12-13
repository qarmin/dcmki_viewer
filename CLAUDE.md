# dcmki_viewer

Lightweight DICOM viewer for quickly previewing files: images, PDFs and DICOM tags, with a visual field (perimetry) view. Slint UI, no installer. `README.md` describes usage and the Windows file association.

## Where things are

- `src/main.rs` entry point, `src/loader/` DICOM loading and decoding, `src/visual_field/` visual field reports, `src/tags.rs` tag listing, `src/file_ops.rs` file operations, `src/error.rs` error types.
- `ui/` Slint sources, `build.rs` compiles them. `scripts/` helper scripts (Windows `.dcm` association).
- `README.md` what it is, for whom, quick start.

## Docs

- `docs/DECISIONS.md` design decisions with the reason for each, non-goals and open questions; read before changing the design.
- `docs/TODO.md` what is missing, to fix or to verify, grouped by area; read when picking the next task and update it in the same commit as the work.
- `docs/ARCHITECTURE.md` modules, data flow and formats; read before touching more than one module.
- `docs/EXTERNAL_DEPS.md` problems in external projects, workarounds and their status; add an entry as soon as you hit one.

## Rules

- Talk to the user in Polish, times in Europe/Warsaw. Everything in the repository (code, comments, docs, commit messages, scripts) is in English.
- After each change run `just fix-noformat` (clippy autofix without formatting) and check only what the change touches; `just fix` (with formatting) and `just lint` before a commit. Full test suites only when asked. Long recipes record their duration in `tmp/logs/timings.tsv` through `scripts/timed.sh`.
- Lints come from `Cargo.toml` (`pedantic` and `nursery` groups plus selected restriction lints), formatting from `.rustfmt.toml` (`cargo +nightly fmt`). `unwrap` only in tests; suppress a lint only with `#[expect(lint, reason = "...")]`.
- Always the newest dependencies (`cargo add`, `just upgrade`). Logs go to stderr, stdout is for program output.
- Plain hyphen `-` only, never em or en dashes. Comments only for a non-obvious why. No hard-wrapped prose. Files up to ~500 lines.
- `tmp/` is ignored scratch space (scripts, logs, results); everything worth keeping goes to `docs/`. Commit locally after each finished unit of work, never push without being asked.
