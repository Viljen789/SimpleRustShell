#[allow(unused_imports)]
use std::io::{self, Write};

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
        let mut list: Vec<String> = input.split_whitespace().map(|s| s.to_string()).collect();
        println!("First word is:{}, {}", list[0], list[0] == "echo");
        if list[0] == "echo" {
            for echoword in &list[1..2] {
                print!("{} ", echoword)
            }
            println!()
        } else if list[0] == "type" && list.len() == 2 {
            let next_type: &str = &list[1];
            println!("Current next_type: {}", next_type);
            if available_types.contains(&next_type) {
                println!("{} is a shell builtin", next_type)
            } else {
                println!("{}: not found", next_type)
            }
        } else {
            println!("{}: command not found", trimmed);
        }
    }
}
