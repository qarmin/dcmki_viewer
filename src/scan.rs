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
use rayon::prelude::*;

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

/// Walks `dir` level by level, the directories of one level on all cores (like czkawka), and returns the files that may
/// be DICOM or PDF, sorted; stops early (returning what it has) when `stop` is set. Symlinks to directories are not
/// followed: a link pointing back up the tree would make the walk endless.
pub fn collect_paths(dir: &Path, stop: &AtomicBool, report: &(dyn Fn(Progress) + Sync)) -> (Vec<PathBuf>, usize) {
    let visited = AtomicUsize::new(0);
    let found_count = AtomicUsize::new(0);
    let pace = Mutex::new(Pace::new());
    let mut found = Vec::new();
    let mut level = vec![dir.to_path_buf()];
    while !level.is_empty() && !stop.load(Ordering::Relaxed) {
        let parts: Vec<(Vec<PathBuf>, Vec<PathBuf>)> = level
            .par_iter()
            .map(|current| {
                let (mut dirs, mut files) = (Vec::new(), Vec::new());
                let Ok(read_dir) = std::fs::read_dir(current) else {
                    return (dirs, files);
                };
                for entry in read_dir.flatten() {
                    let seen = visited.fetch_add(1, Ordering::Relaxed) + 1;
                    if seen.is_multiple_of(CLOCK_EVERY) {
                        if stop.load(Ordering::Relaxed) {
                            break;
                        }
                        if let Ok(mut pace) = pace.try_lock() {
                            pace.tick(
                                Progress::Collecting {
                                    visited: seen,
                                    found: found_count.load(Ordering::Relaxed),
                                },
                                report,
                            );
                        }
                    }
                    let Ok(kind) = entry.file_type() else { continue };
                    if kind.is_dir() {
                        dirs.push(entry.path());
                    } else if kind.is_file() || kind.is_symlink() {
                        let path = entry.path();
                        if is_candidate(&path, kind.is_symlink()) {
                            found_count.fetch_add(1, Ordering::Relaxed);
                            files.push(path);
                        }
                    }
                }
                (dirs, files)
            })
            .collect();
        level = Vec::new();
        for (dirs, files) in parts {
            level.extend(dirs);
            found.extend(files);
        }
    }
    found.par_sort_unstable();
    (found, visited.into_inner())
}

/// A symlink counts only when it points at a regular file.
fn is_candidate(path: &Path, symlink: bool) -> bool {
    (!symlink || path.metadata().is_ok_and(|meta| meta.is_file())) && is_supported_file(path)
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

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(unix)]
    #[test]
    fn a_symlink_back_up_the_tree_does_not_loop() {
        let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tmp/test_out/scan_loop");
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("sub")).unwrap();
        std::fs::write(root.join("sub/a.dcm"), b"x").unwrap();
        std::os::unix::fs::symlink(&root, root.join("sub/up")).unwrap();
        let (paths, visited) = collect_paths(&root, &AtomicBool::new(false), &|_| {});
        assert_eq!(paths.len(), 1);
        assert_eq!(visited, 3);
    }
}
