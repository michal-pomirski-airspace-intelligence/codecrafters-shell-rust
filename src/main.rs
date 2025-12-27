#[allow(unused_imports)]
use std::io::{self, Write};

fn main() {
    loop {
        print!("$ ");
        io::stdout().flush().unwrap();

        let mut buf = String::new();
        io::stdin().read_line(&mut buf).unwrap_or_default();

        let command = buf.trim();
        match command {
            "exit" => break,
            _ => eprintln!("{}: command not found", command)
        }
    }
}
