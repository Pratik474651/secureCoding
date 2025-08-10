use std::fs::{OpenOptions, symlink_metadata};
use std::io::{Write};
use std::path::Path;

#[cfg(unix)]
use std::os::unix::fs::OpenOptionsExt;

/// Append a line to logfile.txt safely (reject symlinks, set strict perms on Unix).
pub fn log_action(msg: &str) -> Result<(), String> {
    let log_path = Path::new("logfile.txt");

    // If a symlink, refuse.
    if let Ok(meta) = symlink_metadata(log_path) {
        if meta.file_type().is_symlink() {
            return Err("logfile.txt is a symlink; refusing to write".into());
        }
    }

    let mut opts = OpenOptions::new();
    opts.create(true).append(true).write(true);
    #[cfg(unix)]
    {
        // 0600: only owner can read/write
        opts.mode(0o600);
    }

    let mut file = opts.open(log_path).map_err(|e| format!("open logfile.txt: {e}"))?;

    // Minimal timestamp (seconds since epoch) without extra crates.
    let ts = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(|e| format!("time error: {e}"))?
        .as_secs();

    file.write_all(format!("[{ts}] {msg}").as_bytes())
        .map_err(|e| format!("write logfile.txt: {e}"))?;

    Ok(())
}
