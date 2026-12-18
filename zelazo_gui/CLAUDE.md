# dcmki_viewer_zelazo

The DICOM viewer on [zelazo](https://github.com/qarmin/zelazo), a port of the Slint viewer in the parent directory. It is NOT a member of any workspace: own `Cargo.lock`, `target/` and `justfile`. It uses the parent as a library (`dcmki_viewer`, `default-features = false`) for loading, tags and the directory list, and zelazo as a PATH dependency on `~/Projekty/Rust/zelazo`. Goal: the same look as the Slint viewer (compared pixel by pixel, `../docs/COMPARISON.md`) and a real-world exercise of zelazo, so every gap found goes to `../docs/EXTERNAL_DEPS.md`.

Everything (code, comments, docs, commits) is in English; the root `CLAUDE.md` rules apply.

## Where things are

- `src/lib.rs` the `Viewer` app, `msg.rs` messages, `update.rs` state changes and loading, `state.rs` document, directory and tag view state, `views/` one module per panel, `look/` theme (`dcmki.toml`), tokens, icons, small widgets, `keys.rs` node keys shared with the tests, `cli.rs` the command line (`PATH`, `--png`, `--screen`, `--stdio`).
- `tests/app.rs` harness tests over the fixture files (`dcmki_viewer::fixture`, feature `fixture`).

## How to work

- `just run PATH`, `just shot PATH --screen search` (picture into `tmp/screens`), `just lint-noformat` after each change, `just lint` before a commit, `just test`.
- From the repository root: `just compare` (screens of both viewers into data_storer), `just screens` (only these). Look at the PNG after every visual change.
- Architecture and decisions: `../docs/ARCHITECTURE.md`, `../docs/DECISIONS.md`; open work: `../docs/TODO.md`.
