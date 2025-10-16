#[allow(unused_imports)]
use std::io::{self, Write};

fn main() {
    loop {
        print!("$ ");
        io::stdout().flush().unwrap();

        // Wait for user input
        let mut command = String::new();
        io::stdin().read_line(&mut command).unwrap();

        let cmd = command.trim();

        match cmd {
            "exit 0" => break,
            _ => (),
        }

        println!("{}: command not found", cmd);
    }
}
