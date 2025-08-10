use std::fs;
use std::io::{self, Write};

use crate::utils;

pub fn delete_file(name: &str, force: bool) -> Result<(), String> {
    let file = utils::validate_filename(name)?;

    if !force {
        // Confirm interactively (safe std::string-like handling).
        print!("Are you sure you want to delete {}? (yes/no): ", name);
        io::stdout().flush().map_err(|e| format!("flush: {e}"))?;

        let mut ans = String::new();
        io::stdin().read_line(&mut ans).map_err(|e| format!("read input: {e}"))?;
        let ans = ans.trim().to_ascii_lowercase();
        if ans != "yes" {
            return Err("delete canceled".into());
        }
    }

    fs::remove_file(&file).map_err(|e| format!("remove failed: {e}"))?;
    Ok(())
}
