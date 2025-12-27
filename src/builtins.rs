use crate::path::get_file_path;

const ALLOWED_COMMANDS: &[&str] = &["exit", "echo", "type"];

pub fn try_run(command: &str, args: &str) -> bool {
    match command {
        "exit" => std::process::exit(0),
        "echo" => echo_command(args),
        "type" => type_command(args),
        _ => return false,
    }
    true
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
