//! Times a directory scan: `cargo run --release --example scan_dir -- DIR`.

#![expect(clippy::print_stderr, reason = "an example prints its result")]

use std::{path::PathBuf, sync::atomic::AtomicBool};

use dcmki_viewer::scan::scan_directory;

fn main() {
    let dir = std::env::args_os()
        .nth(1)
        .map_or_else(|| PathBuf::from("."), PathBuf::from);
    let output = scan_directory(&dir, &AtomicBool::new(false), &|_| {});
    eprintln!(
        "{} entries visited, {} read, {} viewable in {:.3}s",
        output.visited,
        output.entries.len(),
        output.viewable,
        output.elapsed.as_secs_f32()
    );
}
