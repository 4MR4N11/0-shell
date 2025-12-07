pub use std::io;
use std::path::PathBuf;

static mut PWD: Option<PathBuf> = None;
/**
 * The `pwd` command prints the current working directory.
 * If the current directory cannot be determined, it prints an error message.
 */
pub fn pwd() -> i32 {
    match std::env::current_dir() {
        Ok(path) => {
            println!("{}", path.display());
            unsafe {
                PWD = Some(path.clone());
            }
            0
        }
        Err(e) => {
            if e.kind() == io::ErrorKind::NotFound {
                unsafe {
                    match PWD {
                        Some(ref p) => {
                            println!("{}", p.display());
                            return 0;
                        }
                        None => eprintln!(
                            "pwd: {}",
                            e.to_string()
                                .split("(os error")
                                .next()
                                .unwrap_or(&e.to_string())
                                .trim_end()
                        ),
                    }
                }
            } else {
                eprintln!(
                    "pwd: {}",
                    e.to_string()
                        .split("(os error")
                        .next()
                        .unwrap_or(&e.to_string())
                        .trim_end()
                );
            }
            1
        }
    }
}
