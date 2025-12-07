/* * The `echo` command prints the arguments it receives to standard output.
 * If no arguments are provided, it prints an empty line.
 */
pub fn echo(args: Vec<String>) -> i32 {
    for arg in args {
        print!("{} ", arg);
    }
    println!();
    0
}
