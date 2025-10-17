use std::env;
use std::io::{self, Write};

mod shell_result;

mod builtins;
use builtins::{cmd_echo, cmd_exit, cmd_type, BuiltinCommands};

mod exec;
use exec::exec;

mod navigation;
use navigation::{cmd_cd, cmd_pwd};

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

        let cmd = BuiltinCommands::from_input(command.as_str());

        let ret = match cmd {
            BuiltinCommands::Exit(args) => {
                cmd_exit(args).ok();
                break;
            }
            BuiltinCommands::Echo(s) => cmd_echo(s, exit_code),
            BuiltinCommands::Type(args) => cmd_type(&args, &path),
            BuiltinCommands::Pwd() => cmd_pwd(),
            BuiltinCommands::Cd(arg) => cmd_cd(arg.as_str()),
            BuiltinCommands::Exec(cmd, args) => exec(cmd, &args, &path),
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
