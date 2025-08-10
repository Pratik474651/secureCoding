use std::fs;
// removed: use std::io;
// removed: use std::path::Path;

use crate::utils;

pub fn restore_file(name: &str) -> Result<(), String> {
    let target = utils::validate_filename(name)?;
    let backup = utils::backup_name_for(name)?;

    let meta = fs::metadata(&backup).map_err(|e| format!("cannot stat backup: {e}"))?;
    if !meta.is_file() {
        return Err("backup is not a regular file".into());
    }

    fs::copy(&backup, &target).map_err(|e| format!("restore copy failed: {e}"))?;

    let file = fs::OpenOptions::new().read(true).write(true).open(&target)
        .map_err(|e| format!("open for sync failed: {e}"))?;
    file.sync_all().map_err(|e| format!("sync failed: {e}"))?;

    Ok(())
}
