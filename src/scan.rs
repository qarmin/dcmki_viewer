//! Scanning a directory off the UI thread: walk it for DICOM and PDF files, then read the class of every file on
//! several threads. The caller gets progress through a callback and the result when everything is done or stopped.

use std::{
    path::{Path, PathBuf},
    sync::{
        Mutex, PoisonError,
        atomic::{AtomicBool, AtomicUsize, Ordering},
    },
    thread,
    time::{Duration, Instant},
};

use log::info;

use crate::loader::{ContentKind, DirFileEntry, is_supported_file, scan_single_file};

/// How often progress is reported to the caller.
const REPORT_EVERY: Duration = Duration::from_millis(100);
/// How often progress is written to the log.
const LOG_EVERY: Duration = Duration::from_secs(2);
/// The walk looks at the clock after this many directory entries.
const CLOCK_EVERY: usize = 256;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Progress {
    /// Walking the directory tree: entries looked at and files that may be DICOM or PDF found so far.
    Collecting { visited: usize, found: usize },
    /// Reading the files found: `done` of `total`.
    Checking { done: usize, total: usize },
}

/// What a scan found, for the summary shown to the user.
#[derive(Clone, Debug, Default)]
pub struct ScanOutput {
    pub entries: Vec<DirFileEntry>,
    /// Directory entries looked at.
    pub visited: usize,
    /// Files that are viewable (an image, a PDF or a visual field).
    pub viewable: usize,
    pub cancelled: bool,
    pub elapsed: Duration,
}

struct Pace {
    last_report: Instant,
    last_log: Instant,
}

impl Pace {
    fn new() -> Self {
        Self {
            last_report: Instant::now(),
            last_log: Instant::now(),
        }
    }

    fn tick(&mut self, progress: Progress, report: &dyn Fn(Progress)) {
        if self.last_report.elapsed() >= REPORT_EVERY {
            self.last_report = Instant::now();
            report(progress);
        }
        if self.last_log.elapsed() >= LOG_EVERY {
            self.last_log = Instant::now();
            match progress {
                Progress::Collecting { visited, found } => {
                    info!("scan: looked at {visited} entries, found {found} candidate files");
                }
                Progress::Checking { done, total } => info!("scan: checked {done} of {total} files"),
            }
        }
    }
}

/// Walks `dir` and returns the files that may be DICOM or PDF, sorted; stops early (returning what it has) when `stop` is set.
pub fn collect_paths(dir: &Path, stop: &AtomicBool, report: &dyn Fn(Progress)) -> (Vec<PathBuf>, usize) {
    let mut found = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    let (mut visited, mut pace) = (0_usize, Pace::new());
    while let Some(current) = stack.pop() {
        let Ok(read_dir) = std::fs::read_dir(&current) else {
            continue;
        };
        for entry in read_dir.flatten() {
            visited += 1;
            if visited % CLOCK_EVERY == 0 {
                if stop.load(Ordering::Relaxed) {
                    return (found, visited);
                }
                pace.tick(
                    Progress::Collecting {
                        visited,
                        found: found.len(),
                    },
                    report,
                );
            }
            let path = entry.path();
            let kind = match entry.file_type() {
                Ok(kind) if kind.is_symlink() => path.metadata().map(|meta| meta.file_type()).ok(),
                Ok(kind) => Some(kind),
                Err(_) => None,
            };
            match kind {
                Some(kind) if kind.is_dir() => stack.push(path),
                Some(kind) if kind.is_file() && is_supported_file(&path) => found.push(path),
                _ => {}
            }
        }
    }
    found.sort();
    (found, visited)
}

/// The whole scan of `dir`: the walk, then the classes of the files read by all cores.
pub fn scan_directory(dir: &Path, stop: &AtomicBool, report: &(dyn Fn(Progress) + Sync)) -> ScanOutput {
    let started = Instant::now();
    info!("scan: started in {}", dir.display());
    let (paths, visited) = collect_paths(dir, stop, report);
    let total = paths.len();
    info!("scan: walk done, looked at {visited} entries, {total} candidate files");
    let done = AtomicUsize::new(0);
    let next = AtomicUsize::new(0);
    let results: Mutex<Vec<(usize, DirFileEntry)>> = Mutex::new(Vec::with_capacity(total));
    let workers = thread::available_parallelism().map_or(1, usize::from).min(total.max(1));
    thread::scope(|scope| {
        for _ in 0..workers {
            scope.spawn(|| {
                while !stop.load(Ordering::Relaxed) {
                    let index = next.fetch_add(1, Ordering::Relaxed);
                    let Some(path) = paths.get(index) else { break };
                    let entry = scan_single_file(path);
                    results
                        .lock()
                        .unwrap_or_else(PoisonError::into_inner)
                        .push((index, entry));
                    done.fetch_add(1, Ordering::Relaxed);
                }
            });
        }
        let mut pace = Pace::new();
        while done.load(Ordering::Relaxed) < total && !stop.load(Ordering::Relaxed) {
            thread::sleep(Duration::from_millis(20));
            pace.tick(
                Progress::Checking {
                    done: done.load(Ordering::Relaxed),
                    total,
                },
                report,
            );
        }
    });
    let mut results = results.into_inner().unwrap_or_else(PoisonError::into_inner);
    results.sort_by_key(|(index, _)| *index);
    let entries: Vec<DirFileEntry> = results.into_iter().map(|(_, entry)| entry).collect();
    let viewable = entries
        .iter()
        .filter(|entry| entry.content_kind != ContentKind::Other)
        .count();
    let output = ScanOutput {
        entries,
        visited,
        viewable,
        cancelled: stop.load(Ordering::Relaxed),
        elapsed: started.elapsed(),
    };
    info!(
        "scan: finished in {:.1}s, {} files read, {} viewable{}",
        output.elapsed.as_secs_f32(),
        output.entries.len(),
        output.viewable,
        if output.cancelled { " (stopped)" } else { "" }
    );
    output
}
