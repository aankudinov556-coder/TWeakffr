//! Disk cleanup: scans well-known cache/temp locations and deletes their
//! contents. Locked files are skipped silently. Roots themselves are never
//! deleted, only what is inside them.

use std::path::{Path, PathBuf};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CleanTarget {
    /// i18n: `clean.<id>.name` / `clean.<id>.desc`
    pub id: &'static str,
    /// Directories with `%VAR%` placeholders.
    pub roots: &'static [&'static str],
    /// Only files whose name matches `prefix*suffix` (case-insensitive).
    pub pattern: Option<(&'static str, &'static str)>,
    /// Requires administrator rights.
    pub admin: bool,
    /// Selected by default in the UI.
    pub default_on: bool,
}

pub const TARGETS: &[CleanTarget] = &[
    CleanTarget {
        id: "user_temp",
        roots: &["%TEMP%"],
        pattern: None,
        admin: false,
        default_on: true,
    },
    CleanTarget {
        id: "windows_temp",
        roots: &[r"%SystemRoot%\Temp"],
        pattern: None,
        admin: true,
        default_on: true,
    },
    CleanTarget {
        id: "update_cache",
        roots: &[r"%SystemRoot%\SoftwareDistribution\Download"],
        pattern: None,
        admin: true,
        default_on: true,
    },
    CleanTarget {
        id: "delivery_optimization",
        roots: &[
            r"%SystemRoot%\ServiceProfiles\NetworkService\AppData\Local\Microsoft\Windows\DeliveryOptimization\Cache",
        ],
        pattern: None,
        admin: true,
        default_on: true,
    },
    CleanTarget {
        id: "thumbnails",
        roots: &[r"%LOCALAPPDATA%\Microsoft\Windows\Explorer"],
        pattern: Some(("thumbcache_", ".db")),
        admin: false,
        default_on: false,
    },
    CleanTarget {
        id: "shader_cache",
        roots: &[
            r"%LOCALAPPDATA%\D3DSCache",
            r"%LOCALAPPDATA%\NVIDIA\DXCache",
            r"%LOCALAPPDATA%\NVIDIA\GLCache",
            r"%LOCALAPPDATA%\AMD\DxCache",
            r"%LOCALAPPDATA%\AMD\DxcCache",
            r"%LOCALAPPDATA%\Intel\ShaderCache",
        ],
        pattern: None,
        admin: false,
        default_on: false,
    },
    CleanTarget {
        id: "crash_dumps",
        roots: &[
            r"%LOCALAPPDATA%\CrashDumps",
            r"%SystemRoot%\Minidump",
            r"%ProgramData%\Microsoft\Windows\WER\ReportArchive",
            r"%ProgramData%\Microsoft\Windows\WER\ReportQueue",
        ],
        pattern: None,
        admin: true,
        default_on: true,
    },
    CleanTarget {
        id: "logs",
        roots: &[r"%SystemRoot%\Logs\CBS", r"%SystemRoot%\Panther"],
        pattern: Some(("", ".log")),
        admin: true,
        default_on: false,
    },
];

pub fn target(id: &str) -> Option<&'static CleanTarget> {
    TARGETS.iter().find(|t| t.id == id)
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ScanResult {
    pub bytes: u64,
    pub files: u64,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CleanResult {
    pub freed: u64,
    pub deleted: u64,
    pub skipped: u64,
}

fn matches(name: &str, pattern: Option<(&str, &str)>) -> bool {
    match pattern {
        None => true,
        Some((prefix, suffix)) => {
            let n = name.to_ascii_lowercase();
            n.starts_with(&prefix.to_ascii_lowercase())
                && n.ends_with(&suffix.to_ascii_lowercase())
        }
    }
}

/// Resolves the roots of a target with `expand` (usually
/// `System::expand_env`), dropping unresolved placeholders.
pub fn resolve_roots(t: &CleanTarget, expand: impl Fn(&str) -> String) -> Vec<PathBuf> {
    t.roots
        .iter()
        .map(|r| expand(r))
        .filter(|r| !r.contains('%'))
        .map(PathBuf::from)
        .collect()
}

pub fn scan(roots: &[PathBuf], pattern: Option<(&str, &str)>) -> ScanResult {
    let mut res = ScanResult::default();
    for root in roots {
        walk(root, pattern, &mut |_, len| {
            res.bytes += len;
            res.files += 1;
        });
    }
    res
}

fn walk(dir: &Path, pattern: Option<(&str, &str)>, f: &mut dyn FnMut(&Path, u64)) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let Ok(ft) = entry.file_type() else { continue };
        let path = entry.path();
        if ft.is_symlink() {
            continue; // never follow links/junctions out of the cache dir
        }
        if ft.is_dir() {
            if pattern.is_none() {
                walk(&path, pattern, f);
            }
        } else if ft.is_file() && matches(&entry.file_name().to_string_lossy(), pattern) {
            let len = entry.metadata().map(|m| m.len()).unwrap_or(0);
            f(&path, len);
        }
    }
}

