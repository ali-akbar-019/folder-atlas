use crate::{analyzer::category, scanner::Node};
use serde::Serialize;
use std::cmp::Reverse;

const LIMIT: usize = 200;

#[derive(Serialize)]
pub struct Crumb { id: usize, name: String }

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Child { id: usize, name: String, size: u64, is_dir: bool, category: &'static str, modified: Option<u64> }

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Folder { crumbs: Vec<Crumb>, size: u64, items: Vec<Child>, hidden_count: usize, hidden_size: u64 }

/// One level of the tree: the largest children, with the rest summed.
pub fn folder(nodes: &[Node], id: usize) -> Option<Folder> {
    let current = nodes.get(id).filter(|n| n.is_dir)?;
    let mut crumbs = Vec::new();
    let mut at = Some(id);
    while let Some(i) = at {
        crumbs.push(Crumb { id: i, name: nodes[i].name.clone() });
        at = nodes[i].parent;
    }
    crumbs.reverse();

    let mut ids: Vec<usize> = (0..nodes.len()).filter(|&i| nodes[i].parent == Some(id)).collect();
    ids.sort_unstable_by_key(|&i| Reverse(nodes[i].size));
    let hidden = ids.split_off(ids.len().min(LIMIT));
    let items = ids.into_iter().map(|i| {
        let n = &nodes[i];
        let kind = if n.is_dir { "Folder" } else { category(&n.name) };
        Child { id: i, name: n.name.clone(), size: n.size, is_dir: n.is_dir, category: kind, modified: n.modified }
    }).collect();

    Some(Folder { crumbs, size: current.size, items, hidden_count: hidden.len(), hidden_size: hidden.iter().map(|&i| nodes[i].size).sum() })
}
