#![allow(unused_variables)]
use std::env;
use std::fs;

use crate::expression::ExpressionTree;
use crate::scanner::Scanner;
use crate::token::TokenType;
mod expression;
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
    let file_contents = fs::read_to_string(filename).unwrap_or_else(|_| {
        eprintln!("Failed to read file {}", filename);
        String::new()
    });

    let mut scanner = Scanner::new(&file_contents);
    while scanner.advance() == true {}
    match command.as_str() {
        "tokenize" => {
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
        "parse" => {
            if &scanner.tokens.len() < &1 {
                                        std::process::exit(65);

            }
            let mut expression_tree = ExpressionTree::new(&scanner.tokens);

            expression_tree.parse();
            if expression_tree.expressions.len() > 0 {
                for exp in expression_tree.expressions {
                    println!("{}", exp.format_expression())
                }
            } else {
                                exit_code = 65;

                for err in expression_tree.parse_errors {
                    println!("{}", err.format())
                }
            }
                        std::process::exit(exit_code);

        }
        _ => {
            eprintln!("Unknown command: {}", command);
        }
    }
}
