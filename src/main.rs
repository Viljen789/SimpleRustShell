use std::env;
use std::env::join_paths;
#[allow(unused_imports)]
use std::io::{self, Write};
use std::os::unix::fs::PermissionsExt;


fn main() {
    let available_types = ["type", "echo", "exit"];
    loop {
        print!("$ ");
        io::stdout().flush().unwrap();
        let mut input = String::new();
        io::stdin().read_line(&mut input).expect("Failed to read");
        let trimmed = input.trim();
        if trimmed == "exit" {
            break;
        }
        let list: Vec<String> = input.split_whitespace().map(|s| s.to_string()).collect();
        if list[0] == "echo" {
            for echoword in &list[1..] {
                print!("{} ", echoword)
            }
            println!()
        } else if list[0] == "type" && list.len() == 2 {
            let next_type: &str = &list[1];
            if available_types.contains(&next_type) {
                println!("{} is a shell builtin", next_type);
                continue;
            }
            let mut found: bool = false;
            if let Some(path_env) = env::var_os("PATH") {
                for directory in env::split_paths(&path_env) {
                    let fullpath = directory.join(next_type);
                    if (fullpath.is_file() && (fullpath.metadata().unwrap().permissions().mode() & 0o111)!=0) {
                        found = true;
                        println!("{} is {}", next_type, fullpath.to_str().unwrap());
                        break;
                    }
                }
            }
            if found {
                continue;
            }
             else {
                println!("{}: not found", next_type)
            }
        } else {
            println!("{}: command not found", trimmed);
        }
    }
}
