/**
 * The `exit` command terminates the shell with the specified exit code.
 * If no code is provided, it defaults to 0.
 */
pub fn exit(code: i32) -> i32 {
    std::process::exit(code);
}