/// Deletes matching files below the roots, then removes empty
/// subdirectories (never the roots themselves).
pub fn clean(roots: &[PathBuf], pattern: Option<(&str, &str)>) -> CleanResult {
    let mut res = CleanResult::default();
    for root in roots {
        walk(root, pattern, &mut |path, len| match std::fs::remove_file(path) {
            Ok(()) => {
                res.freed += len;
                res.deleted += 1;
            }
            Err(_) => res.skipped += 1,
        });
        if pattern.is_none() {
            remove_empty_dirs(root, true);
        }
    }
    res
}

fn remove_empty_dirs(dir: &Path, is_root: bool) -> bool {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return false;
    };
    let mut empty = true;
    for entry in entries.flatten() {
        let Ok(ft) = entry.file_type() else {
            empty = false;
            continue;
        };
        if ft.is_dir() && !ft.is_symlink() {
            if !remove_empty_dirs(&entry.path(), false) {
                empty = false;
            }
        } else {
            empty = false;
        }
    }
    if empty && !is_root {
        std::fs::remove_dir(dir).is_ok()
    } else {
        false
    }
}

pub fn format_bytes(bytes: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    let mut v = bytes as f64;
    let mut u = 0;
    while v >= 1024.0 && u < UNITS.len() - 1 {
        v /= 1024.0;
        u += 1;
    }
    if u == 0 {
        format!("{bytes} B")
    } else {
        format!("{v:.1} {}", UNITS[u])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn make_tree(root: &Path) {
        fs::create_dir_all(root.join("a/b")).unwrap();
        fs::write(root.join("x.tmp"), vec![0u8; 100]).unwrap();
        fs::write(root.join("a/y.tmp"), vec![0u8; 50]).unwrap();
        fs::write(root.join("a/b/z.log"), vec![0u8; 25]).unwrap();
    }

    #[test]
    fn scan_counts_everything() {
        let dir = tempfile::tempdir().unwrap();
        make_tree(dir.path());
        let r = scan(&[dir.path().to_path_buf()], None);
        assert_eq!(r, ScanResult { bytes: 175, files: 3 });
    }

    #[test]
    fn clean_deletes_contents_but_keeps_root() {
        let dir = tempfile::tempdir().unwrap();
        make_tree(dir.path());
        let r = clean(&[dir.path().to_path_buf()], None);
        assert_eq!(r.freed, 175);
        assert_eq!(r.deleted, 3);
        assert!(dir.path().exists());
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 0);
    }

    #[test]
    fn pattern_only_matches_top_level_files() {
        let dir = tempfile::tempdir().unwrap();
        make_tree(dir.path());
        fs::write(dir.path().join("thumbcache_256.db"), vec![0u8; 10]).unwrap();
        fs::write(dir.path().join("iconcache_256.db"), vec![0u8; 10]).unwrap();
        let roots = [dir.path().to_path_buf()];
        let pat = Some(("thumbcache_", ".db"));
        assert_eq!(scan(&roots, pat), ScanResult { bytes: 10, files: 1 });
        let r = clean(&roots, pat);
        assert_eq!(r.deleted, 1);
        assert!(dir.path().join("iconcache_256.db").exists());
        assert!(dir.path().join("a/y.tmp").exists());
    }

    #[test]
    fn missing_roots_are_fine() {
        let r = scan(&[PathBuf::from("/definitely/not/here")], None);
        assert_eq!(r, ScanResult::default());
        let c = clean(&[PathBuf::from("/definitely/not/here")], None);
        assert_eq!(c, CleanResult::default());
    }

    #[cfg(unix)]
    #[test]
    fn symlinks_are_not_followed() {
        let outside = tempfile::tempdir().unwrap();
        fs::write(outside.path().join("precious.txt"), b"keep me").unwrap();
        let dir = tempfile::tempdir().unwrap();
        std::os::unix::fs::symlink(outside.path(), dir.path().join("link")).unwrap();
        clean(&[dir.path().to_path_buf()], None);
        assert!(outside.path().join("precious.txt").exists());
    }

    #[test]
    fn unresolved_placeholders_are_dropped() {
        let t = target("shader_cache").unwrap();
        let roots = resolve_roots(t, |s| s.to_owned());
        assert!(roots.is_empty());
        let roots = resolve_roots(t, |s| s.replace("%LOCALAPPDATA%", "/tmp/la"));
        assert_eq!(roots.len(), t.roots.len());
    }

    #[test]
    fn bytes_formatting() {
        assert_eq!(format_bytes(0), "0 B");
        assert_eq!(format_bytes(1023), "1023 B");
        assert_eq!(format_bytes(1536), "1.5 KB");
        assert_eq!(format_bytes(5 * 1024 * 1024 * 1024), "5.0 GB");
    }

    #[test]
    fn target_ids_unique() {
        let mut ids: Vec<_> = TARGETS.iter().map(|t| t.id).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), TARGETS.len());
    }
}
