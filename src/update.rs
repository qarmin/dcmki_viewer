use std::{
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};

use log::error;
use zelazo::{
    app::{FileDialog, Task},
    video::{VideoFrame, Videos},
    widgets::ZoomInput,
};

use crate::{
    CopyAction, ImageAction, Msg, Pick, Viewer,
    directory::{DirRow, filter_dir_entries, with_group_headers},
    keys::{FRAME_SOURCE, thumbnail_source},
    loader::{self, FileData},
    scan::{Progress, ScanOutput, scan_directory},
    state::{Directory, Document, LoadedFile, Scan},
    tags::{format_branch, rebuild_filtered},
};

fn rgba_frame(image: &imagia::Image) -> Option<VideoFrame> {
    let (width, height) = (image.width(), image.height());
    let mut data = vec![0_u8; width as usize * height as usize * 4];
    image
        .write_rgba8(&mut data)
        .map_err(|e| error!("convert frame: {e}"))
        .ok()?;
    VideoFrame::rgba(width, height, data)
        .map_err(|e| error!("frame: {e}"))
        .ok()
}

fn publish(videos: &Videos, source: &str, image: &imagia::Image) -> Option<(u32, u32)> {
    let frame = rgba_frame(image)?;
    videos.publish(source, frame);
    Some((image.width(), image.height()))
}

fn empty_data() -> FileData {
    FileData {
        frames: Vec::new(),
        lazy_decoder: None,
        tags: Vec::new(),
        sop_class: String::new(),
        image_info: String::new(),
    }
}

fn dialog_for(pick: Pick) -> FileDialog {
    match pick {
        Pick::OpenFile => FileDialog::new("Open file")
            .filter("Medical files", &["dcm", "pdf"])
            .filter("All files", &["*"]),
        Pick::OpenFolder => FileDialog::new("Open folder").pick_directory(),
        Pick::ExportTags => FileDialog::new("Export tags")
            .save()
            .file_name("dicom_tags.txt")
            .filter("Text file", &["txt"]),
        Pick::SaveFrame => FileDialog::new("Save frame")
            .save()
            .file_name("frame.png")
            .filter("PNG image", &["png"]),
        Pick::SaveAllFolder => FileDialog::new("Save frames").pick_directory(),
    }
}

