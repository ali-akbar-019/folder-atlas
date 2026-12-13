use serde::Serialize;
use std::{fs, io, path::{Path, PathBuf}, sync::atomic::{AtomicBool, Ordering}, time::{Instant, UNIX_EPOCH}};

#[allow(dead_code)] // name, parent and modified are read by later views
pub struct Node {
    pub name: String,
    pub parent: Option<usize>,
    pub size: u64,
    pub is_dir: bool,
    pub modified: Option<u64>,
}

#[derive(Serialize, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct Stats {
    pub total_size: u64,
    pub file_count: u64,
    pub folder_count: u64,
    pub error_count: u64,
    pub skipped_links: u64,
    pub excluded_folders: u64,
    pub current_path: String,
}

pub struct Scan {
    pub nodes: Vec<Node>,
    pub stats: Stats,
    /// First 100 problems; error_count holds the full total.
    pub warnings: Vec<String>,
}

impl Scan {
    fn warn(&mut self, path: &Path, error: io::Error) {
        self.stats.error_count += 1;
        if self.warnings.len() < 100 {
            self.warnings.push(format!("{}: {}", path.display(), error));
        }
    }
}

/// Returns Ok(None) when cancelled. Symbolic links are never followed.
pub fn scan(root: &Path, cancel: &AtomicBool, excluded: &[String], mut progress: impl FnMut(&Stats)) -> io::Result<Option<Scan>> {
    fs::read_dir(root)?; // fail early if the chosen folder cannot be read
    let root_node = Node { name: root.display().to_string(), parent: None, size: 0, is_dir: true, modified: None };
    let mut out = Scan { nodes: vec![root_node], stats: Stats::default(), warnings: Vec::new() };
    let mut stack: Vec<(PathBuf, usize)> = vec![(root.to_path_buf(), 0)];
    let mut last = Instant::now();

    while let Some((dir, parent)) = stack.pop() {
        let entries = match fs::read_dir(&dir) {
            Ok(e) => e,
            Err(e) => { out.warn(&dir, e); continue; }
        };
        for entry in entries {
            if cancel.load(Ordering::Relaxed) { return Ok(None); }
            let entry = match entry {
                Ok(e) => e,
                Err(e) => { out.warn(&dir, e); continue; }
            };
            let path = entry.path();
            let meta = match entry.metadata() {
                Ok(m) => m,
                Err(e) => { out.warn(&path, e); continue; }
            };
            if meta.file_type().is_symlink() { out.stats.skipped_links += 1; continue; }
            let is_dir = meta.is_dir();
            if is_dir && excluded.iter().any(|x| x.eq_ignore_ascii_case(&entry.file_name().to_string_lossy())) {
                out.stats.excluded_folders += 1;
                continue;
            }
            if !is_dir && !meta.is_file() { continue; } // sockets, pipes, devices
            let size = if is_dir { 0 } else { meta.len() };
            let modified = meta.modified().ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map(|d| d.as_secs());
            out.nodes.push(Node { name: entry.file_name().to_string_lossy().into_owned(), parent: Some(parent), size, is_dir, modified });
            if is_dir {
                out.stats.folder_count += 1;
                stack.push((path, out.nodes.len() - 1));
            } else {
                out.stats.file_count += 1;
                out.stats.total_size += size;
            }
            if last.elapsed().as_millis() >= 150 {
                out.stats.current_path = dir.display().to_string();
                progress(&out.stats);
                last = Instant::now();
            }
        }
    }
    total_up(&mut out.nodes);
    out.stats.current_path.clear();
    Ok(Some(out))
}

/// Children always come after their parent, so one reverse pass totals every folder.
pub fn total_up(nodes: &mut [Node]) {
    for i in (1..nodes.len()).rev() {
        let (size, parent) = (nodes[i].size, nodes[i].parent.unwrap());
        nodes[parent].size += size;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn totals_nested_folders_and_cancels() {
        let root = std::env::temp_dir().join(format!("folderatlas-test-{}", std::process::id()));
        fs::create_dir_all(root.join("a/b")).unwrap();
        fs::write(root.join("a/one"), [0u8; 3]).unwrap();
        fs::write(root.join("a/b/two"), [0u8; 5]).unwrap();

        let done = scan(&root, &AtomicBool::new(false), &[], |_| {}).unwrap().unwrap();
        assert_eq!((done.nodes[0].size, done.stats.file_count, done.stats.folder_count), (8, 2, 2));
        assert!(scan(&root, &AtomicBool::new(true), &[], |_| {}).unwrap().is_none());
        fs::remove_dir_all(root).unwrap();
    }
}
