use crate::exec::find_in_path;
use crate::shell_result::{Result, ShellError, Success};

use std::env;
use std::fmt;
use std::process::Command;

pub enum BuiltinCommands<'a> {
    Echo(String),
    Type(Vec<&'a str>),
    Exit(Vec<&'a str>),
    Pwd(),
    Exec(&'a str, Vec<&'a str>),
}

impl<'a> BuiltinCommands<'a> {
    pub fn from_input(input_cmd: &'a str) -> Self {
        let cmds: Vec<&str> = input_cmd.trim().split(' ').collect();
        let cmd = cmds[0];
        let args = cmds[1..].to_vec();

        match cmd {
            "echo" => Self::Echo(args.join(" ")),
            "type" => Self::Type(args),
            "pwd" => Self::Pwd(),
            "exit" => Self::Exit(args),
            _ => Self::Exec(cmd, args),
        }
    }
}

impl<'a> fmt::Display for BuiltinCommands<'a> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Self::Echo(_) => write!(f, "echo"),
            Self::Type(_) => write!(f, "type"),
            Self::Pwd() => write!(f, "pwd"),
            Self::Exit(_) => write!(f, "exit"),
            Self::Exec(cmd, _) => write!(f, "{}", cmd),
        }
    }
}

pub fn cmd_exit(args: Vec<&str>) -> Result<Success> {
    if args.is_empty() {
        return Err(ShellError::err(1));
    }

    let exit_code = args[0].parse::<u32>().expect("Unknown exit code");
    if exit_code == 0 {
        Ok(Success::ok())
    } else {
        Err(ShellError::err(1))
    }
}

pub fn cmd_echo(args: String, _exit_code: u32) -> Result<Success> {
    // TODO: handle exit code for `echo $?`
    Ok(Success::ok_msg(args + "\n"))
}

pub fn cmd_type(args: &[&str], path: &[&str]) -> Result<Success> {
    if args.is_empty() {
        return Err(ShellError::err(1));
    }

    let input_str = args.join(" ");

    match BuiltinCommands::from_input(input_str.as_str()) {
        BuiltinCommands::Exec(cmd, _args) => {
            if let Ok(local_exec) = find_in_path(cmd, path) {
                Ok(Success::ok_msg(format!("{} is {}\n", cmd, local_exec)))
            } else {
                Err(ShellError::err_msg(127, format!("{}: not found", cmd)))
            }
        }
        other => Ok(Success::ok_msg(format!("{} is a shell builtin\n", other))),
    }
}

pub fn cmd_pwd() -> Result<Success> {
    match env::current_dir() {
        Ok(path) => Ok(Success::ok_msg(path.display().to_string() + "\n")),
        Err(e) => Err(ShellError::from(e)),
    }
}
