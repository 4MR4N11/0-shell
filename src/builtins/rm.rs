pub use std::io;
use std::path::Path;

/**
 * The `rm` command removes files or directories.
 * It supports recursive deletion with the `-r` flag.
 * If a file or directory does not exist, an error message is displayed.
 */
pub fn rm(args: Vec<String>) -> i32 {
    if args.is_empty() {
        eprintln!("rm: missing operand");
        return 1;
    }
    let mut status = 0;
    let mut flag = false;
    if args.contains(&"-r".to_string()) {
        flag = true;
    }
    for file in args {
        if file == "-r" {
            continue;
        }
        match std::fs::remove_file(&file) {
            Ok(_) => {
                continue;
            }
            Err(e) if e.kind() == io::ErrorKind::NotFound => {
                eprintln!(
                    "rm: cannot remove '{}': {}",
                    file,
                    e.to_string()
                        .split("(os error")
                        .next()
                        .unwrap_or(&e.to_string())
                        .trim_end()
                );
                status = 1;
            }
            Err(e) => {
                if Path::new(&file).is_dir() && flag {
                    match std::fs::remove_dir_all(&file) {
                        Ok(_) => {
                            continue;
                        }
                        Err(e) => {
                            eprintln!(
                                "rm: cannot remove directory '{}': {}",
                                file,
                                e.to_string()
                                    .split("(os error")
                                    .next()
                                    .unwrap_or(&e.to_string())
                                    .trim_end()
                            );
                            status = 1;
                        }
                    }
                } else {
                    eprintln!(
                        "rm: cannot remove '{}': {}",
                        file,
                        e.to_string()
                            .split("(os error")
                            .next()
                            .unwrap_or(&e.to_string())
                            .trim_end()
                    );
                    status = 1;
                }
            }
        }
    }
    status
}
