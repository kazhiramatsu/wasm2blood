//! Keeps build caches from growing without bound. Cargo never removes outdated artifacts itself.

use crate::{Result, tools::Tools};
use std::{fs, os::unix::fs::MetadataExt, path::Path};

/// A full build of everything takes about a tenth of this, so a cache this large is mostly outdated files,
/// and rebuilding after a cleanup takes well under a minute.
const CARGO_LIMIT: u64 = 2 << 30;
const BLOOD_LIMIT: u64 = 1 << 30;

/// Empties each cache that has outgrown its limit. Measurements in `target/kpi` are results, not cache, and stay.
pub fn trim(tools: &Tools) -> Result<()> {
    let target = tools.root.join("target");
    if size(&target) > CARGO_LIMIT {
        for entry in fs::read_dir(&target)?.flatten() {
            if entry.file_name() != "kpi" {
                remove(&entry.path())?;
            }
        }
    }
    let blood = tools.dir.join("home/.cache");
    if size(&blood) > BLOOD_LIMIT {
        remove(&blood)?;
    }
    Ok(())
}

fn remove(path: &Path) -> Result<()> {
    eprintln!("cache too large, removing {}", path.display());
    if path.is_dir() {
        fs::remove_dir_all(path)?
    } else {
        fs::remove_file(path)?
    }
    Ok(())
}

/// Disk space used below `path`, without following links.
fn size(path: &Path) -> u64 {
    let Ok(meta) = fs::symlink_metadata(path) else { return 0 };
    let below = if meta.is_dir() { fs::read_dir(path).map_or(0, |d| d.flatten().map(|e| size(&e.path())).sum()) } else { 0 };
    meta.blocks() * 512 + below
}
