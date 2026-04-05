use std::collections::HashMap;

use crate::{evaluator::ValueType, expression::{Expression, ExpressionTree}};


pub struct Program {
    pub variables: HashMap<String, ValueType>,
}

impl Program {
    pub fn new() -> Self {
        Self {
            variables: HashMap::new(),
        }
    }
    pub fn run_expression(&mut self, expression: &Expression) -> ValueType {
        println!("evaluating expression: {:?}", expression);
        let res =self.evaluate(expression);
        match res {
            ValueType::Variable { name, value, line } => {
               
                    self.variables.insert(name, *value);
                    ValueType::Void
               
            }
            _ => res,
        }
    }
    // pub fn run(&mut self) -> ValueType {
    //     for expression_tree in &self.expressions {
    //         if let Some(expression) = &expression_tree.expression {
    //             let result = expression.evaluate();
    //             if result.is_error() {
    //                 eprintln!("{}", result.to_string());
    //             }
    //         } else if let Some(err) = &expression_tree.parse_error {
    //             eprintln!("{}", err.format());
    //         }
    //     }
    //     ValueType::Nil
    // }
}

