use std::env;
use std::io::{self, Write};

mod shell_result;

mod builtins;
use builtins::{cmd_echo, cmd_exit, cmd_type};

mod exec;
use exec::exec;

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
            _ => exec(cmd, &args, &path),
        };

        match ret {
            Ok(val) => {
                exit_code = 0;
                print!("{val}");
            }
            Err(e) => {
                exit_code = e.exit_code;
                println!("{e}");
            }
        }
    }
}
