use crate::{analyzer::{self, Analysis, category, item}, scanner::{Node, Stats}};
use std::fmt::Write;

fn cell(s: &str) -> String {
    if s.contains([',', '"', '\n']) { format!("\"{}\"", s.replace('"', "\"\"")) } else { s.to_string() }
}

pub fn csv(nodes: &[Node]) -> String {
    let mut out = String::from("path,name,category,size_bytes,modified_unix,is_directory\n");
    for (id, n) in nodes.iter().enumerate().skip(1) {
        let kind = if n.is_dir { "Folder" } else { category(&n.name) };
        let modified = n.modified.map(|m| m.to_string()).unwrap_or_default();
        let _ = writeln!(out, "{},{},{},{},{},{}", cell(&item(nodes, id).path), cell(&n.name), kind, n.size, modified, n.is_dir);
    }
    out
}

pub fn json(root: &str, stats: &Stats, analysis: &Analysis) -> Result<String, serde_json::Error> {
    serde_json::to_string_pretty(&serde_json::json!({ "root": root, "stats": stats, "analysis": analysis }))
}

pub fn report(root: &str, stats: &Stats, a: &Analysis) -> String {
    let mb = |b: u64| format!("{:.1} MB", b as f64 / 1_048_576.0);
    let mut out = format!("FolderAtlas storage report\nLocation: {root}\nLogical size: {}\nFiles: {}\nFolders: {}\nUnreadable items: {}\n\nBy category\n",
        mb(stats.total_size), stats.file_count, stats.folder_count, stats.error_count);
    for g in a.categories.iter().filter(|g| g.count > 0) {
        let _ = writeln!(out, "  {}: {} in {} files", g.label, mb(g.size), g.count);
    }
    out.push_str("\nLargest files\n");
    for f in &a.largest_files { let _ = writeln!(out, "  {}  {}", mb(f.size), f.path); }
    out.push_str("\nLargest folders\n");
    for f in &a.largest_folders { let _ = writeln!(out, "  {}  {}", mb(f.size), f.path); }
    out.push_str("\nSizes are logical file sizes, not exact physical disk usage.\n");
    out
}

#[allow(dead_code)]
pub fn analysis_of(nodes: &[Node]) -> Analysis { analyzer::analyze(nodes) }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn csv_quotes_awkward_names() {
        let n = |name: &str, parent, is_dir| Node { name: name.into(), parent, size: 2, is_dir, modified: Some(7) };
        let out = csv(&[n("root", None, true), n("a,\"b\".txt", Some(0), false)]);
        assert!(out.lines().nth(1).unwrap().starts_with("\"root/a,\"\"b\"\".txt\",\"a,\"\"b\"\".txt\",Documents,2,7,false"));
    }
}
