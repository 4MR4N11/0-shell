pub use std::fs::File;
pub use std::fs::{self};
pub use std::io;
use std::path::Path;

/* * The `cp` command copies files and directories.
 * It supports both single and multiple source files.
 * If the destination is a directory, the source files are copied into it.
 * If the destination exists and is not a directory, it is overwritten.
 */
pub fn cp(args: Vec<String>) -> i32 {
    if args.len() < 2 {
        eprintln!("cp: missing file operand");
        return 1;
    }

    let sources = &args[0..args.len() - 1];
    let dest = Path::new(&args[args.len() - 1]);

    // MULTI-SOURCE CASE
    if sources.len() > 1 {
        if !dest.exists() || !dest.is_dir() {
            eprintln!("cp: target '{}' is not a directory", dest.display());
            return 1;
        }

        let mut failed = 0;
        let mut file_set: std::collections::HashSet<&Path> = std::collections::HashSet::new();

        for src in sources {
            let src_path = Path::new(src);
            if file_set.contains(src_path) {
                eprintln!("cp: '{}' specified more than once", src_path.display());
                failed = 1;
                continue;
            }
            file_set.insert(src_path);

            // Get filename
            let Some(filename) = src_path.file_name() else {
                eprintln!("cp: invalid source path '{}'", src);
                failed = 1;
                continue;
            };

            let dst_path = dest.join(filename);

            if src_path == dst_path {
                eprintln!(
                    "cp: '{}' and '{}' are the same file",
                    src_path.display(),
                    dst_path.display()
                );
                failed = 1;
                continue;
            }

            if let Err(e) = fs::copy(&src_path, &dst_path) {
                if e.kind() == io::ErrorKind::NotFound {
                    eprintln!("cp: cannot stat '{}': {}", src_path.display(), e);
                } else if File::open(&src_path).is_err() {
                    eprintln!(
                        "cp: cannot open '{}' for reading: {}",
                        src_path.display(),
                        e
                    );
                } else {
                    eprintln!(
                        "cp: cannot create regular file '{}': {}",
                        dst_path.display(),
                        e
                    );
                }
                failed = 1;
            }
        }

        return failed;
    }

    // SINGLE SOURCE CASE
    let src = Path::new(&args[0]);
    let dst = Path::new(&args[1]);

    let final_dst = if dst.is_dir() {
        match src.file_name() {
            Some(name) => dst.join(name),
            None => {
                eprintln!("cp: invalid source path '{}'", src.display());
                return 1;
            }
        }
    } else {
        dst.to_path_buf()
    };

    if src == final_dst {
        eprintln!(
            "cp: '{}' and '{}' are the same file",
            src.display(),
            final_dst.display()
        );
        return 1;
    }

    match fs::copy(&src, &final_dst) {
        Ok(_) => 0,
        Err(e) => {
            if e.kind() == io::ErrorKind::NotFound {
                eprintln!("cp: cannot stat '{}': {}", src.display(), e);
            } else if File::open(&src).is_err() {
                eprintln!("cp: cannot open '{}' for reading: {}", src.display(), e);
            } else {
                eprintln!(
                    "cp: cannot create regular file '{}': {}",
                    final_dst.display(),
                    e
                );
            }
            1
        }
    }
}
