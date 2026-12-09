use crate::scanner::Node;
use serde::Serialize;
use std::{cmp::Reverse, path::{Path, PathBuf}};

const CATEGORIES: [(&str, &str); 7] = [
    ("Documents", "pdf doc docx odt txt md rtf xls xlsx ods csv ppt pptx epub"),
    ("Images", "jpg jpeg png gif webp bmp svg tif tiff heic raw psd"),
    ("Videos", "mp4 mkv avi mov wmv webm flv m4v"),
    ("Audio", "mp3 wav flac aac ogg m4a opus wma"),
    ("Archives", "zip rar 7z tar gz bz2 xz zst iso"),
    ("Applications", "exe msi deb rpm appimage apk dll so"),
    ("Code and Development", "rs ts tsx js jsx py java c h cpp cs go php rb html css json toml yaml yml sh sql"),
];

pub fn category(name: &str) -> &'static str {
    let ext = Path::new(name).extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
    CATEGORIES.iter()
        .find(|(_, list)| list.split(' ').any(|x| x == ext))
        .map_or("Other", |(label, _)| *label)
}

#[derive(Serialize, Clone)]
pub struct Item { pub path: String, pub size: u64, pub modified: Option<u64> }

#[derive(Serialize, Clone)]
pub struct Group { pub label: &'static str, pub size: u64, pub count: u64 }

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Analysis {
    pub categories: Vec<Group>,
    pub size_ranges: Vec<Group>,
    pub largest_files: Vec<Item>,
    pub largest_folders: Vec<Item>,
    pub oldest: Option<Item>,
    pub newest: Option<Item>,
}

pub fn item(nodes: &[Node], index: usize) -> Item {
    let mut parts = Vec::new();
    let mut at = Some(index);
    while let Some(i) = at {
        parts.push(&nodes[i].name);
        at = nodes[i].parent;
    }
    let path: PathBuf = parts.iter().rev().collect();
    Item { path: path.display().to_string(), size: nodes[index].size, modified: nodes[index].modified }
}

pub fn analyze(nodes: &[Node]) -> Analysis {
    let group = |label| Group { label, size: 0, count: 0 };
    let mut categories: Vec<Group> = CATEGORIES.iter().map(|c| group(c.0)).chain([group("Other")]).collect();
    let mut ranges: Vec<Group> = ["Under 1 MB", "1 MB to 100 MB", "100 MB to 1 GB", "1 GB or more"].into_iter().map(group).collect();
    let (mut files, mut folders) = (Vec::new(), Vec::new());

    for (i, node) in nodes.iter().enumerate().skip(1) {
        if node.is_dir { folders.push(i); continue; }
        files.push(i);
        let label = category(&node.name);
        let range = match node.size {
            s if s < 1 << 20 => 0,
            s if s < 100 << 20 => 1,
            s if s < 1 << 30 => 2,
            _ => 3,
        };
        for g in categories.iter_mut().filter(|g| g.label == label).chain([&mut ranges[range]]) {
            g.size += node.size;
            g.count += 1;
        }
    }

    let dated = || files.iter().copied().filter(|&i| nodes[i].modified.is_some());
    let oldest = dated().min_by_key(|&i| nodes[i].modified).map(|i| item(nodes, i));
    let newest = dated().max_by_key(|&i| nodes[i].modified).map(|i| item(nodes, i));
    let top = |mut list: Vec<usize>| -> Vec<Item> {
        list.sort_unstable_by_key(|&i| Reverse(nodes[i].size));
        list.into_iter().take(10).map(|i| item(nodes, i)).collect()
    };
    categories.sort_by_key(|g| Reverse(g.size));

    Analysis { categories, size_ranges: ranges, oldest, newest, largest_files: top(files), largest_folders: top(folders) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn groups_by_category_and_finds_largest() {
        let node = |name: &str, parent, size, is_dir| Node { name: name.into(), parent, size, is_dir, modified: Some(size) };
        let nodes = [node("root", None, 12, true), node("a.PNG", Some(0), 9, false), node("b", Some(0), 3, false)];
        let result = analyze(&nodes);
        assert_eq!((result.categories[0].label, result.categories[0].size), ("Images", 9));
        assert_eq!(result.largest_files[0].size, 9);
        assert_eq!(category("noextension"), "Other");
    }
}
