use crate::loader::{ContentKind, DirFileEntry};

/// A row of the directory list: a group header (the SOP class) or a file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DirRow {
    pub path: String,
    pub sop_class: String,
    pub content_kind: ContentKind,
    pub is_header: bool,
}

impl From<&DirFileEntry> for DirRow {
    fn from(entry: &DirFileEntry) -> Self {
        Self {
            path: entry.path.clone(),
            sop_class: entry.sop_class.clone(),
            content_kind: entry.content_kind,
            is_header: false,
        }
    }
}

/// Injects a header row before each SOP class group; the entries must already be sorted by `sop_class`.
pub fn with_group_headers(entries: &[DirFileEntry]) -> Vec<DirRow> {
    let mut rows: Vec<DirRow> = Vec::with_capacity(entries.len() + 8);
    let mut current: Option<&str> = None;
    for entry in entries {
        if current != Some(entry.sop_class.as_str()) {
            rows.push(DirRow {
                path: String::new(),
                sop_class: entry.sop_class.clone(),
                content_kind: ContentKind::Other,
                is_header: true,
            });
            current = Some(entry.sop_class.as_str());
        }
        rows.push(entry.into());
    }
    rows
}

/// Filters the full directory list by a query (SOP class or path) and sorts it by SOP class and path.
pub fn filter_dir_entries(
    entries: &[DirFileEntry],
    query: &str,
    sort_by_sop: bool,
    only_visible: bool,
) -> Vec<DirFileEntry> {
    let q = query.to_lowercase();
    let mut filtered: Vec<&DirFileEntry> = entries
        .iter()
        .filter(|e| {
            (q.is_empty()
                || e.sop_class.to_lowercase().contains(q.as_str())
                || e.path.to_lowercase().contains(q.as_str()))
                && (!only_visible || e.content_kind != ContentKind::Other)
        })
        .collect();
    if sort_by_sop {
        filtered.sort_by(|a, b| a.sop_class.cmp(&b.sop_class).then(a.path.cmp(&b.path)));
    }
    filtered.into_iter().cloned().collect()
}
