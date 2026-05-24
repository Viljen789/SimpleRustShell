#[allow(unused_imports)]
use std::io::{self, Write};

fn main() {
    // TODO: Uncomment the code below to pass the first stage
    loop {
        print!("$ ");
        io::stdout().flush().unwrap();
        let mut input = String::new();
        io::stdin().read_line(&mut input).expect("Failed to read");
        let trimmed = input.trim();
        if trimmed == "exit"{
            break;
        }
        println!("{}: command not found", trimmed);
    }
}
