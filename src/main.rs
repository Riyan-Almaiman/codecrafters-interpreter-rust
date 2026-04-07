#![allow(unused_variables)]
use std::env;
use std::fs;
mod clock;
use crate::expression::ExpressionTree;
use crate::program::Program;
use crate::resolver::Resolver;
use crate::scanner::Scanner;
mod environment;
mod evaluator;
mod expression;
mod function;
mod program;
mod resolver;
mod scanner;
mod token;
mod class;
fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 3 {
        eprintln!("Usage: {} tokenize <filename>", args[0]);
        return;
    }

    let command = &args[1];
    let filename = &args[2];
    let exit_code = 0;
    let file_contents = fs::read_to_string(filename).unwrap_or_else(|e| {
        eprintln!("Failed to read file {}", e);
        String::new()
    });

    let mut program = Program::new();
    match command.as_str() {
        "tokenize" => {
            let scanner = Scanner::new(&file_contents).scan();

            if &scanner.tokens.len() < &1 {
                std::process::exit(65);
            }
            for token in &scanner.tokens {
                println!("{}", token.to_string());
            }
            if scanner.errors.len() > 0 {
                for e in scanner.errors {
                    eprintln!("{e}");
                }
                std::process::exit(65);
            }
        }
        "parse" => {
            let scanner = Scanner::new(&file_contents).scan();

            if scanner.tokens.is_empty() {
                std::process::exit(65);
            }

            let tokens = &scanner.tokens;
            let mut expressions = ExpressionTree::new(tokens);
            let expression = expressions.parse_expression();

            match expression {
                Ok(expr) => {
                    println!("{}", expr.format_expression());
                }
                Err(err) => {
                    eprintln!("{}", err.format());
                    std::process::exit(65);
                }
            }
        }
        "evaluate" => {
            let scanner = Scanner::new(&file_contents).scan();

            if scanner.tokens.is_empty() {
                std::process::exit(65);
            }
            if !scanner.errors.is_empty() {
                for e in scanner.errors {
                    eprintln!("{e}");
                }
                std::process::exit(65);
            }

            let mut tree = ExpressionTree::new(&scanner.tokens);
            let expression = tree.parse_expression();

            match expression {
                Ok(expr) => {
                    let mut program = Program::new();

                    match expr.evaluate(&mut program) {
                        Ok(value) => println!("{}", value.to_string()),
                        Err(err) => {
                            eprintln!("{}", err.to_string());
                            std::process::exit(70);
                        }
                    }
                }
                Err(err) => {
                    eprintln!("{}", err.format());
                    std::process::exit(65);
                }
            }
        }
        "run" => {
            let scanner = Scanner::new(&file_contents).scan();

            if !scanner.errors.is_empty() {
                for e in scanner.errors {
                    eprintln!("{e}");
                }
                std::process::exit(65);
            }

            let mut tree = ExpressionTree::new(&scanner.tokens);
            match tree.parse() {
                Ok(statements) => {
                    let mut resolver = Resolver::new();

                    for stmt in &statements {
                        resolver.resolve_statement(stmt);
                    }

                    program.locals = resolver.locals;

                    for stmt in statements {
                        if let Err(e) = program.execute(&stmt) {
                            eprintln!("{}", e.to_string());
                            std::process::exit(70);
                        }
                    }
                }
                Err(err) => {
                    eprintln!("{}", err.format());
                    std::process::exit(65);
                }
            }
        }
        _ => {
            eprintln!("Unknown command: {}", command);
        }
    }
    std::process::exit(exit_code)
}
