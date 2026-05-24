use std::env;
#[allow(unused_imports)]
use std::io::{self, Write};
use std::os::unix::fs::PermissionsExt;
use std::process::Command;

pub fn is_executable(path: &std::path::Path) -> bool {
    path.is_file()
        && path
            .metadata()
            .map(|meta| (meta.permissions().mode() & 0o111) != 0)
            .unwrap_or(false)
}
fn find_in_path(cmd: &str) -> Option<std::path::PathBuf> {
    let Some(path_env) = env::var_os("PATH") else {
        return None;
    };
    env::split_paths(&path_env)
        .map(|dir| dir.join(cmd))
        .find(|full_path| is_executable(full_path))
}

fn main() {
    let available_types = ["type", "echo", "exit"];
    loop {
        print!("$ ");
        io::stdout().flush().unwrap();
        let mut input = String::new();
        io::stdin().read_line(&mut input).expect("Failed to read");
        let args: Vec<&str> = input.split_whitespace().collect();

        match args.as_slice() {
            [] => continue,
            [command, remaining_args @ ..] => match *command {
                "echo" => {
                    for echoword in &args[1..] {
                        print!("{} ", echoword)
                    }
                    println!();
                }
                "type" => {
                    if remaining_args.is_empty() {
                        println!("You have to provide an arugment");
                        continue;
                    }
                    if remaining_args.len() == 1 && available_types.contains(&remaining_args[0]) {
                        println!("{} is a shell builtin", remaining_args[0]);
                        continue;
                    }
                    if let Some(directory) = find_in_path(remaining_args[0]) {
                            println!("{} is {}", &remaining_args[0], directory.to_str().unwrap());
                    } else {
                        println!("{}: not found", &remaining_args[0]);
                    }
                }
                "exit" => {
                    break;
                }
                _ => {
                    if let Some(executeable) = find_in_path(command){
                        let status = Command::new(executeable).args(remaining_args).status().expect("Failed to execute process");
                        println!("{}", status);
                    }
                    else{
                        println!("{}: command not found", command);
                    }
                }
            },
        }
    }
}
