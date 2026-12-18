//! The keys of the nodes that tests and the control protocol name.

pub const ROOT: &str = "root";
pub const TOOLBAR: &str = "toolbar";
pub const TOGGLE_FILES: &str = "toggle-files";
pub const OPEN_FILE: &str = "open-file";
pub const OPEN_FOLDER: &str = "open-folder";
pub const FILE_NAME: &str = "file-name";
pub const SOP_CLASS: &str = "sop-class";
pub const ABOUT: &str = "about";
pub const TOGGLE_TAGS: &str = "toggle-tags";
pub const IMAGE_AREA: &str = "image-area";
pub const ZOOM: &str = "zoom";
pub const PICTURE: &str = "picture";
pub const PICTURE_VIDEO: &str = "picture-video";
pub const NO_IMAGE: &str = "no-image";
pub const ZOOM_BADGE: &str = "zoom-badge";
pub const SIZE_BADGE: &str = "size-badge";
pub const FRAMES: &str = "frames";
pub const FILES_PANEL: &str = "files-panel";
pub const FILES_HANDLE: &str = "files-handle";
pub const FILES_LIST: &str = "files-list";
pub const FILES_PATH: &str = "files-path";
pub const FILES_FILTER: &str = "files-filter";
pub const FILES_ONLY_VISIBLE: &str = "files-only-visible";
pub const FILES_CURRENT: &str = "files-current";
pub const TAGS_PANEL: &str = "tags-panel";
pub const TAGS_HANDLE: &str = "tags-handle";
pub const TAGS_LIST: &str = "tags-list";
pub const TAGS_SEARCH: &str = "tags-search";
pub const TAGS_MODE: &str = "tags-mode";
pub const TAGS_EXPORT: &str = "tags-export";
pub const TAGS_COLLAPSE: &str = "tags-collapse";
pub const TAGS_EXPAND: &str = "tags-expand";
pub const MENU: &str = "menu";
pub const ABOUT_DIALOG: &str = "about-dialog";
pub const ABOUT_CLOSE: &str = "about-close";
pub const ABOUT_REPO: &str = "about-repo";
pub const LOADING: &str = "loading";
pub const LOADING_CANCEL: &str = "loading-cancel";
pub const FILES_NOTE: &str = "files-note";

/// The source name of the picture shown in the viewer.
pub const FRAME_SOURCE: &str = "frame";

pub fn thumbnail_source(index: usize) -> String {
    format!("thumb-{index}")
}

pub fn frame_tile(index: usize) -> String {
    format!("frame-{index}")
}

pub fn file_row(index: usize) -> String {
    format!("file-{index}")
}

pub fn tag_row(source_index: i32) -> String {
    format!("tag-{source_index}")
}
