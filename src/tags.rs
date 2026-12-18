use std::{collections::HashSet, hash::BuildHasher};

#[derive(Clone, Debug)]
pub struct TagItem {
    pub tag: String,
    pub name: String,
    pub vr: String,
    pub value: String,
    pub is_private: bool,
    pub depth: i32,
    pub is_item_header: bool,
    pub is_sequence: bool,
    pub is_collapsed: bool,
    pub source_index: i32,
}

impl TagItem {
    /// One row per entry of the loaded file, `source_index` being its position in the file.
    pub fn from_entries(entries: &[crate::loader::TagEntry]) -> Vec<Self> {
        entries
            .iter()
            .enumerate()
            .map(|(i, e)| Self {
                tag: e.tag.clone(),
                name: e.name.clone(),
                vr: e.vr.clone(),
                value: e.value.clone(),
                is_private: e.is_private,
                depth: e.depth as i32,
                is_item_header: e.is_item_header,
                is_sequence: e.is_sequence,
                is_collapsed: false,
                source_index: i as i32,
            })
            .collect()
    }
}

pub fn apply_collapse<S: BuildHasher>(tags: &[TagItem], collapsed: &HashSet<i32, S>) -> Vec<TagItem> {
    let mut result = Vec::new();
    let mut hide_above_depth: Option<i32> = None;
    for tag in tags {
        if let Some(hd) = hide_above_depth {
            if tag.depth > hd {
                continue;
            }
            hide_above_depth = None;
        }
        let mut out = tag.clone();
        if out.is_sequence && collapsed.contains(&out.source_index) {
            out.is_collapsed = true;
            hide_above_depth = Some(out.depth);
        }
        result.push(out);
    }
    result
}

/// `mode`: 0 = Simple, 1 = Contextual (ancestors only), 2 = Full Contextual (ancestors + children)
pub fn rebuild_filtered<S: BuildHasher>(
    all: &[TagItem],
    query: &str,
    mode: i32,
    collapsed: &HashSet<i32, S>,
) -> Vec<TagItem> {
    let searched: Vec<TagItem> = if query.is_empty() {
        all.to_vec()
    } else {
        match mode {
            1 => filter_advanced(all, query),
            2 => filter_full_contextual(all, query),
            _ => all
                .iter()
                .filter(|t| {
                    t.tag.to_lowercase().contains(query)
                        || t.name.to_lowercase().contains(query)
                        || t.value.to_lowercase().contains(query)
                })
                .cloned()
                .collect(),
        }
    };
    if query.is_empty() {
        apply_collapse(&searched, collapsed)
    } else {
        searched
    }
}

/// Returns ancestors + matching tags for advanced (contextual) search.
pub fn filter_advanced(all: &[TagItem], q: &str) -> Vec<TagItem> {
    let mut result: Vec<TagItem> = Vec::new();
    let mut included: Vec<bool> = vec![false; all.len()];

    let mut matched: Vec<usize> = Vec::new();
    for (i, t) in all.iter().enumerate() {
        if t.tag.to_lowercase().contains(q) || t.name.to_lowercase().contains(q) || t.value.to_lowercase().contains(q) {
            matched.push(i);
        }
    }

    for idx in matched {
        let target_depth = all[idx].depth;
        let mut ancestors: Vec<usize> = Vec::new();
        if target_depth > 0 {
            let mut needed_depth = target_depth - 1;
            let mut j = idx as i64 - 1;
            while j >= 0 {
                let t = &all[j as usize];
                if (t.is_item_header || t.is_sequence) && t.depth == needed_depth {
                    ancestors.push(j as usize);
                    if needed_depth == 0 {
                        break;
                    }
                    needed_depth -= 1;
                }
                j -= 1;
            }
        }
        ancestors.reverse();
        for a in ancestors {
            if !included[a] {
                included[a] = true;
                result.push(all[a].clone());
            }
        }
        if !included[idx] {
            included[idx] = true;
            result.push(all[idx].clone());
        }
    }
    result
}

/// Returns ancestors + matching tags + all descendants of matching sequences.
pub fn filter_full_contextual(all: &[TagItem], q: &str) -> Vec<TagItem> {
    let mut result: Vec<TagItem> = Vec::new();
    let mut included = vec![false; all.len()];

    let matched: Vec<usize> = all
        .iter()
        .enumerate()
        .filter(|(_, t)| {
            t.tag.to_lowercase().contains(q) || t.name.to_lowercase().contains(q) || t.value.to_lowercase().contains(q)
        })
        .map(|(i, _)| i)
        .collect();

    for idx in matched {
        // Ancestors
        let target_depth = all[idx].depth;
        let mut ancestors: Vec<usize> = Vec::new();
        if target_depth > 0 {
            let mut needed_depth = target_depth - 1;
            let mut j = idx as i64 - 1;
            while j >= 0 {
                let t = &all[j as usize];
                if (t.is_item_header || t.is_sequence) && t.depth == needed_depth {
                    ancestors.push(j as usize);
                    if needed_depth == 0 {
                        break;
                    }
                    needed_depth -= 1;
                }
                j -= 1;
            }
        }
        ancestors.reverse();
        for a in ancestors {
            if !included[a] {
                included[a] = true;
                result.push(all[a].clone());
            }
        }
        // Match itself
        if !included[idx] {
            included[idx] = true;
            result.push(all[idx].clone());
        }
        // All children (items at deeper depth following the match)
        let base_depth = all[idx].depth;
        let mut i = idx + 1;
        while i < all.len() && all[i].depth > base_depth {
            if !included[i] {
                included[i] = true;
                result.push(all[i].clone());
            }
            i += 1;
        }
    }
    result
}

pub fn format_tag_line(tag: &TagItem) -> String {
    let indent = "  ".repeat(tag.depth.max(0) as usize);
    if tag.is_item_header {
        return format!("{indent}({})", tag.name);
    }
    if tag.tag.is_empty() {
        return format!("{indent}{}: {}", tag.name, tag.value);
    }
    format!("{indent}{} {}: {}", tag.tag, tag.name, tag.value)
}

pub fn format_branch(all: &[TagItem], source_index: usize) -> String {
    if all.is_empty() || source_index >= all.len() {
        return String::new();
    }

    let mut stack: Vec<usize> = Vec::new();
    for i in 0..=source_index {
        while stack.last().is_some_and(|&last| all[last].depth >= all[i].depth) {
            stack.pop();
        }
        stack.push(i);
    }

    let mut lines: Vec<String> = stack.iter().map(|&i| format_tag_line(&all[i])).collect();
    let base_depth = all[source_index].depth;
    let mut i = source_index + 1;
    while i < all.len() && all[i].depth > base_depth {
        lines.push(format_tag_line(&all[i]));
        i += 1;
    }

    lines.join("\n")
}
