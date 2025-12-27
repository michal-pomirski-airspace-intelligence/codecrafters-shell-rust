use std::os::unix::process::CommandExt;
use std::process::Command;
use crate::path::get_file_path;

const ALLOWED_COMMANDS: &[&str] = &["exit", "echo", "type"];

pub fn try_run(command: &str, args: &str) -> bool {
    match command {
        "exit" => {
            std::process::exit(0);
        },
        "echo" => {
            echo_command(args);
            true
        },
        "type" => {
            type_command(args);
            true
        },
        _ => try_run_executable(command, args)
    }
}

fn try_run_executable(command: &str, args: &str) -> bool {
    let path = get_file_path(command);
    match path {
        Some(filename) => {
            let mut command = Command::new(filename);
            let executable = command.args(args.split_whitespace());
            let _ = executable.exec();
            true
        },
        None => false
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
