use std::{
    cell::RefCell,
    collections::HashSet,
    path::Path,
    rc::Rc,
    sync::{Arc, Mutex, PoisonError, atomic::AtomicBool},
};

use dcmki_viewer::{
    directory::{filter_dir_entries, with_group_headers},
    loader::{self, LazyPixelDecoder, load},
    scan::{Progress, ScanOutput, scan_directory},
    tags::TagItem,
};
use imagia::{ColorType, Image as Frame};
use log::error;
use slint::{ComponentHandle, ModelRc, SharedString, Timer, TimerMode, VecModel};

use crate::{
    FileItem, FrameItem, MainWindow,
    slint_glue::{dir_row_to_file_item, image_to_slint, image_to_thumbnail, tags_model},
};

/// Small dark-gray placeholder rendered for lazy frames before decoding.
fn placeholder_image() -> Option<Frame> {
    const PLACEHOLDER_RGBA: [u8; 4] = [35, 37, 50, 255];
    Frame::from_u8(64, 80, ColorType::Rgba, PLACEHOLDER_RGBA.repeat(64 * 80)).ok()
}

pub fn load_and_apply(
    path: &Path,
    window: &MainWindow,
    all_tags_store: &Rc<RefCell<Vec<TagItem>>>,
    all_entries_store: &Rc<RefCell<Vec<loader::TagEntry>>>,
    all_frames_store: &Rc<RefCell<Vec<Frame>>>,
    lazy_store: &Rc<RefCell<Option<LazyPixelDecoder>>>,
    collapsed: &Rc<RefCell<HashSet<i32>>>,
) {
    let data = load(path).unwrap_or_else(|e| {
        error!("Error loading file: {e}");
        loader::FileData {
            frames: vec![],
            lazy_decoder: None,
            tags: vec![],
            sop_class: String::new(),
            image_info: String::new(),
        }
    });

    // Store lazy decoder (or clear if not applicable).
    *lazy_store.borrow_mut() = data.lazy_decoder;

    {
        let mut store = all_frames_store.borrow_mut();
        *store = data.frames;
    }

    // Build Slint frame list.
    // For lazy mode: generate placeholder thumbnails; for preloaded: use real images.
    let is_lazy = lazy_store.borrow().is_some();
    let slint_frames: Vec<FrameItem> = if is_lazy {
        let frame_count = lazy_store.borrow().as_ref().map_or(0, |d| d.frame_count);
        let ph_slint = placeholder_image().map(|ph| image_to_slint(&ph)).unwrap_or_default();
        (0..frame_count)
            .map(|i| FrameItem {
                thumbnail: ph_slint.clone(),
                label: format!("{}", i + 1).into(),
            })
            .collect()
    } else {
        let frames = all_frames_store.borrow();
        frames
            .iter()
            .enumerate()
            .map(|(i, img)| FrameItem {
                thumbnail: image_to_thumbnail(img),
                label: format!("{}", i + 1).into(),
            })
            .collect()
    };

    // For lazy mode: no image until user selects a frame.
    // For preloaded: show first frame immediately.
    if is_lazy {
        window.set_current_image(Default::default());
    } else {
        let frames = all_frames_store.borrow();
        if let Some(first) = frames.first() {
            window.set_current_image(image_to_slint(first));
        } else {
            window.set_current_image(Default::default());
        }
    }
    window.set_current_frame_index(0);
    window.set_frame_count(slint_frames.len() as i32);
    window.set_frames(ModelRc::from(Rc::new(VecModel::from(slint_frames))));

    {
        let mut store = all_entries_store.borrow_mut();
        *store = data.tags;
    }
    let all_tags = TagItem::from_entries(&all_entries_store.borrow());

    collapsed.borrow_mut().clear();
    window.set_filtered_tags(tags_model(&all_tags));
    *all_tags_store.borrow_mut() = all_tags;

    let file_name: SharedString = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
        .into();
    window.set_current_file_name(file_name);
    window.set_current_file_path(path.to_string_lossy().as_ref().into());
    window.set_current_sop_class(data.sop_class.as_str().into());
    window.set_image_size_info(data.image_info.as_str().into());
}

/// Scan `dir` recursively in a background thread, reporting progress via the
/// loading screen.  Returns a `Timer` that must be kept alive by the caller
/// until the scan finishes (dropping it cancels the scan).
pub fn apply_directory_async(
    dir: &Path,
    window: &MainWindow,
    all_dir_entries_store: Rc<RefCell<Vec<loader::DirFileEntry>>>,
    all_tags_store: Rc<RefCell<Vec<TagItem>>>,
    all_entries_store: Rc<RefCell<Vec<loader::TagEntry>>>,
    all_frames_store: Rc<RefCell<Vec<Frame>>>,
    lazy_store: Rc<RefCell<Option<LazyPixelDecoder>>>,
    collapsed: Rc<RefCell<HashSet<i32>>>,
    only_visible: bool,
) -> Rc<Timer> {
    window.set_dir_mode(true);
    window.set_dir_path(dir.to_string_lossy().as_ref().into());
    window.set_loading(true);
    window.set_loading_current(0);
    window.set_loading_total(0);

    // The walk and the reading of the files run on worker threads; the timer only looks at the shared state.
    let shared: Arc<Mutex<(Progress, Option<ScanOutput>)>> =
        Arc::new(Mutex::new((Progress::Collecting { visited: 0, found: 0 }, None)));
    let (worker, dir) = (Arc::clone(&shared), dir.to_path_buf());
    std::thread::spawn(move || {
        let stop = AtomicBool::new(false);
        let output = scan_directory(&dir, &stop, &|progress| {
            worker.lock().unwrap_or_else(PoisonError::into_inner).0 = progress;
        });
        worker.lock().unwrap_or_else(PoisonError::into_inner).1 = Some(output);
    });

    let window_weak = window.as_weak();
    let timer = Rc::new(Timer::default());
    let timer_ref = timer.clone();
    timer.start(TimerMode::Repeated, std::time::Duration::from_millis(50), move || {
        let Some(w) = window_weak.upgrade() else { return };
        let (progress, output) = {
            let mut state = shared.lock().unwrap_or_else(PoisonError::into_inner);
            (state.0, state.1.take())
        };
        let Some(output) = output else {
            match progress {
                Progress::Collecting { found, .. } => {
                    w.set_loading_current(found as i32);
                    w.set_loading_total(0);
                }
                Progress::Checking { done, total } => {
                    w.set_loading_current(done as i32);
                    w.set_loading_total(total as i32);
                }
            }
            return;
        };

        timer_ref.stop();
        if output.entries.is_empty() {
            error!(
                "No DICOM/PDF files found in the directory ({} entries looked at)",
                output.visited
            );
            w.set_loading(false);
            return;
        }
        let mut entries = output.entries;
        // Default: sort by SOP class, then path.
        entries.sort_by(|a, b| a.sop_class.cmp(&b.sop_class).then(a.path.cmp(&b.path)));
        *all_dir_entries_store.borrow_mut() = entries.clone();

        let display = filter_dir_entries(&entries, "", true, only_visible);
        let file_items: Vec<FileItem> = with_group_headers(&display).iter().map(dir_row_to_file_item).collect();
        w.set_dir_files(ModelRc::from(Rc::new(VecModel::from(file_items))));

        if let Some(first) = display.first() {
            let first_path = std::path::PathBuf::from(&first.path);
            load_and_apply(
                &first_path,
                &w,
                &all_tags_store,
                &all_entries_store,
                &all_frames_store,
                &lazy_store,
                &collapsed,
            );
        }

        w.set_loading(false);
    });

    timer
}
