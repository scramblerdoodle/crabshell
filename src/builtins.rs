use crate::exec::find_in_path;
use crate::navigation::parse_cd_arg;
use crate::shell_result::{Result, ShellError, Success};

use std::fmt;

pub enum BuiltinCommands {
    Echo(Vec<String>),
    Type(Vec<String>),
    Exit(Vec<String>),
    Pwd(),
    Cd(String),
    Exec(String, Vec<String>),
}

impl BuiltinCommands {
    pub fn from_parsed_args(input_cmd: Vec<String>) -> Self {
        let cmd = input_cmd[0].clone();
        let args = input_cmd[1..].to_vec();

        match cmd.as_str() {
            "echo" => Self::Echo(args),
            "type" => Self::Type(args),
            "pwd" => Self::Pwd(),
            "cd" => Self::Cd(parse_cd_arg(args)),
            "exit" => Self::Exit(args),
            _ => Self::Exec(cmd, args),
        }
    }
}

impl fmt::Display for BuiltinCommands {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Self::Echo(_) => write!(f, "echo"),
            Self::Type(_) => write!(f, "type"),
            Self::Pwd() => write!(f, "pwd"),
            Self::Cd(_) => write!(f, "cd"),
            Self::Exit(_) => write!(f, "exit"),
            Self::Exec(cmd, _) => write!(f, "{}", cmd),
        }
    }
}

pub fn cmd_exit(args: Vec<String>, exit_code: i32) -> Result<Success> {
    if args.is_empty() {
        return Err(ShellError::err(exit_code));
    }

    let exit_code = args[0].parse::<i32>().expect("Unknown exit code");
    if exit_code == 0 {
        Ok(Success::ok())
    } else {
        Err(ShellError::err(1))
    }
}

pub fn cmd_echo(args: Vec<String>, _exit_code: i32) -> Result<Success> {
    // TODO: handle exit code for `echo $?`
    Ok(Success::ok_output(args.join(" ") + "\n"))
}

pub fn cmd_type(args: Vec<String>, path: &[&str]) -> Result<Success> {
    if args.is_empty() {
        return Err(ShellError::err(1));
    }

    match BuiltinCommands::from_parsed_args(args) {
        BuiltinCommands::Exec(cmd, _args) => {
            if let Ok(local_exec) = find_in_path(cmd.as_str(), path) {
                Ok(Success::ok_output(format!("{} is {}\n", cmd, local_exec)))
            } else {
                Err(ShellError::err_msg(127, format!("{}: not found", cmd)))
            }
        }
        other => Ok(Success::ok_output(format!(
            "{} is a shell builtin\n",
            other
        ))),
    }
}
