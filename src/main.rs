use std::env;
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
                "exit" => {
                    break;
                }
                "echo" => {
                    for echoword in remaining_args {
                        print!("{} ", echoword);
                    }
                    println!();
                }
                "type" => {
                    if remaining_args.is_empty() {
                        println!("You have to provide an argument");
                        continue;
                    }
                    
                    let target = remaining_args[0];

                    if available_types.contains(&target) {
                        println!("{} is a shell builtin", target);
                    } else if let Some(full_path) = find_in_path(target) {
                        println!("{} is {}", target, full_path.display());
                    } else {
                        println!("{}: not found", target);
                    }
                }
                _ => {
                    if find_in_path(command).is_some() {
                        match Command::new(command).args(remaining_args).status() {
                            Ok(_) => {}
                            Err(e) => eprintln!("Failed to execute command: {}", e),
                        }
                    } else {
                        println!("{}: command not found", command);
                    }
                }
            },
        }
    }
}