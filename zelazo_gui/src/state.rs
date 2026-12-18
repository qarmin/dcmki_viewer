use std::{
    collections::HashSet,
    path::PathBuf,
    sync::{Arc, Mutex, PoisonError, atomic::AtomicBool},
};

use dcmki_viewer::{
    directory::DirRow,
    loader::{DirFileEntry, FileData, LazyPixelDecoder, TagEntry},
    scan::Progress,
    tags::TagItem,
};
use imagia::Image;

/// How the tag search treats its matches: only them, with their ancestors, or with ancestors and descendants.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FilterMode {
    #[default]
    Simple,
    Contextual,
    FullContextual,
}

impl FilterMode {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Simple => "Simple",
            Self::Contextual => "Contextual",
            Self::FullContextual => "Full Ctx",
        }
    }

    pub const fn next(self) -> Self {
        match self {
            Self::Simple => Self::Contextual,
            Self::Contextual => Self::FullContextual,
            Self::FullContextual => Self::Simple,
        }
    }

    /// The number `dcmki_viewer::tags::rebuild_filtered` takes.
    pub const fn index(self) -> i32 {
        match self {
            Self::Simple => 0,
            Self::Contextual => 1,
            Self::FullContextual => 2,
        }
    }
}

/// The file shown: its frames (decoded up front, or one at a time for a large file), its tags and its summary.
pub struct Document {
    pub path: PathBuf,
    pub file_name: String,
    pub sop_class: String,
    pub image_info: String,
    pub frames: Vec<Image>,
    pub lazy: Option<LazyPixelDecoder>,
    pub entries: Vec<TagEntry>,
    pub tags: Vec<TagItem>,
    pub frame_count: usize,
}

impl Document {
    pub fn new(path: PathBuf, data: FileData) -> Self {
        let file_name = path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default();
        let frame_count = data
            .lazy_decoder
            .as_ref()
            .map_or(data.frames.len(), |lazy| lazy.frame_count as usize);
        let tags = TagItem::from_entries(&data.tags);
        Self {
            path,
            file_name,
            sop_class: data.sop_class,
            image_info: data.image_info,
            frames: data.frames,
            lazy: data.lazy_decoder,
            entries: data.tags,
            tags,
            frame_count,
        }
    }

    /// The frame `index` decoded now when the file is large, else the one kept.
    pub fn frame(&self, index: usize) -> Option<Image> {
        match &self.lazy {
            Some(lazy) => lazy.decode_frame(u32::try_from(index).ok()?),
            None => self.frames.get(index).cloned(),
        }
    }
}

/// The directory list: every file found, and how far the scan has come.
#[derive(Default)]
pub struct Directory {
    pub path: String,
    pub entries: Vec<DirFileEntry>,
    pub rows: Vec<DirRow>,
    pub scanning: Option<Scan>,
    pub filter: String,
    pub only_visible: bool,
    /// What the last scan found, in a sentence; also when it found nothing.
    pub note: String,
}

/// A scan under way: its number (a newer scan makes older answers stale), the last progress and the flag that stops it.
#[derive(Clone, Debug)]
pub struct Scan {
    pub id: u64,
    pub progress: Progress,
    pub stop: Arc<AtomicBool>,
}

/// What the search box and the folded sequences make of the tag list.
#[derive(Default)]
pub struct TagView {
    pub search: String,
    pub mode: FilterMode,
    pub collapsed: HashSet<i32>,
    pub rows: Vec<TagItem>,
}

/// A file read on a worker thread, handed to the application once.
pub struct LoadedFile {
    pub id: u64,
    pub path: PathBuf,
    data: Mutex<Option<FileData>>,
}

impl LoadedFile {
    pub fn new(id: u64, path: PathBuf, data: FileData) -> Self {
        Self {
            id,
            path,
            data: Mutex::new(Some(data)),
        }
    }

    pub fn take(&self) -> Option<FileData> {
        self.data.lock().unwrap_or_else(PoisonError::into_inner).take()
    }
}

impl std::fmt::Debug for LoadedFile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LoadedFile")
            .field("id", &self.id)
            .field("path", &self.path)
            .finish_non_exhaustive()
    }
}