impl Viewer {
    pub(crate) fn apply(&mut self, msg: Msg) -> Task<Msg> {
        match msg {
            Msg::Choose(pick) => {
                return Task::pick_files(dialog_for(pick), move |result| {
                    Msg::Chosen(
                        pick,
                        result.unwrap_or_else(|e| {
                            error!("file chooser: {e}");
                            Vec::new()
                        }),
                    )
                });
            }
            Msg::Chosen(pick, paths) => {
                if let Some(path) = paths.into_iter().next() {
                    return self.chosen(pick, &path);
                }
            }
            Msg::OpenPath(path) => return self.open_path(&path),
            Msg::SelectFile(path) => return self.load_task(Path::new(&path)),
            Msg::ScanProgress(id, progress) => {
                if let Some(scan) = self
                    .dir
                    .as_mut()
                    .and_then(|dir| dir.scanning.as_mut())
                    .filter(|scan| scan.id == id)
                {
                    scan.progress = progress;
                }
            }
            Msg::ScanDone(id, output) => {
                if let Some(path) = self.scan_done(id, *output) {
                    return self.load_task(&path);
                }
            }
            Msg::StopScan => {
                if let Some(scan) = self.dir.as_ref().and_then(|dir| dir.scanning.as_ref()) {
                    scan.stop.store(true, Ordering::Relaxed);
                }
            }
            Msg::Loaded(loaded) => {
                if loaded.id == self.load_counter
                    && let Some(data) = loaded.take()
                {
                    self.set_document(Document::new(loaded.path.clone(), data));
                }
            }
            Msg::SelectFrame(index) => self.show_frame(index),
            Msg::StepFrame(step) => {
                if let Some(doc) = &self.doc
                    && let Some(next) = self
                        .frame
                        .checked_add_signed(step)
                        .filter(|next| *next < doc.frame_count)
                {
                    self.show_frame(next);
                }
            }
            Msg::Zoom(input) => self.zoom.apply(input),
            Msg::ToggleFiles => {
                if self.dir.is_some() {
                    self.show_files = !self.show_files;
                }
            }
            Msg::ToggleTags => self.show_tags = !self.show_tags,
            Msg::ShowAbout(shown) => self.show_about = shown,
            Msg::OpenUrl(url) => open_url(&url),
            Msg::FilesWidth(width) => self.files_width = width,
            Msg::TagsWidth(width) => self.tags_width = width,
            Msg::FilterFiles(text) => {
                if let Some(dir) = &mut self.dir {
                    dir.filter = text;
                    dir.refresh();
                }
            }
            Msg::ToggleOnlyVisible => {
                if let Some(dir) = &mut self.dir {
                    dir.only_visible = !dir.only_visible;
                    dir.refresh();
                }
            }
            Msg::SearchTags(text) => {
                self.tag_view.search = text;
                self.refresh_tags();
            }
            Msg::CycleFilterMode => {
                self.tag_view.mode = self.tag_view.mode.next();
                self.refresh_tags();
            }
            Msg::ToggleSequence(index) => {
                if !self.tag_view.collapsed.remove(&index) {
                    self.tag_view.collapsed.insert(index);
                }
                self.refresh_tags();
            }
            Msg::CollapseAll => {
                if let Some(doc) = &self.doc {
                    self.tag_view.collapsed.extend(
                        doc.tags
                            .iter()
                            .filter(|tag| tag.is_sequence)
                            .map(|tag| tag.source_index),
                    );
                }
                self.refresh_tags();
            }
            Msg::ExpandAll => {
                self.tag_view.collapsed.clear();
                self.refresh_tags();
            }
            Msg::OpenMenu(menu) => self.menu = Some(menu),
            Msg::CloseMenu => self.menu = None,
            Msg::TagMenuPick(index, item) => {
                self.menu = None;
                if let Some(action) = CopyAction::ALL.get(item) {
                    return self.copy_tag(index, *action);
                }
            }
            Msg::ImageMenuPick(item) => {
                self.menu = None;
                match ImageAction::ALL.get(item) {
                    Some(ImageAction::SaveCurrent) => return self.apply(Msg::Choose(Pick::SaveFrame)),
                    Some(ImageAction::SaveAll) => return self.save_all(),
                    Some(ImageAction::ResetZoom) => self.reset_zoom(),
                    None => {}
                }
            }
            Msg::Escape => {
                if self.menu.take().is_some() {
                } else if self.show_about {
                    self.show_about = false;
                } else if self.dir.is_some() && self.show_files {
                    self.show_files = false;
                }
            }
        }
        Task::none()
    }

    fn chosen(&mut self, pick: Pick, path: &Path) -> Task<Msg> {
        match pick {
            Pick::OpenFile => {
                self.dir = None;
                self.show_files = false;
                return self.load_task(path);
            }
            Pick::OpenFolder => return self.open_directory(path),
            Pick::ExportTags => self.export_tags(path),
            Pick::SaveFrame => self.save_frame(self.frame, path),
            Pick::SaveAllFolder => self.save_all_into(path),
        }
        Task::none()
    }

    fn open_path(&mut self, path: &Path) -> Task<Msg> {
        if path.is_dir() {
            self.open_directory(path)
        } else {
            self.load_task(path)
        }
    }

    fn begin_scan(&mut self, dir: &Path) -> (u64, Arc<AtomicBool>) {
        if let Some(scan) = self.dir.as_ref().and_then(|dir| dir.scanning.as_ref()) {
            scan.stop.store(true, Ordering::Relaxed);
        }
        self.scan_counter += 1;
        let (id, stop) = (self.scan_counter, Arc::new(AtomicBool::new(false)));
        let only_visible = self.dir.as_ref().is_none_or(|previous| previous.only_visible);
        self.dir = Some(Directory {
            path: dir.to_string_lossy().into_owned(),
            scanning: Some(Scan {
                id,
                progress: Progress::Collecting { visited: 0, found: 0 },
                stop: Arc::clone(&stop),
            }),
            only_visible,
            ..Directory::default()
        });
        (id, stop)
    }

