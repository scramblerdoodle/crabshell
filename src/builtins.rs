use crate::exec::find_in_path;
use crate::shell_result::{Result, ShellError, Success};

use lazy_static::lazy_static;
use std::collections::HashSet;

lazy_static! {
    static ref BUILTIN_COMMANDS: HashSet<&'static str> = {
        let mut map = HashSet::new();
        map.insert("echo");
        map.insert("type");
        map.insert("exit");
        map
    };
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

pub fn cmd_echo(args: Vec<&str>, _exit_code: u32) -> Result<Success> {
    // TODO: handle exit code for `echo $?`
    Ok(Success::ok_msg(args.join(" ") + "\n"))
}

pub fn cmd_type(args: &[&str], path: &[&str]) -> Result<Success> {
    if args.is_empty() {
        return Err(ShellError::err(1));
    }

    if BUILTIN_COMMANDS.contains(args[0]) {
        return Ok(Success::ok_msg(format!("{} is a shell builtin\n", args[0])));
    }

    if let Ok(local_exec) = find_in_path(args[0], path) {
        return Ok(Success::ok_msg(format!("{} is {}\n", args[0], local_exec)));
    };

    Err(ShellError::err_msg(127, format!("{}: not found", args[0])))
}
