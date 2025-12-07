/*
 * The `mkdir` command creates a new directory.
 * If the directory already exists, an error message is displayed.
 * If the directory cannot be created, an error message is displayed.
 */
pub fn mkdir(args: Vec<String>) -> i32 {
    let mut status = 0;
    if args.is_empty() {
        eprintln!("mkdir: missing operand");
        return 1;
    }
    for dir in args {
        match std::fs::create_dir(&dir) {
            Ok(_) => {
                continue;
            }
            Err(e) => {
                eprintln!(
                    "mkdir: cannot create directory ‘{}‘: {}",
                    dir,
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
    status
}