    /// Scans `dir` on a worker thread, reporting progress; the list fills when the scan is done.
    fn open_directory(&mut self, dir: &Path) -> Task<Msg> {
        let (id, stop) = self.begin_scan(dir);
        let dir = dir.to_path_buf();
        Task::stream(move |sender| {
            let output = scan_directory(&dir, &stop, &|progress| sender.send(Msg::ScanProgress(id, progress)));
            Msg::ScanDone(id, Box::new(output))
        })
    }

    /// Opens a file or a directory and waits for the scan: what a picture or a test starts from.
    pub fn open_blocking(&mut self, path: &Path) {
        if path.is_dir() {
            let (id, stop) = self.begin_scan(path);
            let output = scan_directory(path, &stop, &|_| {});
            let first = self.scan_done(id, output);
            if let Some(path) = first {
                self.load_file(&path);
            }
        } else {
            self.load_file(path);
        }
    }

    /// Stores the result of a scan; returns the file to show first.
    fn scan_done(&mut self, id: u64, output: ScanOutput) -> Option<PathBuf> {
        let dir = self
            .dir
            .as_mut()
            .filter(|dir| dir.scanning.as_ref().is_some_and(|scan| scan.id == id))?;
        dir.note = scan_note(&dir.path, &output);
        let mut entries = output.entries;
        entries.sort_by(|a, b| a.sop_class.cmp(&b.sop_class).then(a.path.cmp(&b.path)));
        dir.entries = entries;
        dir.scanning = None;
        dir.refresh();
        self.show_files = true;
        filter_dir_entries(&dir.entries, "", true, dir.only_visible)
            .first()
            .map(|entry| PathBuf::from(&entry.path))
    }

    /// Reads `path` on a worker thread; the document appears when it is read.
    fn load_task(&mut self, path: &Path) -> Task<Msg> {
        self.load_counter += 1;
        let (id, path) = (self.load_counter, path.to_path_buf());
        Task::run(move || {
            let data = loader::load(&path).unwrap_or_else(|e| {
                error!("Error loading file: {e}");
                empty_data()
            });
            Msg::Loaded(Arc::new(LoadedFile::new(id, path, data)))
        })
    }

    pub fn load_file(&mut self, path: &Path) {
        let data = loader::load(path).unwrap_or_else(|e| {
            error!("Error loading file: {e}");
            empty_data()
        });
        self.set_document(Document::new(path.to_path_buf(), data));
    }

    pub fn set_document(&mut self, doc: Document) {
        for index in 0..self.doc.as_ref().map_or(0, |old| old.frame_count) {
            self.videos.remove(&thumbnail_source(index));
        }
        self.videos.remove(FRAME_SOURCE);
        self.picture = None;
        self.frame = 0;
        self.reset_zoom();
        self.tag_view.search.clear();
        self.tag_view.collapsed.clear();
        self.tag_view.rows = doc.tags.clone();
        self.menu = None;
        for (index, image) in doc.frames.iter().enumerate() {
            let thumbnail = image
                .resize_to_fit(THUMBNAIL_SIDE, THUMBNAIL_SIDE, imagia::Filter::Bilinear)
                .map_err(|e| error!("thumbnail: {e}"));
            publish(
                &self.videos,
                &thumbnail_source(index),
                thumbnail.as_ref().unwrap_or(image),
            );
        }
        let eager = doc.lazy.is_none();
        self.doc = Some(doc);
        if eager {
            self.show_frame(0);
        }
    }

    fn show_frame(&mut self, index: usize) {
        let Some(doc) = &self.doc else { return };
        if index >= doc.frame_count {
            return;
        }
        self.frame = index;
        self.picture = doc
            .frame(index)
            .and_then(|image| publish(&self.videos, FRAME_SOURCE, &image));
        if self.picture.is_none() {
            self.videos.remove(FRAME_SOURCE);
        }
    }

    pub fn reset_zoom(&mut self) {
        self.zoom.apply(ZoomInput::To {
            zoom: 1.0,
            scroll: (0.0, 0.0),
        });
    }

    fn refresh_tags(&mut self) {
        let Some(doc) = &self.doc else { return };
        let query = self.tag_view.search.to_lowercase();
        self.tag_view.rows = rebuild_filtered(&doc.tags, &query, self.tag_view.mode.index(), &self.tag_view.collapsed);
    }

