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
                        return Ok(Success::ok_output(format!("{}", entry.path().display())));
                    }
                }
            }
        }
    }

    not_found(cmd)
}

pub fn exec(cmd: String, args: Vec<String>, path: &[&str]) -> Result<Success> {
    match find_in_path(cmd.as_str(), path) {
        Ok(_) => {
            let command = Command::new(cmd).args(args).spawn();

            match command {
                Ok(command) => match command.wait_with_output() {
                    Ok(output) => Ok(Success::ok_output(
                        String::from_utf8_lossy(&output.stdout).into_owned(),
                    )),
                    Err(e) => Err(ShellError::from(e)),
                },
                Err(e) => Err(ShellError::from(e)),
            }
        }
        Err(e) => Err(e),
    }
}
