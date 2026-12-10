use std::{collections::HashSet, fs, path::{Path, PathBuf}, time::UNIX_EPOCH};

pub struct Planned { pub id: usize, pub path: PathBuf, pub size: u64, pub modified: Option<u64> }

/// Operating system locations that FolderAtlas never moves files out of.
pub fn is_protected(path: &Path) -> bool {
    let lower = path.to_string_lossy().to_lowercase().replace('\\', "/");
    let rest = if lower.get(1..2) == Some(":") { &lower[2..] } else { &lower[..] };
    let roots = ["/bin", "/boot", "/dev", "/etc", "/lib", "/lib64", "/proc", "/sbin", "/sys", "/usr",
                 "/windows", "/program files", "/program files (x86)", "/programdata"];
    roots.iter().any(|r| rest == *r || rest.starts_with(&format!("{r}/")))
}

/// Re-checks the file on disk right before it is moved.
pub fn validate(p: &Planned) -> Result<(), String> {
    if is_protected(&p.path) {
        return Err("This file is in a protected system location.".into());
    }
    let meta = fs::symlink_metadata(&p.path).map_err(|_| "The file is missing. Rescan to update the results.".to_string())?;
    if !meta.is_file() {
        return Err("This is no longer a regular file.".into());
    }
    let modified = meta.modified().ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map(|d| d.as_secs());
    if meta.len() != p.size || modified != p.modified {
        return Err("The file changed after the scan. Rescan before moving it.".into());
    }
    Ok(())
}

/// Requested ids that would leave no copy of an identical set, counting files already moved.
pub fn blocked(groups: &[Vec<usize>], trashed: &HashSet<usize>, requested: &[usize]) -> HashSet<usize> {
    let mut out = HashSet::new();
    for group in groups {
        let all_gone = group.iter().all(|id| trashed.contains(id) || requested.contains(id));
        if all_gone {
            out.extend(group.iter().filter(|id| requested.contains(id)));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn protects_system_paths_only() {
        assert!(is_protected(Path::new("C:\\Windows\\System32\\a.dll")));
        assert!(is_protected(Path::new("/usr/bin/ls")));
        assert!(!is_protected(Path::new("C:\\Users\\Ali\\Windows notes\\a.txt")));
        assert!(!is_protected(Path::new("/home/ali/usr/a.txt")));
    }

    #[test]
    fn never_removes_the_last_copy() {
        let groups = vec![vec![1, 2, 3]];
        assert!(blocked(&groups, &HashSet::new(), &[1, 2]).is_empty());
        assert_eq!(blocked(&groups, &HashSet::new(), &[1, 2, 3]).len(), 3);
        assert_eq!(blocked(&groups, &HashSet::from([1, 2]), &[3]), HashSet::from([3]));
    }

    #[test]
    fn rejects_changed_files() {
        let path = std::env::temp_dir().join(format!("folderatlas-clean-{}", std::process::id()));
        fs::write(&path, "abc").unwrap();
        let modified = fs::metadata(&path).unwrap().modified().unwrap().duration_since(UNIX_EPOCH).unwrap().as_secs();
        let mut plan = Planned { id: 1, path: path.clone(), size: 3, modified: Some(modified) };
        assert!(validate(&plan).is_ok());
        plan.size = 4;
        assert!(validate(&plan).is_err());
        fs::remove_file(path).unwrap();
        assert!(validate(&plan).is_err());
    }
}
