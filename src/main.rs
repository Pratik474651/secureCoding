mod backup;
mod restore;
mod delete;
mod logging;
mod utils;

use std::env;
use std::process::exit;

fn usage() {
    eprintln!(
        "Usage:
  safe_backup backup <file>
  safe_backup restore <file>
  safe_backup delete <file> [--force]

Notes:
- <file> must be in the current directory (no paths).
- 'restore <file>' restores from <file>.bak to <file>.
- 'delete' will prompt for confirmation unless --force is provided."
    );
}

fn main() {
    if let Err(e) = real_main() {
        eprintln!("Error: {e}");
        exit(1);
    }
}

fn real_main() -> Result<(), String> {
    // Simple manual CLI parsing (no external deps).
    let mut args = env::args().skip(1).collect::<Vec<_>>();
    if args.is_empty() {
        usage();
        return Err("missing command".into());
    }

    let cmd = args.remove(0);

    match cmd.as_str() {
        "backup" => {
            if args.len() != 1 {
                usage();
                return Err("backup requires exactly 1 argument".into());
            }
            let file = &args[0];
            utils::validate_filename(file)?;
            backup::backup_file(file)?;
            logging::log_action(&format!("Performed backup for {file}\n"))?;
            println!("Backup created: {file}.bak");
        }
        "restore" => {
            if args.len() != 1 {
                usage();
                return Err("restore requires exactly 1 argument".into());
            }
            let file = &args[0];
            utils::validate_filename(file)?;
            restore::restore_file(file)?;
            logging::log_action(&format!("Performed restore for {file}\n"))?;
            println!("File restored from: {file}.bak");
        }
        "delete" => {
            if args.is_empty() || args.len() > 2 {
                usage();
                return Err("delete requires <file> and optional --force".into());
            }
            let file = &args[0];
            let force = args.get(1).map(|s| s == "--force").unwrap_or(false);

            utils::validate_filename(file)?;
            delete::delete_file(file, force)?;
            logging::log_action(&format!("Performed delete for {file}\n"))?;
            println!("Deleted: {file}");
        }
        _ => {
            usage();
            return Err("unknown command".into());
        }
    }

    Ok(())
}
