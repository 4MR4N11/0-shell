use colored_text::Colorize;
use std::{
    env,
    io::{self, Write},
    process::exit,
    thread,
    time::Duration,
};
use zeroize::Zeroize;
mod builtins;
mod execute;
mod init;
use dirs_next::home_dir;

fn startup_animation() {
    let frames = vec![
        r#"
                    ░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░
        "#,
        r#"
                    ░░░░░▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒░░░░░░░░
        "#,
        r#"
                    ░░░░░▒▒▒▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▒▒▒▒░░░░░░░░░
        "#,
        r#"
                    ░░░░░▒▒▒▓▓▓███████████▓▓▓▒▒▒▒░░░░░░░░░░
        "#,
    ];

    let logo = r#"

    ██████╗       ███████╗██╗  ██╗███████╗██╗     ██╗
    ██╔═══██╗     ██╔════╝██║  ██║██╔════╝██║     ██║
    ██║   ██║     ███████╗███████║█████╗  ██║     ██║
    ██║   ██║     ╚════██║██╔══██║██╔══╝  ██║     ██║
    ╚██████╔╝     ███████║██║  ██║███████╗███████╗███████╗
     ╚═════╝      ╚══════╝╚═╝  ╚═╝╚══════╝╚══════╝╚══════╝
    "#;

    let welcome_lines = vec![
        "═══════════════════════════════════════════════════════════",
        "          Welcome to 0-Shell - A Custom Unix Shell          ",
        "═══════════════════════════════════════════════════════════",
        "",
        "  Authors: Hamza Boutaleb & Khalid El Amrani",
        "  Version: 1.0.0",
        "",
        "  Type 'exit' to quit | Press Ctrl+D for EOF",
        "",
        "═══════════════════════════════════════════════════════════",
    ];

    // Clear screen
    print!("\x1B[2J\x1B[1;1H");
    let _ = io::stdout().flush();

    // Loading animation
    for frame in &frames {
        print!("\x1B[2J\x1B[1;1H");
        println!("{}", frame.bright_cyan());
        let _ = io::stdout().flush();
        thread::sleep(Duration::from_millis(100));
    }

    // Display logo with color animation
    print!("\x1B[2J\x1B[1;1H");
    let _ = io::stdout().flush();

    for (i, ch) in logo.chars().enumerate() {
        if ch == '█' || ch == '╗' || ch == '╝' || ch == '╚' || ch == '╔' || ch == '║' || ch == '═' {
            print!("{}", ch.to_string().bright_cyan().bold());
        } else {
            print!("{}", ch);
        }
        if i % 20 == 0 {
            let _ = io::stdout().flush();
            thread::sleep(Duration::from_millis(2));
        }
    }
    let _ = io::stdout().flush();

    println!();
    thread::sleep(Duration::from_millis(200));

    // Display welcome message line by line
    for line in &welcome_lines {
        if line.contains("═") {
            println!("{}", line.bright_magenta().bold());
        } else if line.contains("Welcome") {
            println!("{}", line.bright_green().bold());
        } else if line.contains("Authors") {
            println!("{}", line.bright_yellow());
        } else if line.contains("Version") {
            println!("{}", line.bright_blue());
        } else if line.contains("Type") {
            println!("{}", line.white());
        } else {
            println!("{}", line);
        }
        let _ = io::stdout().flush();
        thread::sleep(Duration::from_millis(50));
    }

    println!();
    thread::sleep(Duration::from_millis(300));
}

fn main() {
    startup_animation();
    let mut last_status = 0;
    let mut input = String::new();
    let mut current_dir = String::new();
    loop {
        input.zeroize();
        current_dir.zeroize();
        match std::env::current_dir() {
            Ok(path) => {
                current_dir = path
                    .display()
                    .to_string()
                    .split("/")
                    .last()
                    .unwrap_or("")
                    .to_string()
                    .bright_cyan()
                    .bold();
            }
            Err(_) => {
                current_dir = home_dir().map_or_else(
                    || String::from("/"),
                    |p| {
                        p.display()
                            .to_string()
                            .split("/")
                            .last()
                            .unwrap_or("")
                            .to_string()
                            .bright_cyan()
                            .bold()
                    },
                );
                env::set_current_dir(home_dir().unwrap_or_else(|| {
                    eprintln!("Error: Could not get home directory");
                    exit(1);
                }))
                .expect("Failed to set current directory to home directory");
            }
        }
        if last_status != 0 {
            print!("∿ {} {} ", current_dir, "➜".red());
        } else {
            print!("∿ {} {} ", current_dir, "➜".green());
        }
        match io::stdout().flush() {
            Ok(_) => {}
            Err(e) => {
                eprintln!("Error flushing stdout: {}", e);
                exit(1);
            }
        }
        let read = io::stdin().read_line(&mut input);
        match read {
            Ok(0) => {
                return;
            }
            Ok(_) => {
                let input = input.trim();
                if input.is_empty() {
                    continue;
                }
                let command = init::parse_command(input);
                match command {
                    Ok(cmd) => {
                        if cmd.cmd == "echo" && !cmd.args.is_empty() && cmd.args[0] == "$?" {
                            println!("{}", last_status);
                            last_status = 0;
                            continue;
                        }
                        last_status = execute::execute(cmd);
                    }
                    Err(init::ParseError::UnclosedDoubleQuote) => {
                        println!("{}: {}", "Error".red(), "unclosed double quote");
                    }
                    Err(init::ParseError::UnclosedSingleQuote) => {
                        println!("{}: {}", "Error".red(), "unclosed single quote");
                    }
                }
            }
            Err(error) => {
                eprintln!("Error reading input: {}", error);
            }
        }
        // input.zeroize();
    }
}
