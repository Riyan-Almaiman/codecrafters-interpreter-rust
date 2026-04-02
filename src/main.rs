#![allow(unused_variables)]
use std::env;
use std::fs;

use crate::scanner::Scanner;
use crate::token::TokenType;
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
    let mut exit_code = 0;
    match command.as_str() {
        "tokenize" => {

            let file_contents = fs::read_to_string(filename).unwrap_or_else(|_| {
                eprintln!("Failed to read file {}", filename);
                String::new()
            });
            let mut scanner = Scanner::new(&file_contents);
            while scanner.advance() == true {
                
            }
           if scanner.errors.len() > 0 {
            exit_code = 65;
           }
            for token in &scanner.tokens {
                
                println!("{}", token.to_string());
            }
            for e in scanner.errors {
                eprintln!("{e}");
            }
            std::process::exit(exit_code);
          
        }
        _ => {
            eprintln!("Unknown command: {}", command);
        }
    }
}
