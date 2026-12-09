use std::{collections::{HashMap, HashSet}, fs, io::{self, Read}, path::{Path, PathBuf}, sync::atomic::{AtomicBool, Ordering}, time::Instant};

pub struct Candidate { pub id: usize, pub path: PathBuf, pub size: u64 }

/// Ids of byte-identical files, plus how many candidates could not be checked.
pub struct Found { pub groups: Vec<(u64, Vec<usize>)>, pub skipped: usize }

/// None means the file could not be read or changed since the scan.
fn hash(path: &Path, size: u64, cancel: &AtomicBool, tick: &mut impl FnMut(u64)) -> Option<blake3::Hash> {
    let stamp = || fs::symlink_metadata(path).ok().filter(|m| m.is_file() && m.len() == size)?.modified().ok();
    let before = stamp()?;
    let mut file = fs::File::open(path).ok()?;
    let mut hasher = blake3::Hasher::new();
    let mut buffer = vec![0u8; 1 << 16];
    loop {
        if cancel.load(Ordering::Relaxed) { return None; }
        match file.read(&mut buffer) {
            Ok(0) => break,
            Ok(n) => { hasher.update(&buffer[..n]); tick(n as u64); }
            Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
            Err(_) => return None,
        }
    }
    (stamp()? == before).then(|| hasher.finalize())
}

/// Returns None when cancelled. Only files sharing a size are hashed.
pub fn find(files: Vec<Candidate>, cancel: &AtomicBool, mut progress: impl FnMut(u64, u64)) -> Option<Found> {
    let mut by_size: HashMap<u64, Vec<Candidate>> = HashMap::new();
    for f in files.into_iter().filter(|f| f.size > 0) {
        by_size.entry(f.size).or_default().push(f);
    }
    by_size.retain(|_, list| list.len() > 1);
    let total: u64 = by_size.iter().map(|(size, list)| size * list.len() as u64).sum();
    let (mut done, mut last) = (0u64, Instant::now());
    let mut found = Found { groups: Vec::new(), skipped: 0 };

    for (size, list) in by_size {
        let mut by_hash: HashMap<blake3::Hash, Vec<usize>> = HashMap::new();
        let mut seen = HashSet::new(); // hard links share one file id and free no space
        for f in list {
            if cancel.load(Ordering::Relaxed) { return None; }
            let Ok(file_id) = file_id::get_file_id(&f.path) else { found.skipped += 1; continue; };
            if !seen.insert(file_id) { continue; }
            let digest = hash(&f.path, size, cancel, &mut |n| {
                done += n;
                if last.elapsed().as_millis() >= 150 {
                    progress(done.min(total), total);
                    last = Instant::now();
                }
            });
            match digest {
                Some(d) => by_hash.entry(d).or_default().push(f.id),
                None => found.skipped += 1,
            }
        }
        found.groups.extend(by_hash.into_values().filter(|ids| ids.len() > 1).map(|ids| (size, ids)));
    }
    if cancel.load(Ordering::Relaxed) { return None; }
    found.groups.sort_by_key(|(size, ids)| std::cmp::Reverse(size * (ids.len() as u64 - 1)));
    Some(found)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_contents_and_ignores_hard_links() {
        let root = std::env::temp_dir().join(format!("folderatlas-dup-{}", std::process::id()));
        fs::create_dir_all(&root).unwrap();
        for (name, body) in [("a", "same"), ("b", "same"), ("c", "diff")] {
            fs::write(root.join(name), body).unwrap();
        }
        fs::hard_link(root.join("a"), root.join("link")).unwrap();
        let files = ["a", "b", "c", "link"].iter().enumerate()
            .map(|(id, n)| Candidate { id, path: root.join(n), size: 4 }).collect();
        let found = find(files, &AtomicBool::new(false), |_, _| {}).unwrap();
        assert_eq!(found.groups, vec![(4, vec![0, 1])]);
        fs::remove_dir_all(root).unwrap();
    }
}
