use zeroize::Zeroize;

#[derive(Debug)]
pub struct Cmds {
    pub cmd: String,
    pub args: Vec<String>,
}

impl Cmds {
    pub fn new(cmd: String, args: Vec<String>) -> Self {
        Cmds { cmd, args }
    }
}

#[derive(Debug, Clone)]
pub enum ParseError {
    UnclosedSingleQuote,
    UnclosedDoubleQuote,
}

/**
 * Parses a command string into a `Cmds` struct.
 */
pub fn parse_command(input: &str) -> Result<Cmds, ParseError> {
    let mut args = Vec::new();
    let mut current = String::new();
    let mut in_single = false;
    let mut in_double = false;
    let mut escaping = false;
    let mut parts = input.trim().split_whitespace();
    let cmd = parts.next().unwrap_or("").to_string();
    let mut chars = input.trim_start_matches(&cmd).trim().chars().peekable();
    while let Some(&c) = chars.peek() {
        match c {
            '\\' if (in_double || in_single) && !escaping => {
                escaping = true;
                chars.next();
            }
            _ if escaping => {
                current.push(match c {
                    'n' => '\n',
                    't' => '\t',
                    '\\' => '\\',
                    '"' => '"',
                    _ => c,
                });
                escaping = false;
                chars.next();
            }
            '\'' if !in_double => {
                in_single = !in_single;
                chars.next();
                if in_single && chars.peek() == Some(&'\'') {
                    args.push(String::new());
                    chars.next();
                    in_single = false;
                }
            }
            '"' if !in_single => {
                in_double = !in_double;
                chars.next();
                if in_double && chars.peek() == Some(&'"') {
                    args.push(String::new());
                    chars.next();
                    in_double = false;
                }
            }
            c if c.is_whitespace() && !in_single && !in_double => {
                if !current.is_empty() {
                    args.push(current.clone());
                    current.zeroize();
                }
                while let Some(&next) = chars.peek() {
                    if next.is_whitespace() {
                        chars.next();
                    } else {
                        break;
                    }
                }
            }
            _ => {
                current.push(c);
                chars.next();
            }
        }
    }

    if escaping {
        current.push('\\');
    }

    if in_single {
        return Err(ParseError::UnclosedSingleQuote);
    }
    if in_double {
        return Err(ParseError::UnclosedDoubleQuote);
    }

    if !current.is_empty() {
        args.push(current);
    }

    // if args.is_empty() {
    //     return Err(ParseError::EmptyInput);
    // }
    let cmds = Cmds::new(cmd, args);
    // println!("{:?}", cmds);
    Ok(cmds)
}
