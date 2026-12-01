//! Unique path suffixes for the compact Overview.
use super::super::boundaries::BoundaryBox;
use std::collections::BTreeMap;

pub(super) fn compact(boxes: &[BoundaryBox]) -> Vec<String> {
    let paths: Vec<_> = boxes.iter().map(|group| path_label(&group.name)).collect();
    let mut counts = BTreeMap::new();
    for suffix in paths.iter().copied().flat_map(candidates) {
        *counts.entry(suffix).or_insert(0usize) += 1;
    }
    paths
        .into_iter()
        .map(|path| {
            candidates(path)
                .find(|suffix| counts[suffix] == 1)
                .unwrap_or(path)
                .to_owned()
        })
        .collect()
}

fn candidates(path: &str) -> impl Iterator<Item = &str> {
    path_stem(path)
        .into_iter()
        .flat_map(suffixes)
        .chain(suffixes(path))
}

fn path_label(name: &str) -> &str {
    let path = name.trim_end_matches(['/', '\\']);
    // Invocation groups append this word to the source path. The box
    // already conveys that context in the compact view.
    if path.contains(['/', '\\']) {
        path.strip_suffix(" boundary").unwrap_or(path)
    } else {
        path
    }
}

fn path_stem(path: &str) -> Option<&str> {
    let separator = path.rfind(['/', '\\'])?;
    let extension = path.rfind('.')?;
    (extension > separator + 1).then_some(&path[..extension])
}

fn suffixes(path: &str) -> impl Iterator<Item = &str> {
    path.rmatch_indices(['/', '\\'])
        .map(|(separator, _)| &path[separator + 1..])
        .chain(std::iter::once(path))
}
