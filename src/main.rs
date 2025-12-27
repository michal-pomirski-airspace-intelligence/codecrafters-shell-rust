#[allow(unused_imports)]
use std::io::{self, Write};

fn echo(args: &str) {
    println!("{}", args);
}
fn main() {
    loop {
        print!("$ ");
        io::stdout().flush().unwrap();

        let mut buf = String::new();
        io::stdin().read_line(&mut buf).unwrap_or_default();

        let input = buf.trim();
        let (command, args) = match input.split_once(" ") {
            Some((command, rest)) => (command, rest),
            None => (input, "")
        };
        match command {
            "exit" => break,
            "echo" => echo(args),
            _ => eprintln!("{}: command not found", command)
        }
    }
}
