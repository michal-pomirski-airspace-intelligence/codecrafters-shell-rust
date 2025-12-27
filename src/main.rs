#[allow(unused_imports)]
use std::io::{self, Write};

const ALLOWED_COMMANDS: &[&str] = &["exit", "echo", "type"];
fn echo_command(args: &str) {
    println!("{args}");
}
fn type_command(args: &str) {
    if ALLOWED_COMMANDS.contains(&args) {
        println!("{args} is a shell builtin")
    } else {
        eprintln!("{args}: not found")
    }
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
            "echo" => echo_command(args),
            "type" => type_command(args),
            _ => eprintln!("{command}: command not found")
        }
    }
}
