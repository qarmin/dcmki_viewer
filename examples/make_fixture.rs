//! Writes the fixture files: `cargo run --example make_fixture --features fixture -- <output directory>`.

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let out = std::env::args()
        .nth(1)
        .ok_or("usage: make_fixture <output directory>")?;
    dcmki_viewer::fixture::write_fixture(out.as_ref())
}
