//! The part of the viewer that has no user interface: loading and decoding DICOM files, the tag model and the
//! directory list. The Slint application (`src/main.rs`) and the zelazo one (`zelazo_gui/`) are built over it.

pub mod directory;
pub mod error;
#[cfg(feature = "fixture")]
pub mod fixture;
pub mod loader;
pub mod scan;
pub mod tags;
pub mod visual_field;
