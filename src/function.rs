use std::{collections::HashMap, sync::Arc};

use crate::{evaluator::{Callable, ValueType}, expression::Statement, program::{Program, Signal, Variables}};

#[derive(Debug, Clone)]
pub struct Function {
    // The name, params, and body from your Statement::Function
    pub name: String,
    pub params: Vec<String>,
    pub body: Vec<Statement>,
    // This is crucial for closures: it stores the scopes available when the function was defined
    pub closure: Vec<Variables>, 
}

impl Callable for Function {
    fn arg_count(&self) -> usize {
        self.params.len()
    }

    fn call(&self, program: &mut Program, args: Vec<ValueType>) -> Result<ValueType, ValueType> {
        let original_scopes = std::mem::replace(&mut program.scopes, self.closure.clone());

        program.scopes.push(Variables { variables: HashMap::new() });

        for (i, arg) in args.into_iter().enumerate() {
            program.scopes.last_mut().unwrap().variables.insert(self.params[i].clone(), arg);
        }

        let result = match program.execute_block(&self.body) {
            Ok(Signal::Return(value)) => Ok(value),
            Ok(_) => Ok(ValueType::Nil),
            Err(e) => Err(e),
        };

        program.scopes = original_scopes;
        result
    }
}