    fn copy_tag(&self, source_index: i32, action: CopyAction) -> Task<Msg> {
        let Some(doc) = &self.doc else { return Task::none() };
        let Ok(index) = usize::try_from(source_index) else {
            return Task::none();
        };
        let Some(tag) = doc.tags.get(index) else {
            return Task::none();
        };
        let text = match action {
            CopyAction::Value => tag.value.clone(),
            CopyAction::Tag => tag.tag.clone(),
            CopyAction::Name => tag.name.clone(),
            CopyAction::Branch => format_branch(&doc.tags, index),
        };
        if text.is_empty() {
            Task::none()
        } else {
            Task::copy_to_clipboard(text)
        }
    }

    fn export_tags(&self, path: &Path) {
        let Some(doc) = self.doc.as_ref().filter(|doc| !doc.entries.is_empty()) else {
            return;
        };
        let lines: Vec<String> = doc
            .entries
            .iter()
            .map(|entry| {
                let indent = "  ".repeat(entry.depth as usize);
                if entry.is_item_header {
                    format!("{indent}-- {} --", entry.name)
                } else {
                    let vr = if entry.vr.is_empty() {
                        String::new()
                    } else {
                        format!(" [{}]", entry.vr)
                    };
                    format!("{indent}{}{vr} {}: {}", entry.tag, entry.name, entry.value_full)
                }
            })
            .collect();
        if let Err(e) = std::fs::write(path, lines.join("\n")) {
            error!("Export error: {e}");
        }
    }

    fn save_frame(&self, index: usize, path: &Path) {
        if let Some(image) = self.doc.as_ref().and_then(|doc| doc.frame(index))
            && let Err(e) = loader::save_png(&image, path)
        {
            error!("Save frame error: {e}");
        }
    }

    fn save_all(&mut self) -> Task<Msg> {
        match self.doc.as_ref().map_or(0, |doc| doc.frame_count) {
            0 => Task::none(),
            1 => self.apply(Msg::Choose(Pick::SaveFrame)),
            _ => self.apply(Msg::Choose(Pick::SaveAllFolder)),
        }
    }

    fn save_all_into(&self, dir: &Path) {
        for index in 0..self.doc.as_ref().map_or(0, |doc| doc.frame_count) {
            self.save_frame(index, &dir.join(format!("frame_{:04}.png", index + 1)));
        }
    }
}

impl Directory {
    pub fn refresh(&mut self) {
        let shown = filter_dir_entries(&self.entries, &self.filter, true, self.only_visible);
        self.rows = with_group_headers(&shown);
    }

    pub fn rows(&self) -> &[DirRow] {
        &self.rows
    }
}

const THUMBNAIL_SIDE: u32 = 80;

fn open_url(url: &str) {
    if !url.starts_with("https://") {
        return;
    }
    #[cfg(target_os = "windows")]
    let mut command = {
        let mut c = std::process::Command::new("cmd");
        c.args(["/C", "start", "", url]);
        c
    };
    #[cfg(target_os = "macos")]
    let mut command = {
        let mut c = std::process::Command::new("open");
        c.arg(url);
        c
    };
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    let mut command = {
        let mut c = std::process::Command::new("xdg-open");
        c.arg(url);
        c
    };
    if let Err(e) = command.spawn() {
        error!("Cannot open {url}: {e}");
    }
}

/// The sentence that says what a scan found, also when it found nothing.
fn scan_note(dir: &str, output: &ScanOutput) -> String {
    let seconds = output.elapsed.as_secs_f32();
    if output.cancelled {
        return format!(
            "Stopped after {seconds:.1} s: read {} files, {} viewable",
            output.entries.len(),
            output.viewable
        );
    }
    if output.entries.is_empty() {
        return format!(
            "No DICOM or PDF files found in {dir} ({} entries looked at)",
            output.visited
        );
    }
    if output.viewable == 0 {
        return format!(
            "Found {} files in {seconds:.1} s, none with an image or a PDF (Show all lists them)",
            output.entries.len()
        );
    }
    let hidden = output.entries.len() - output.viewable;
    format!(
        "Imported {} files in {seconds:.1} s{}",
        output.viewable,
        if hidden == 0 {
            String::new()
        } else {
            format!(", {hidden} without an image")
        }
    )
}
