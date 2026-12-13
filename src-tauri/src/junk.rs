use crate::{analyzer::item, scanner::Node};
use serde::Serialize;
use std::{cmp::Reverse, collections::HashSet};

/// A folder name counts only when a marker file confirms the project type (no markers: name alone is enough).
struct Rule { name: &'static str, markers: &'static [&'static str], marker_inside: bool, kind: &'static str }

const RULES: [Rule; 7] = [
    Rule { name: "node_modules", markers: &["package.json"], marker_inside: false, kind: "Node.js dependencies" },
    Rule { name: ".next", markers: &["package.json"], marker_inside: false, kind: "Next.js build cache" },
    Rule { name: "target", markers: &["Cargo.toml", "pom.xml"], marker_inside: false, kind: "Rust or Maven build output" },
    Rule { name: ".gradle", markers: &["build.gradle", "build.gradle.kts", "settings.gradle", "settings.gradle.kts"], marker_inside: false, kind: "Gradle cache" },
    Rule { name: ".venv", markers: &["pyvenv.cfg"], marker_inside: true, kind: "Python virtual environment" },
    Rule { name: "venv", markers: &["pyvenv.cfg"], marker_inside: true, kind: "Python virtual environment" },
    Rule { name: "__pycache__", markers: &[], marker_inside: false, kind: "Python bytecode cache" },
];

#[derive(Serialize)]
pub struct Leftover { pub id: usize, pub path: String, pub size: u64, pub kind: &'static str }

pub fn find(nodes: &[Node]) -> Vec<Leftover> {
    let present: HashSet<(usize, &str)> = nodes.iter().filter_map(|n| n.parent.map(|p| (p, n.name.as_str()))).collect();
    let mut matched = vec![false; nodes.len()];
    let mut found = Vec::new();
    for (id, node) in nodes.iter().enumerate().skip(1).filter(|(_, n)| n.is_dir) {
        let Some(rule) = RULES.iter().find(|r| r.name == node.name) else { continue };
        let holder = if rule.marker_inside { id } else { node.parent.unwrap() };
        if !rule.markers.is_empty() && !rule.markers.iter().any(|m| present.contains(&(holder, m))) { continue; }
        let mut up = node.parent;
        let mut nested = false;
        while let Some(a) = up { nested |= matched[a]; up = nodes[a].parent; }
        matched[id] = true;
        if !nested { found.push(Leftover { id, path: item(nodes, id).path, size: node.size, kind: rule.kind }); }
    }
    found.sort_by_key(|l| Reverse(l.size));
    found.truncate(200);
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn needs_marker_and_skips_nested() {
        let n = |name: &str, parent, size, dir| Node { name: name.into(), parent, size, is_dir: dir, modified: None };
        let nodes = [
            n("root", None, 0, true), n("app", Some(0), 0, true), n("package.json", Some(1), 1, false),
            n("node_modules", Some(1), 10, true), n("node_modules", Some(3), 5, true),
            n("lonely", Some(0), 0, true), n("target", Some(5), 9, true),
        ];
        let found = find(&nodes);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].size, 10);
    }
}
