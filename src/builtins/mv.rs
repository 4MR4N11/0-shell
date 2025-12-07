pub use std::fs::{self};
use std::path::Path;
/**
 * The `mv` command moves files and directories.
 * It supports both single and multiple source files.
 * If the destination is a directory, the source files are moved into it.
 * If the destination exists and is not a directory, it is overwritten.
 */
pub fn mv(args: Vec<String>) -> i32 {
    if args.len() < 2 {
        eprintln!("mv: missing operand");
        return 1;
    }
    // All arguments except the last are source paths to move
    let sources = &args[..args.len() - 1];
    let dest = &args[args.len() - 1];
    let mut status = 0;
    let dest_path = Path::new(dest);
    // If there are multiple sources, the destination must be a directory
    if sources.len() > 1 && !dest_path.is_dir() {
        if dest_path.exists() {
            eprintln!("mv: target '{}': Not a directory", dest);
        } else {
            eprintln!("mv: target '{}': No such file or directory", dest);
        }
        return 1;
    }
    // Process each source file/directory
    for src in sources {
        let src_path = Path::new(src);
        if !src_path.exists() {
            eprintln!("mv: cannot stat '{}': No such file or directory", src);
            status = 1;
            continue;
        }
        // Determine the final destination path for this source
        let final_dest = if dest_path.is_dir() {
            if let Some(filename) = src_path.file_name() {
                dest_path.join(filename)
            } else {
                eprintln!("mv: failed to get filename from '{}'", src);
                status = 1;
                continue;
            }
        } else {
            // Destination is a file path, so use it as-is
            dest_path.to_path_buf()
        };
        if src_path == dest_path {
            eprintln!(
                "mv: '{}' and '{}' are the same file",
                src_path.display(),
                dest_path.display()
            );
            status = 1;
            continue;
        }
        if let Err(e) = fs::rename(src_path, final_dest) {
            eprintln!("mv: error moving: {}", e);
            status = 1;
        }
    }
    status
}
