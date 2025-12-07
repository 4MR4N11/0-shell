use crate::builtins;
use crate::init::Cmds;
use std::process::{Command, Stdio};

/**
 * Executes a command in the shell.
 */
pub fn execute(command: Cmds) -> i32 {
    match command.cmd.as_str() {
        "exit" => {
            if command.args.len() > 1 {
                eprintln!("0-shell: exit: too many arguments");
                return 1;
            }
            if command.args.len() == 1 {
                if let Ok(code) = command.args[0].parse::<i32>() {
                    return builtins::exit(code);
                } else {
                    eprintln!("0-shell: exit: invalid exit code '{}'", command.args[0]);
                    return 1;
                }
            }
            return builtins::exit(0);
        }
        "echo" => {
            return builtins::echo(command.args.clone());
        }
        "mkdir" => {
            return builtins::mkdir(command.args.clone());
        }
        "pwd" => {
            if command.args.len() > 0 {
                eprintln!("0-shell: pwd: too many arguments");
                return 1;
            }
            return builtins::pwd();
        }
        "cat" => {
            return builtins::cat(command.args.clone());
        }
        "cp" => {
            return builtins::cp(command.args.clone());
        }
        "rm" => {
            return builtins::rm(command.args.clone());
        }
        "cd" => {
            return builtins::cd(command.args.clone());
        }
        "ls" => {
            return builtins::ls(command.args.clone());
        }
        "mv" => {
            return builtins::mv(command.args.clone());
        }
        _ => {}
    }
    let status = Command::new(command.cmd.clone())
        .args(&command.args)
        .stdin(Stdio::inherit())
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .status();
    match status {
        Ok(s) => {
            if !s.success() {
                return s.code().unwrap_or(1);
            }
        }
        Err(_) => {
            eprintln!("0-shell: command not found: '{}'", command.cmd);
            return 127;
        }
    }
    0
}
