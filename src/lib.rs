//! The DICOM viewer: loading and decoding DICOM files, the tag model, the directory scan and a GUI on zelazo (the file
//! list, the picture with its frames, the tag list).

mod cli;
pub mod directory;
pub mod error;
#[cfg(feature = "fixture")]
pub mod fixture;
pub mod keys;
pub mod loader;
mod look;
mod msg;
pub mod scan;
mod state;
pub mod tags;
mod update;
mod views;
pub mod visual_field;

pub use cli::{USAGE, harness, run};
pub use msg::{CopyAction, ImageAction, Menu, Msg, Pick};
pub use state::{Directory, Document, FilterMode, LoadedFile, Scan, TagView};
use zelazo::{
    app::{App, Element, Task, ViewCx},
    video::Videos,
    widgets::ZoomState,
};

pub const VERSION: &str = env!("CARGO_PKG_VERSION");
pub const REPO_URL: &str = "https://github.com/qarmin/dcmki_viewer";
pub const AUTHOR: &str = "Rafal Mikrut (qarmin)";
pub const LICENSE: &str = "MIT";
pub const FILES_WIDTH: f32 = 280.0;
pub const TAGS_WIDTH: f32 = 420.0;
pub const MIN_FILES_WIDTH: f32 = 150.0;
pub const MIN_TAGS_WIDTH: f32 = 200.0;
/// The centre panel never gets narrower than this when a side panel is dragged wider.
pub const MIN_CENTER_WIDTH: f32 = 200.0;
pub const MAX_ZOOM: f32 = 40.0;
/// The window of the viewer.
pub const WINDOW: (u32, u32) = (1700, 1000);

pub struct Viewer {
    pub videos: Videos,
    pub doc: Option<Document>,
    pub frame: usize,
    pub picture: Option<(u32, u32)>,
    pub zoom: ZoomState,
    pub dir: Option<Directory>,
    pub show_files: bool,
    pub show_tags: bool,
    pub show_about: bool,
    pub files_width: f32,
    pub tags_width: f32,
    pub tag_view: TagView,
    pub menu: Option<Menu>,
    /// Numbers of the last scan and of the last file read: an answer with an older number is dropped.
    scan_counter: u64,
    load_counter: u64,
}

impl Viewer {
    pub fn new(videos: Videos) -> Self {
        Self {
            videos,
            doc: None,
            frame: 0,
            picture: None,
            zoom: ZoomState::default(),
            dir: None,
            show_files: false,
            show_tags: true,
            show_about: false,
            files_width: FILES_WIDTH,
            tags_width: TAGS_WIDTH,
            tag_view: TagView::default(),
            menu: None,
            scan_counter: 0,
            load_counter: 0,
        }
    }
}

impl App for Viewer {
    type Msg = Msg;

    fn update(&mut self, msg: Msg) -> Task<Msg> {
        self.apply(msg)
    }

    fn view(&self, cx: &ViewCx) -> Element<Msg> {
        views::root(self, cx)
    }
}
