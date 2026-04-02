#![allow(unused_variables)]
use std::env;
use std::fs;

use crate::scanner::Scanner;
mod scanner;
mod token;
fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 3 {
        eprintln!("Usage: {} tokenize <filename>", args[0]);
        return;
    }

    let command = &args[1];
    let filename = &args[2];

    match command.as_str() {
        "tokenize" => {
            eprintln!("Logs from your program will appear here!");

            let file_contents = fs::read_to_string(filename).unwrap_or_else(|_| {
                eprintln!("Failed to read file {}", filename);
                String::new()
            });
            let mut scanner = Scanner::new(&file_contents);
            while scanner.done == false {
                scanner.advance();
            }
            for token in &scanner.tokens {
                println!("{}", token.to_string());
            }
          
        }
        _ => {
            eprintln!("Unknown command: {}", command);
        }
    }
}
