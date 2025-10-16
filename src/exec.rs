use crate::shell_result::{Result, ShellError, Success};

use std::fs;
use std::os::unix::fs::PermissionsExt;

use std::process::Command;

fn not_found(cmd: &str) -> Result<Success> {
    Err(ShellError::err_msg(
        127,
        format!("{}: command not found", cmd),
    ))
}

pub fn find_in_path(cmd: &str, path: &[&str]) -> Result<Success> {
    for &dir in path {
        if let Ok(entries) = fs::read_dir(dir) {
            for entry in entries.flatten() {
                let permissions = entry.metadata()?.permissions();
                let is_executable = permissions.mode() & 0o111 != 0;
                if entry.file_type()?.is_file() && is_executable {
                    let file_name = entry.file_name().into_string().unwrap();
                    if file_name == cmd {
                        return Ok(Success::ok_msg(format!("{}", entry.path().display())));
                    }
                }
            }
        }
    }

    not_found(cmd)
}

pub fn exec(cmd: &str, args: &[&str], path: &[&str]) -> Result<Success> {
    let local_exec = find_in_path(cmd, path);

    match local_exec {
        Ok(exec) => {
            // FIXME: args are not being passed for some reason
            let result = Command::new("sh")
                .arg("-c")
                .arg(exec.msg.as_str())
                .arg(args.join(" "))
                .output();
            match result {
                Ok(output) => Ok(Success::ok_msg(
                    String::from_utf8_lossy(&output.stdout).into_owned(),
                )),
                Err(e) => Err(ShellError::from(e)),
            }
        }
        Err(e) => Err(e),
    }
}
