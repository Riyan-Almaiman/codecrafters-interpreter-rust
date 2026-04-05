use std::collections::HashMap;

use crate::{evaluator::ValueType, expression::{Expression, ExpressionTree, Statement}};

pub struct Variables {
    pub variables: HashMap<String, ValueType>,
}
pub struct Program {
    pub scopes: Vec<Variables>,
}
pub const NULL: ValueType = ValueType::Nil;
impl Program {
    pub fn new() -> Self {
        Self {
            scopes: vec![Variables {
                variables: HashMap::new(),
            }],
        }
    }
  pub fn execute(&mut self, statement: &Statement) {
    match statement {
        Statement::Block(statements) => {
                                self.scopes.push(Variables { variables: HashMap::new() });

                for stmt in statements {
                    self.execute(stmt);

                }
                self.scopes.pop();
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
            
            self.scopes.last_mut().unwrap().variables.insert(name.lexeme.clone(), value);
        }
    }
}
}

