use crate::builtins;
use std::io;
use std::io::Write;

pub fn run() {
    loop {
        print!("$ ");
        io::stdout().flush().unwrap();

        let mut buf = String::new();
        io::stdin().read_line(&mut buf).unwrap_or_default();

        let input = buf.trim();
        let (command, args) = match input.split_once(' ') {
            Some((command, rest)) => (command, rest),
            None => (input, ""),
        };

        if builtins::try_run(command, args) {
            continue;
        }

        eprintln!("{command}: command not found");
    }
}
