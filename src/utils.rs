use std::path::PathBuf;
use std::ffi::OsStr;

pub fn validate_filename(name: &str) -> Result<PathBuf, String> {
    if name.is_empty() {
        return Err("filename is empty".into());
    }
    if name.contains('/') || name.contains('\\') || name.contains("..") {
        return Err("invalid filename: must not contain '/', '\\', or '..'".into());
    }
    if name.len() > 120 {
        return Err("filename too long".into());
    }
    if std::path::Path::new(name).components().count() != 1 {
        return Err("invalid filename: must be a simple name".into());
    }
    if name == "." {
        return Err("invalid filename".into());
    }
    Ok(PathBuf::from(OsStr::new(name)))
}

pub fn backup_name_for(name: &str) -> Result<PathBuf, String> {
    // validate first, then return "<name>.bak"
    validate_filename(name)?;
    Ok(PathBuf::from(format!("{}.bak", name)))
}
