use std::{cell::RefCell, rc::Rc};

use crate::{
    environment::{EnvRef, Environment, Signal},
    evaluator::{Callable, ValueType},
    expression::Statement,
    program::Program,
};
#[derive(Debug, Clone)]
pub enum FunctionType {
    Function(String),
    Method(String),
    Initializer(String),
    Class(String),
}
#[derive(Debug, Clone)]
pub struct Function {
    pub name: String,
    pub params: Vec<String>,
    pub body: Vec<Statement>,
    pub closure: EnvRef,
    pub function_type: FunctionType,
}

impl Callable for Function {
    fn arg_count(&self) -> usize {
        self.params.len()
    }
    fn name(&self) -> String {
        self.name.clone()
    }
    fn format_name(&self) -> String {
        format!("<fn {}>", self.name)
    }
    fn bind(&self, instance: ValueType) -> Function {
        let env = Rc::new(RefCell::new(Environment::new(Some(Rc::clone(
            &self.closure,
        )), Some(self.function_type.clone()))));
        env.borrow_mut().values.insert("this".to_string(), instance.clone());
        

        Function {
            name: self.name.clone(),
            params: self.params.clone(),
            body: self.body.clone(),
            closure: env,
            function_type: self.function_type.clone(),
        }
    }
    fn call(&self, program: &mut Program, args: Vec<ValueType>) -> Result<ValueType, ValueType> {
        let call_env = Rc::new(RefCell::new(Environment::new(Some(Rc::clone(
            &self.closure,
        )), Some(self.function_type.clone()))));

        for (i, param_name) in self.params.iter().enumerate() {
            call_env
                .borrow_mut()
                .values
                .insert(param_name.clone(), args[i].clone());
        }

        let previous_env = Rc::clone(&program.current);
        program.current = call_env;

        let mut result = Ok(ValueType::Nil);
        for stmt in &self.body {
            match program.execute(stmt) {
                Ok(Signal::Return(val)) => {
                       program.current = previous_env.clone();
                    if matches!(self.function_type, FunctionType::Initializer(_)) {
                        return Ok(
                            Environment::get_at(Rc::clone(&self.closure), 0, "this").unwrap()
                        );
                    }

                    return Ok(val);
                }
                Err(e) => {
                    result = Err(e);
                    break;
                }
                _ => {}
            }
        }
        if matches!(self.function_type, FunctionType::Initializer(_)) {
                program.current = previous_env; 
            return Ok(Environment::get_at(
                Rc::clone(&self.closure),
                0,
                "this"
            ).unwrap());
}
        program.current = previous_env;
        result
    }
}
