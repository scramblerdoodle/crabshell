use lazy_static::lazy_static;
use std::collections::HashMap;
use std::env;
use std::fs;
use std::io::{self, Write};

lazy_static! {
    static ref BUILTIN_COMMANDS: HashMap<&'static str, &'static str> = {
        let mut map = HashMap::new();
        map.insert("echo", "");
        map.insert("type", "");
        map.insert("exit", "");
        map
    };
}

fn not_found(cmd: &str) -> Result<(), u32> {
    println!("{}: command not found", cmd);

    // TODO: make it return Err
    Ok(())
}

fn cmd_exit(args: Vec<&str>) -> Result<(), u32> {
    if args.is_empty() {
        return Err(1);
    }

    let exit_code = args[0].parse::<u32>().expect("Unknown exit code");
    if exit_code == 0 {
        Ok(())
    } else {
        Err(exit_code)
    }
}

fn cmd_echo(args: Vec<&str>) -> Result<(), u32> {
    println!("{}", args.join(" "));
    Ok(())
}

fn cmd_type(args: &[&str], path: &[&str]) -> Result<(), u32> {
    if args.is_empty() {
        return Ok(());
    }

    if BUILTIN_COMMANDS.contains_key(args[0]) {
        println!("{} is a shell builtin", args[0]);
        return Ok(());
    }
    for &dir in path {
        let paths = fs::read_dir(dir);
        match paths {
            Ok(dir_contents) => {
                for bin_path in dir_contents {
                    let bin = bin_path.as_ref().unwrap().file_name();
                    let bin_str = bin.to_str().expect("Bin path is not a valid str");

                    if bin_str == args[0] {
                        let path_str = bin_path.unwrap().path();
                        println!("{} is {}", bin_str, path_str.display());

                        return Ok(());
                    }
                }
            }
            Err(_e) => (), // TODO: handle better
        }
    }
    println!("{}: not found", args[0]);

    Ok(())
}

fn main() {
    let env_path = env::var("PATH").ok().unwrap_or("".to_string());
    let path = env_path.split(":").collect::<Vec<&str>>();

    loop {
        print!("$ ");
        io::stdout().flush().unwrap();

        // Wait for user input
        let mut command = String::new();
        io::stdin().read_line(&mut command).unwrap();

        let cmds: Vec<&str> = command.trim().split(' ').collect();
        let cmd = cmds[0];
        let args = cmds[1..].to_vec();

        let _ret = match cmd {
            "exit" => {
                cmd_exit(args).ok();
                break;
            }
            "echo" => cmd_echo(args),
            "type" => cmd_type(&args, &path),
            _ => not_found(cmd),
        };
    }
}
