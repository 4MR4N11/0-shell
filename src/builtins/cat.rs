pub use std::io;
use zeroize::Zeroize;

/* * The `cat` command reads files sequentially, writing them to standard output.
 * If no files are specified, it reads from standard input until EOF.
 * It handles errors gracefully, printing error messages for files that cannot be read.
 */
pub fn cat(args: Vec<String>) -> i32 {
    let mut status = 0;
    if args.is_empty() {
        let mut input = String::new();
        loop {
            match io::stdin().read_line(&mut input) {
                Ok(0) => {
                    break;
                } // EOF
                Ok(_) => print!("{}", input),
                Err(e) => {
                    eprintln!(
                        "cat: {}",
                        e.to_string()
                            .split("(os error")
                            .next()
                            .unwrap_or(&e.to_string())
                            .trim_end()
                    );
                    return 1;
                }
            }
            input.zeroize();
        }
        return 0;
    }
    for file in args {
        match std::fs::read_to_string(&file) {
            Ok(content) => print!("{}", content),
            Err(e) => {
                eprintln!(
                    "cat: {}: {}",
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
    println!();
    status
}
