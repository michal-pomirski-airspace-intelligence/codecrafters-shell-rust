use crate::path::get_file_path;
use std::process::Command;

const ALLOWED_COMMANDS: &[&str] = &["exit", "echo", "type"];

pub fn try_run(command: &str, args: &str) -> bool {
    match command {
        "exit" => {
            std::process::exit(0);
        }
        "echo" => {
            echo_command(args);
            true
        }
        "type" => {
            type_command(args);
            true
        }
        _ => try_run_executable(command, args),
    }
}

fn try_run_executable(name: &str, args: &str) -> bool {
    let path = get_file_path(name);
    match path {
        Some(_filename) => {
            let mut command = Command::new(name);
            let executable = command.args(args.split_whitespace());
            let status = executable.status();
            match status {
                Ok(_) => true,
                Err(_) => false,
            }
        }
        None => false,
    }
}

fn echo_command(args: &str) {
    println!("{args}");
}

fn type_command(args: &str) {
    if ALLOWED_COMMANDS.contains(&args) {
        println!("{args} is a shell builtin");
        return;
    }

    let executable_path = get_file_path(args);
    match executable_path {
        Some(path) => println!("{args} is {}", path.display()),
        None => eprintln!("{args} not found"),
    }
}
