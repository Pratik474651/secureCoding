
use std::path::Path;

use crate::utils;

pub fn backup_file(name: &str) -> Result<(), String> {
    let src = utils::validate_filename(name)?;
    let dst = utils::backup_name_for(name)?;

    let meta = std::fs::metadata(&src).map_err(|e| format!("cannot stat source: {e}"))?;
    if !meta.is_file() {
        return Err("source is not a regular file".into());
    }

    if Path::new(&dst).exists() {
        return Err(format!("backup already exists: {}", dst.display()));
    }

    std::fs::copy(&src, &dst).map_err(|e| format!("copy failed: {e}"))?;

    let file = std::fs::OpenOptions::new().read(true).write(true).open(&dst)
        .map_err(|e| format!("open for sync failed: {e}"))?;
    file.sync_all().map_err(|e| format!("sync failed: {e}"))?;

    Ok(())
}
