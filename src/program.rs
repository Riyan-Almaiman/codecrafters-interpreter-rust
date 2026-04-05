use std::collections::HashMap;

use crate::{evaluator::ValueType, expression::{Expression, ExpressionTree, Statement}};


pub struct Program {
    pub variables: HashMap<String,  ValueType>,
}
pub const NULL: ValueType = ValueType::Nil;
impl Program {
    pub fn new() -> Self {
        Self {
            variables: HashMap::new(),
        }
    }
  pub fn execute(&mut self, statement: &Statement) {
    match statement {
        Statement::Block(statements) => {
                for stmt in statements {
                    self.execute(stmt);
                }
            }
        Statement::Expression(expr) => {
            let res = self.evaluate(expr);
            if res.is_error() {
                eprintln!("{}", res.to_string());
                std::process::exit(70); 
            }
        }
        Statement::Print(expr) => {
            let value = self.evaluate(expr);
            if value.is_error() {
                eprintln!("{}", value.to_string());
                std::process::exit(70);
            }
            println!("{}", value.to_string());
        }
        Statement::Var { name, initializer } => {
            let value = if let Some(init) = initializer {
                self.evaluate(init)
            } else {
                ValueType::Nil
            };

            if value.is_error() {
                eprintln!("{}", value.to_string());
                std::process::exit(70);
            }
            
            self.variables.insert(name.lexeme.clone(), value);
        }
    }
}
}

