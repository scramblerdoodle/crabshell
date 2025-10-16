use lazy_static::lazy_static;
use std::collections::HashMap;
use std::env;
use std::fmt;
use std::fs;
use std::io::{self, Write};
use std::os::unix::fs::PermissionsExt;

type Result<T> = std::result::Result<T, ShellError>;

struct Success {
    msg: String,
}

impl Success {
    fn ok(msg: &str) -> Self {
        Success {
            msg: msg.to_string(),
        }
    }
}

impl fmt::Display for Success {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self.msg)
    }
}

struct ShellError {
    exit_code: u32,
    msg: Option<String>,
}

impl ShellError {
    fn err(exit_code: u32) -> Self {
        Self {
            exit_code,
            msg: None,
        }
    }

    fn err_msg(exit_code: u32, msg: String) -> Self {
        Self {
            exit_code,
            msg: Some(msg),
        }
    }
}

impl fmt::Display for ShellError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match &self.msg {
            Some(msg) => write!(f, "{}", msg),
            None => Ok(()),
        }
    }
}

impl From<std::io::Error> for ShellError {
    fn from(value: std::io::Error) -> Self {
        ShellError::err_msg(1, format!("{}", value))
    }
}

lazy_static! {
    static ref BUILTIN_COMMANDS: HashMap<&'static str, &'static str> = {
        let mut map = HashMap::new();
        map.insert("echo", "");
        map.insert("type", "");
        map.insert("exit", "");
        map
    };
}

fn not_found(cmd: &str) -> Result<Success> {
    Err(ShellError::err_msg(
        127,
        format!("{}: command not found", cmd),
    ))
}

fn cmd_exit(args: Vec<&str>) -> Result<Success> {
    if args.is_empty() {
        return Err(ShellError::err(1));
    }

    let exit_code = args[0].parse::<u32>().expect("Unknown exit code");
    if exit_code == 0 {
        Ok(Success::ok(""))
    } else {
        Err(ShellError::err(1))
    }
}

fn cmd_echo(args: Vec<&str>, _exit_code: u32) -> Result<Success> {
    // TODO: handle exit code for `echo $?`
    Ok(Success::ok(args.join(" ").as_str()))
}

fn cmd_type(args: &[&str], path: &[&str]) -> Result<Success> {
    if args.is_empty() {
        return Err(ShellError::err(1));
    }

    if BUILTIN_COMMANDS.contains_key(args[0]) {
        return Ok(Success::ok(
            format!("{} is a shell builtin", args[0]).as_str(),
        ));
    }

    for &dir in path {
        if let Ok(entries) = fs::read_dir(dir) {
            for entry in entries.flatten() {
                let permissions = entry.metadata()?.permissions();
                let is_executable = permissions.mode() & 0o111 != 0;
                if entry.file_type()?.is_file() && is_executable {
                    let file_name = entry.file_name().into_string().unwrap();
                    if file_name == args[0] {
                        return Ok(Success::ok(
                            format!("{} is {}", file_name, entry.path().display()).as_str(),
                        ));
                    }
                }
            }
        }
    }

    Err(ShellError::err_msg(127, format!("{}: not found", args[0])))
}

fn main() {
    let env_path = env::var("PATH").unwrap_or("".to_string());
    let path: Vec<&str> = env_path.split(":").collect();

    let mut exit_code = 0;

    loop {
        print!("$ ");
        io::stdout().flush().unwrap();

        // Wait for user input
        let mut command = String::new();
        io::stdin().read_line(&mut command).unwrap();

        let cmds: Vec<&str> = command.trim().split(' ').collect();
        let cmd = cmds[0];
        let args = cmds[1..].to_vec();

        let ret = match cmd {
            "exit" => {
                cmd_exit(args).ok();
                break;
            }
            "echo" => cmd_echo(args, exit_code),
            "type" => cmd_type(&args, &path),
            _ => not_found(cmd),
        };

        match ret {
            Ok(val) => {
                exit_code = 0;
                println!("{val}");
            }
            Err(e) => {
                exit_code = e.exit_code;
                println!("{e}");
            }
        }
    }
}
