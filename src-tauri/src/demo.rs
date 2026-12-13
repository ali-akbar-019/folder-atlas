//! Synthetic "Sample Laptop" used by the demo. Nothing here reads or writes the real filesystem.
use crate::scanner::{self, Node, Scan, Stats};
use std::{cmp::Reverse, collections::{HashMap, HashSet}};

const GIB: f64 = 1_073_741_824.0;
const NOW: u64 = 1_765_000_000; // fixed, so the sample never changes between runs
const DAY: u64 = 86_400;

/// (name, weight, days old, duplicate key). When the key is not 0 the second value is the exact size in bytes.
type F = (&'static str, u64, u32, u64);
type Sub = (&'static str, &'static [F]);

static TOP: &[(&str, f64, &[Sub])] = &[
    ("Documents", 8.4, &[
        ("University", &[("Operating Systems Notes.pdf", 40, 30, 0), ("Thesis_Draft_v3.pdf", 18_874_368, 12, 1), ("Lecture Slides Week 1-8.pptx", 30, 70, 0), ("Final Exam Prep.docx", 6, 5, 0)]),
        ("Research", &[("Dataset_survey.csv", 120, 200, 0), ("Literature Review.docx", 12, 90, 0), ("paper-references.bib", 1, 90, 0)]),
        ("Personal", &[("CV_2026.pdf", 2, 20, 0), ("Tax Documents 2025.zip", 25, 300, 0), ("Travel Plans.xlsx", 3, 150, 0)]),
        ("Reports", &[("Quarterly Report Q3.pdf", 15, 60, 0), ("Lab Report 4.docx", 5, 45, 0), ("Budget 2026.xlsx", 4, 10, 0)]),
    ]),
    ("Downloads", 24.6, &[
        ("Installers", &[("node-v20-x64.msi", 28_311_552, 100, 2), ("VSCodeSetup.exe", 90, 150, 0), ("android-studio.exe", 1200, 220, 0), ("ubuntu-24.04.iso", 4500, 130, 0)]),
        ("Archives", &[("project-assets.zip", 800, 80, 0), ("dataset-backup.7z", 1500, 200, 0), ("fonts-pack.zip", 60, 400, 0)]),
        ("PDFs", &[("Thesis_Draft_v3.pdf", 18_874_368, 12, 1), ("Algorithms Textbook.pdf", 120, 300, 0), ("invoice-1042.pdf", 1, 15, 0)]),
        ("Miscellaneous", &[("setup-log.txt", 1, 3, 0), ("random-meme.gif", 4, 33, 0), ("conference-recording.mp4", 2000, 160, 0)]),
    ]),
    ("Pictures", 18.2, &[
        ("Screenshots", &[("Screenshot 2026-03-14.png", 1, 270, 0), ("Screenshot 2026-05-02.png", 1, 220, 0), ("Screenshot 2026-09-18.png", 2, 90, 0)]),
        ("Photography", &[("DSC_0412.jpg", 9_437_184, 300, 4), ("Wedding Shoot RAW.zip", 3000, 500, 0), ("Mountain Trip 2025.zip", 1800, 400, 0), ("IMG_2041_edit.jpg", 5, 60, 0)]),
        ("Wallpapers", &[("DSC_0412.jpg", 9_437_184, 300, 4), ("abstract-dark.png", 6, 330, 0), ("city-night-4k.jpg", 9, 250, 0)]),
    ]),
    ("Videos", 39.8, &[
        ("Recordings", &[("demo_recording.mp4", 671_088_640, 40, 3), ("lecture-capture-week5.mp4", 2500, 70, 0), ("gameplay-session.mkv", 3000, 25, 0)]),
        ("Projects", &[("short-film-timeline.prproj", 40, 55, 0), ("footage-raw-01.mov", 6000, 55, 0), ("footage-raw-02.mov", 5500, 55, 0)]),
        ("Exports", &[("demo_recording.mp4", 671_088_640, 40, 3), ("final-cut-4k.mp4", 4000, 20, 0), ("vlog-episode-12.mp4", 1500, 100, 0)]),
    ]),
    ("Development", 21.3, &[
        ("Projects/web-shop", &[("package.json", 1, 10, 0), ("README.md", 1, 10, 0), ("src.zip", 60, 10, 0)]),
        ("Projects/web-shop/node_modules", &[("react-dom.development.js", 300, 10, 0), ("typescript-lib.d.ts", 800, 10, 0), ("webpack-bundle.js", 900, 10, 0)]),
        ("Dependencies/ml-notes/.venv", &[("pyvenv.cfg", 1, 90, 0), ("torch-2.2.0.whl", 3000, 90, 0), ("numpy-1.26.so", 400, 90, 0)]),
        ("Builds/rust-tool", &[("Cargo.toml", 1, 20, 0), ("README.md", 1, 20, 0)]),
        ("Builds/rust-tool/target", &[("debug-artifacts.rlib", 2500, 20, 0), ("release-binary.exe", 150, 20, 0)]),
        ("Archives", &[("node-v20-x64.msi", 28_311_552, 100, 2), ("project-backup.zip", 325_058_560, 200, 5), ("old-projects-2022.zip", 1200, 800, 0)]),
    ]),
    ("Other", 15.7, &[
        ("Backups", &[("project-backup.zip", 325_058_560, 200, 5), ("demo_recording.mp4", 671_088_640, 40, 3), ("system-image-2025.img", 5000, 180, 0)]),
        ("Miscellaneous", &[("old-drivers.zip", 300, 600, 0), ("notes.txt", 1, 9, 0), ("music-sample.flac", 80, 140, 0)]),
    ]),
];

fn add(nodes: &mut Vec<Node>, keys: &mut Vec<u64>, parent: usize, name: &str, is_dir: bool, size: u64, days: u32, key: u64) -> usize {
    nodes.push(Node { name: name.into(), parent: Some(parent), size, is_dir, modified: Some(NOW - days as u64 * DAY) });
    keys.push(key);
    nodes.len() - 1
}

/// Builds the sample tree and, per node, a stand in for a content hash (0 means unique).
pub fn generate() -> (Vec<Node>, Vec<u64>) {
    let mut nodes = vec![Node { name: "Sample Laptop".into(), parent: None, size: 0, is_dir: true, modified: None }];
    let mut keys = vec![0];
    let mut dirs: HashMap<(usize, String), usize> = HashMap::new();
    for (name, gib, subs) in TOP {
        let files = || subs.iter().flat_map(|s| s.1.iter());
        let fixed: u64 = files().filter(|f| f.3 != 0).map(|f| f.1).sum();
        let weights: u64 = files().filter(|f| f.3 == 0).map(|f| f.1).sum();
        let pool = (gib * GIB) as u64 - fixed;
        let (mut left, mut waiting) = (pool, files().filter(|f| f.3 == 0).count());
        let top = add(&mut nodes, &mut keys, 0, name, true, 0, 0, 0);
        for (path, list) in subs.iter() {
            let mut at = top;
            for part in path.split('/') {
                at = match dirs.get(&(at, part.to_string())) {
                    Some(&id) => id,
                    None => { let id = add(&mut nodes, &mut keys, at, part, true, 0, 0, 0); dirs.insert((at, part.to_string()), id); id }
                };
            }
            for (file, w, days, key) in list.iter() {
                let size = if *key != 0 { *w } else {
                    waiting -= 1;
                    if waiting == 0 { left } else { let v = (pool as u128 * *w as u128 / weights as u128) as u64; left -= v; v }
                };
                add(&mut nodes, &mut keys, at, file, false, size, *days, *key);
            }
        }
    }
    scanner::total_up(&mut nodes);
    (nodes, keys)
}

pub fn scan_of(nodes: Vec<Node>) -> Scan {
    let files = nodes.iter().skip(1).filter(|n| !n.is_dir).count() as u64;
    let stats = Stats { total_size: nodes[0].size, file_count: files, folder_count: nodes.len() as u64 - 1 - files, ..Default::default() };
    Scan { nodes, stats, warnings: Vec::new() }
}

/// Groups of identical files as (size, ids), largest saving first.
pub fn duplicate_groups(nodes: &[Node], keys: &[u64]) -> Vec<(u64, Vec<usize>)> {
    let mut by_key: HashMap<u64, Vec<usize>> = HashMap::new();
    for (id, &key) in keys.iter().enumerate().filter(|(_, k)| **k != 0) { by_key.entry(key).or_default().push(id); }
    let mut groups: Vec<_> = by_key.into_values().filter(|v| v.len() > 1).map(|v| (nodes[v[0]].size, v)).collect();
    groups.sort_by_key(|(size, ids)| Reverse(size * (ids.len() as u64 - 1)));
    groups
}

/// The sample tree after simulated cleanup. Ids change, so callers must treat it as a new scan.
pub fn remove(nodes: &[Node], keys: &[u64], gone: &HashSet<usize>) -> (Vec<Node>, Vec<u64>) {
    let mut map: Vec<Option<usize>> = vec![None; nodes.len()];
    let (mut out, mut kept) = (Vec::new(), Vec::new());
    for (i, n) in nodes.iter().enumerate().filter(|(i, _)| !gone.contains(i)) {
        map[i] = Some(out.len());
        out.push(Node { name: n.name.clone(), parent: n.parent.and_then(|p| map[p]), size: if n.is_dir { 0 } else { n.size }, is_dir: n.is_dir, modified: n.modified });
        kept.push(keys[i]);
    }
    scanner::total_up(&mut out);
    (out, kept)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn totals_are_consistent_and_duplicates_match() {
        let (nodes, keys) = generate();
        let top: u64 = nodes.iter().skip(1).filter(|n| n.parent == Some(0)).map(|n| n.size).sum();
        assert_eq!(nodes[0].size, top);
        assert!((nodes[0].size as f64 / GIB - 128.0).abs() < 0.001);
        let files: u64 = nodes.iter().filter(|n| !n.is_dir).map(|n| n.size).sum();
        assert_eq!(files, nodes[0].size);
        let groups = duplicate_groups(&nodes, &keys);
        assert_eq!(groups.len(), 5);
        assert!(groups.iter().all(|(size, ids)| ids.iter().all(|&i| nodes[i].size == *size)));
    }

    #[test]
    fn removing_a_file_updates_every_parent() {
        let (nodes, keys) = generate();
        let id = nodes.iter().position(|n| n.name == "Final Exam Prep.docx").unwrap();
        let size = nodes[id].size;
        let (after, _) = remove(&nodes, &keys, &HashSet::from([id]));
        assert_eq!(after.len(), nodes.len() - 1);
        assert_eq!(after[0].size, nodes[0].size - size);
    }
}
