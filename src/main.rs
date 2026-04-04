#![allow(unused_variables)]
use std::env;
use std::fs;

use crate::evaluator::ValueType;
use crate::expression::ExpressionTree;
use crate::scanner::Scanner;
mod commands;
mod evaluator;
mod expression;
mod operators;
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

    let mut scanner = Scanner::new(&file_contents).scan();
    if &scanner.tokens.len() < &1 {
        std::process::exit(65);
    }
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
        }
        "parse" => {
            if &scanner.tokens.len() < &1 {
                std::process::exit(65);
            }
            let expression_tree = ExpressionTree::new(&scanner.tokens).parse();

            if let Some(expression) = expression_tree.expression {
                println!("{}", expression.format_expression())
            } else if let Some(err) = expression_tree.parse_error {
                exit_code = 65;

                eprintln!("{}", err.format())
            }
        }
        "evaluate" => {
            let expression_tree = ExpressionTree::new(&scanner.tokens).parse();
            if let Some(expression) = expression_tree.expression {
                let eval = expression.evaluate();
                match eval {
                    evaluator::ValueType::Error { .. } => {
                        eprintln!("{}", eval.to_string());

                        exit_code = 70;
                    }
                    _ => println!("{}", eval.to_string()),
                }
            } else if let Some(err) = expression_tree.parse_error {
                exit_code = 65;

                eprintln!("{}", err.format())
            }
        }
        "run" => {
            let eof = scanner.tokens.pop();
            let expressions: Vec<_> = scanner
                .tokens
                .split(|t| t.token_type == token::TokenType::SEMICOLON)
                .map(|tokens: &[token::Token]| tokens.to_vec())
                .collect();
            for exp in expressions {
                                    eprintln!("{:?}", exp);

                let exp = ExpressionTree::new(&exp).parse();
                if exp.parse_error.is_some() {
                    eprintln!("{}", exp.parse_error.unwrap().format());
                    std::process::exit(65)
                } else if exp.expression.is_some() {
                    let res = exp.expression.unwrap().evaluate();

                    match res {
                        ValueType::Error { .. } => {
                            eprintln!("{}", res.to_string());
                            std::process::exit(70)

                        },

                        _ => (),
                    }
                }
            }
        }
        _ => {
            eprintln!("Unknown command: {}", command);
        }
    }
    std::process::exit(exit_code)
}
