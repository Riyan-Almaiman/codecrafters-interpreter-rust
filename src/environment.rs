use crate::{
    evaluator::ValueType,
    expression::{ Statement},
    token::{Token,},
};

use std::{cell::RefCell, collections::HashMap, rc::Rc, sync::Arc};

pub type EnvRef = Rc<RefCell<Environment>>;
pub enum Signal {
    None,
    Return(ValueType),
    Break,
    Continue,
}

#[derive(Debug)]
pub struct Environment {
    pub values: HashMap<String, ValueType>,
    pub stack: Vec<Statement>,
    pub outer: Option<EnvRef>,
}
impl Environment {
    pub fn new(outer: Option<EnvRef>) -> Self {
        Self {
            values: HashMap::new(),
            stack: Vec::new(),
            outer,
        }
    }
    pub fn build(&mut self, environment_statements: Vec<Statement>, self_ptr: EnvRef) -> EnvRef {
        let mut functions = Vec::new();
        let mut statements = Vec::new();
        for (index, stmt) in environment_statements.iter().enumerate() {
            match stmt {
                Statement::Function { name, params, body } => {
                    functions.push(Statement::Function {
                        name: name.clone(),
                        params: params.clone(),
                        body: body.clone(),
                    });
                }
                _ => statements.push(stmt.clone()),
            }
        }
        self.stack = statements;

        let env_ptr = self_ptr.clone();
        for fun in functions {
            if let Statement::Function { name, params, body } = fun {
                let function_obj = crate::function::Function {
                    name: name.lexeme.clone(),
                    params: params.iter().map(|t| t.lexeme.clone()).collect(),
                    body: body.clone(),
                    closure: Rc::clone(&self_ptr),
                };

                self.values.insert(
                    name.lexeme.clone(),
                    ValueType::Callable(Arc::new(function_obj)),
                );
            }
        }
        env_ptr
    }

    pub fn create_env(
        name: String,
        params: Vec<Token>,
        body: Vec<Statement>,
        parent_ptr: EnvRef,
    ) -> EnvRef {
        let function_env = Environment::new(Some(Rc::clone(&parent_ptr)));

        let self_ptr_clone: Rc<RefCell<Environment>> = Rc::new(RefCell::new(function_env));
        let environment = self_ptr_clone
            .borrow_mut()
            .build(body, self_ptr_clone.clone());

        self_ptr_clone
    }
    pub fn get(&self, name: &str) -> Option<ValueType> {
        if let Some(v) = self.values.get(name) {
            return Some(v.clone());
        }

        if let Some(outer) = &self.outer {
            return outer.borrow().get(name);
        }

        None
    }

    pub fn assign(&mut self, name: &str, value: ValueType) -> bool {
        if self.values.contains_key(name) {
            self.values.insert(name.to_string(), value);
            return true;
        }

        if let Some(outer) = &self.outer {
            return outer.borrow_mut().assign(name, value);
        }

        false
    }
}
