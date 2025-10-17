use crate::shell_result::{Result, ShellError, Success};
use std::env;

pub fn cmd_pwd() -> Result<Success> {
    match env::current_dir() {
        Ok(path) => Ok(Success::ok_output(path.display().to_string() + "\n")),
        Err(e) => Err(ShellError::from(e)),
    }
}

pub fn parse_cd_arg(args: Vec<String>) -> String {
    // TODO: might not be the best of ideas to default HOME="/"

    let arg = if args.is_empty() {
        env::var("HOME").unwrap_or("/".to_string())
    } else {
        args[0].to_string()
    };

    let arg = match arg.as_str() {
        "~" => env::var("HOME").unwrap_or("/".to_string()),
        "-" => {
            let currdir = cmd_pwd().unwrap().output;
            currdir.trim().to_string()
            // cd "$OLDPWD" && pwd
        }
        other => other.to_string(),
    };

    arg
}

pub fn cmd_cd(path: &str) -> Result<Success> {
    match env::set_current_dir(path) {
        Ok(_) => Ok(Success::ok()),
        Err(_) => Err(ShellError::err_msg(
            1,
            format!("cd: {path}: No such file or directory"),
        )),
    }
}
