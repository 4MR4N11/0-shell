pub use dirs_next::home_dir;

/**
 * The `cd` command changes the current working directory.
 * If no arguments are provided, it changes to the user's home directory.
 * If the specified directory does not exist, an error message is displayed.
 */
pub fn cd(args: Vec<String>) -> i32 {
    let home = &home_dir().map_or_else(|| String::from("/"), |p| p.display().to_string());
    if args.is_empty() || (args.len() == 1 && args[0] == "~") {
        match std::env::set_current_dir(home) {
            Ok(_) => {
                return 0;
            }
            Err(e) => {
                eprintln!(
                    "cd: {}: {}",
                    e.to_string()
                        .split("(os error")
                        .next()
                        .unwrap_or(&e.to_string())
                        .trim_end(),
                    home
                );
                return 1;
            }
        }
    }
    let target = &args[0];
    match std::env::set_current_dir(target) {
        Ok(_) => 0,
        Err(e) => {
            eprintln!(
                "cd: {}: {}",
                e.to_string()
                    .split("(os error")
                    .next()
                    .unwrap_or(&e.to_string())
                    .trim_end(),
                target
            );
            1
        }
    }
}
