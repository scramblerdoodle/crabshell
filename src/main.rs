use std::env;
use std::io::{self, Write};

mod shell_result;

mod builtins;
use builtins::{cmd_echo, cmd_exit, cmd_type, BuiltinCommands};

mod exec;
use exec::exec;

mod navigation;
use navigation::{cmd_cd, cmd_pwd};

mod shell_io;
use shell_io::ArgParser;
use shell_result::ShellError;

fn main() -> Result<(), ShellError> {
    let env_path = env::var("PATH").unwrap_or("".to_string());
    let path: Vec<&str> = env_path.split(":").collect();

    let mut exit_code = 0;

    loop {
        print!("$ ");
        io::stdout().flush().unwrap();

        // Wait for user input
        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();

        // Parse input
        let mut parser = ArgParser::new();
        match parser.parse(input.as_str()) {
            Ok(command) => {
                let cmd = BuiltinCommands::from_parsed_args(command);

                let ret = match cmd {
                    BuiltinCommands::Exit(args) => {
                        cmd_exit(args).ok();
                        break;
                    }
                    BuiltinCommands::Echo(s) => cmd_echo(s, exit_code),
                    BuiltinCommands::Type(args) => cmd_type(args, &path),
                    BuiltinCommands::Pwd() => cmd_pwd(),
                    BuiltinCommands::Cd(arg) => cmd_cd(arg.as_str()),
                    BuiltinCommands::Exec(cmd, args) => exec(cmd, args, &path),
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
            Err(e) => println!("{e}"),
        }
    }

    if exit_code == 0 {
        Ok(())
    } else {
        Err(ShellError::err(exit_code))
    }
}
