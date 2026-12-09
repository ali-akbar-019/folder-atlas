use crate::{analyzer::{category, item, Item}, scanner::Node};
use serde::{Deserialize, Serialize};
use std::{cmp::Ordering, path::Path};

#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct Query {
    text: String,
    folders: bool,
    category: String,
    extension: String,
    min_size: Option<u64>,
    max_size: Option<u64>,
    after: Option<u64>,
    before: Option<u64>,
    sort: String,
    ascending: bool,
    page: usize,
}

#[derive(Serialize)]
pub struct Hit { id: usize, #[serde(flatten)] item: Item }

#[derive(Serialize)]
pub struct Results { total: usize, hits: Vec<Hit> }

pub fn search(nodes: &[Node], q: &Query) -> Results {
    let text = q.text.to_lowercase();
    let ext = q.extension.trim_start_matches('.').to_lowercase();
    let mut ids: Vec<usize> = (1..nodes.len()).filter(|&i| {
        let n = &nodes[i];
        n.is_dir == q.folders
            && (text.is_empty() || n.name.to_lowercase().contains(&text))
            && (q.category.is_empty() || category(&n.name) == q.category)
            && (ext.is_empty() || Path::new(&n.name).extension().is_some_and(|e| e.to_string_lossy().to_lowercase() == ext))
            && q.min_size.map_or(true, |v| n.size >= v)
            && q.max_size.map_or(true, |v| n.size <= v)
            && q.after.map_or(true, |v| n.modified.is_some_and(|m| m >= v))
            && q.before.map_or(true, |v| n.modified.is_some_and(|m| m <= v))
    }).collect();

    ids.sort_by(|&a, &b| {
        let (x, y) = (&nodes[a], &nodes[b]);
        let order: Ordering = match q.sort.as_str() {
            "name" => x.name.to_lowercase().cmp(&y.name.to_lowercase()),
            "modified" => x.modified.cmp(&y.modified),
            _ => x.size.cmp(&y.size),
        };
        if q.ascending { order } else { order.reverse() }
    });

    let total = ids.len();
    let hits = ids.into_iter().skip(q.page * 100).take(100).map(|id| Hit { id, item: item(nodes, id) }).collect();
    Results { total, hits }
}
