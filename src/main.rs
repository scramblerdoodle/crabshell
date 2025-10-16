use lazy_static::lazy_static;
use std::collections::HashMap;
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

fn cmd_echo(args: Vec<&str>) {
    println!("{}", args.join(" "));
}

fn cmd_type(args: Vec<&str>) {
    if args.is_empty() {
        return;
    }

    if BUILTIN_COMMANDS.contains_key(args[0]) {
        println!("{} is a shell builtin", args[0]);
    } else {
        println!("{}: not found", args[0]);
    }
}

fn main() {
    loop {
        print!("$ ");
        io::stdout().flush().unwrap();

        // Wait for user input
        let mut command = String::new();
        io::stdin().read_line(&mut command).unwrap();

        let cmds: Vec<&str> = command.trim().split(' ').collect();
        let cmd = cmds[0];
        let args = cmds[1..].to_vec();

        match cmd {
            "exit" => break, // TODO: add return code to exit
            "echo" => cmd_echo(args),
            "type" => cmd_type(args),
            _ => println!("{}: command not found", cmd),
        }
    }
}
