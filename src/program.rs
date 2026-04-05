use std::collections::HashMap;

use crate::{evaluator::ValueType, expression::{Expression, ExpressionTree}};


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
    pub fn run_expression(&mut self, expression: &Expression) -> ValueType {
       self.evaluate(expression)
      
    }

    pub fn get_reference_value(&self, name: &String) -> Option<ValueType> {
        self.variables.get(name).cloned()   
    }
  
}

