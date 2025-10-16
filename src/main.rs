#[allow(unused_imports)]
use std::io::{self, Write};

fn echo(strings: Vec<&str>) {
    println!("{}", strings.join(" "));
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
            "echo" => echo(args),
            _ => println!("{}: command not found", cmd),
        }
    }
}
