use std::{path::PathBuf, sync::Arc};

use dcmki_viewer::scan::{Progress, ScanOutput};
use zelazo::widgets::ZoomInput;

use crate::state::LoadedFile;

/// What a file chooser was opened for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pick {
    OpenFile,
    OpenFolder,
    ExportTags,
    SaveFrame,
    SaveAllFolder,
}

/// The entries of the menu that opens on a right click.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CopyAction {
    Value,
    Tag,
    Name,
    Branch,
}

impl CopyAction {
    pub const ALL: [Self; 4] = [Self::Value, Self::Tag, Self::Name, Self::Branch];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Value => "Copy value",
            Self::Tag => "Copy tag",
            Self::Name => "Copy name",
            Self::Branch => "Copy branch",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImageAction {
    SaveCurrent,
    SaveAll,
    ResetZoom,
}

impl ImageAction {
    pub const ALL: [Self; 3] = [Self::SaveCurrent, Self::SaveAll, Self::ResetZoom];

    pub const fn label(self) -> &'static str {
        match self {
            Self::SaveCurrent => "Save current frame",
            Self::SaveAll => "Save all frames",
            Self::ResetZoom => "Reset zoom",
        }
    }
}

/// An open context menu and where it opened (in window coordinates).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Menu {
    Tag { source_index: i32, at: (f32, f32) },
    Image { at: (f32, f32) },
}

#[derive(Clone, Debug)]
pub enum Msg {
    Choose(Pick),
    Chosen(Pick, Vec<PathBuf>),
    OpenPath(PathBuf),
    SelectFile(String),
    ScanProgress(u64, Progress),
    ScanDone(u64, Box<ScanOutput>),
    StopScan,
    Loaded(Arc<LoadedFile>),
    SelectFrame(usize),
    StepFrame(isize),
    Zoom(ZoomInput),
    ToggleFiles,
    ToggleTags,
    ShowAbout(bool),
    OpenUrl(String),
    FilesWidth(f32),
    TagsWidth(f32),
    FilterFiles(String),
    ToggleOnlyVisible,
    SearchTags(String),
    CycleFilterMode,
    ToggleSequence(i32),
    CollapseAll,
    ExpandAll,
    OpenMenu(Menu),
    CloseMenu,
    TagMenuPick(i32, usize),
    ImageMenuPick(usize),
    Escape,
}
