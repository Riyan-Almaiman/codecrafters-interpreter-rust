use std::{cell::RefCell, collections::HashMap, rc::Rc, sync::Arc};

use crate::{
    class::Class, environment::{EnvRef, Environment, Signal}, evaluator::{Callable, ValueType}, expression::Statement, function::Function, token::NumberType
};

#[derive(Debug, Clone)]

pub struct Program {
    pub global: EnvRef,
    pub current: EnvRef,
    pub locals: HashMap<usize, usize>,
}
#[derive(Debug, Clone)]
struct Clock;
impl Callable for Clock {
    fn arg_count(&self) -> usize {
        0
    }
    fn format_name(&self) -> String {
        "<clock>".to_string()
    }
    fn name(&self) -> String {
        "native function".to_string()
    }
    fn call(&self, _program: &mut Program, _args: Vec<ValueType>) -> Result<ValueType, ValueType> {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs_f64();
        Ok(ValueType::Number(NumberType::Float(now)))
    }
}
impl Program {
    pub fn new() -> Self {
        let global_env = Rc::new(RefCell::new(Environment::new(None)));
        global_env.borrow_mut().values.insert(
            "clock".to_string(),
            ValueType::Callable(std::sync::Arc::new(Clock)),
        );
        Self {
            global: Rc::clone(&global_env),
            current: global_env,
            locals: HashMap::new(),
        }
    }

    pub fn execute(&mut self, statement: &Statement) -> Result<Signal, ValueType> {
        match statement {
            Statement::Class {
                name,
                body,
                parameters,
            } => {
           
                let mut methods = HashMap::new();
self.current.borrow_mut().values.insert(
    name.lexeme.clone(),
    ValueType::Nil,
);
                for stmt in body {
                    if let Statement::Function { name, params, body } = stmt {
                        let function = Function {
                            name: name.lexeme.clone(),
                            params: params.iter().map(|t| t.lexeme.clone()).collect(),
                            body: body.clone(),
                            closure: Rc::clone(&self.current),
                        };

                        methods.insert(name.lexeme.clone(), function);
                    }
                }
                     let class = Class {
                    name: name.lexeme.clone(),
                    methods
                };
                self.current
                    .borrow_mut()
                    .values
                    .insert(name.lexeme.clone(), ValueType::Callable(Arc::new(class)));
                Ok(Signal::None)
            }
            Statement::Block(statements) => {
                let block_env = Rc::new(RefCell::new(Environment::new(Some(Rc::clone(
                    &self.current,
                )))));

                let previous = Rc::clone(&self.current);
                self.current = block_env;

                let mut result = Ok(Signal::None);
                for s in statements {
                    let signal = self.execute(s)?;
                    if !matches!(signal, Signal::None) {
                        result = Ok(signal);
                        break;
                    }
                }

                self.current = previous;
                result
            }

            Statement::Var { name, initializer } => {
                let value = if let Some(init) = initializer {
                    init.evaluate(self)?
                } else {
                    ValueType::Nil
                };
                self.current
                    .borrow_mut()
                    .values
                    .insert(name.lexeme.clone(), value);
                Ok(Signal::None)
            }

            Statement::Function { name, params, body } => {
                let function = Function {
                    name: name.lexeme.clone(),
                    params: params.iter().map(|t| t.lexeme.clone()).collect(),
                    body: body.clone(),
                    closure: Rc::clone(&self.current),
                };

                self.current.borrow_mut().values.insert(
                    name.lexeme.clone(),
                    ValueType::Callable(std::sync::Arc::new(function)),
                );
                Ok(Signal::None)
            }

            Statement::If {
                condition,
                then_branch,
                else_branch,
            } => {
                if condition.evaluate(self)?.get_bool() {
                    self.execute(then_branch)
                } else if let Some(else_stmt) = else_branch {
                    self.execute(else_stmt)
                } else {
                    Ok(Signal::None)
                }
            }

            Statement::While { condition, body } => {
                while condition.evaluate(self)?.get_bool() {
                    let signal = self.execute(body)?;
                    match signal {
                        Signal::Break => break,
                        Signal::Return(_) => return Ok(signal),
                        _ => {}
                    }
                }
                Ok(Signal::None)
            }

            Statement::Return { value, .. } => {
                let return_val = if let Some(expr) = value {
                    expr.evaluate(self)?
                } else {
                    ValueType::Nil
                };
                Ok(Signal::Return(return_val))
            }

            Statement::Print(expr) => {
                let value = expr.evaluate(self)?;
                println!("{}", value.to_string());
                Ok(Signal::None)
            }

            Statement::Expression(expr) => {
                expr.evaluate(self)?;
                Ok(Signal::None)
            }

            Statement::For {
                initializer,
                condition,
                increment,
                body,
            } => {
                let previous = Rc::clone(&self.current);
                self.current = Rc::new(RefCell::new(Environment::new(Some(previous.clone()))));

                if let Some(init) = initializer {
                    self.execute(init)?;
                }

                let mut result = Ok(Signal::None);
                loop {
                    if let Some(cond) = condition {
                        if !cond.evaluate(self)?.get_bool() {
                            break;
                        }
                    }

                    let signal = self.execute(body)?;
                    if matches!(signal, Signal::Return(_) | Signal::Break) {
                        result = Ok(signal);
                        break;
                    }

                    if let Some(inc) = increment {
                        inc.evaluate(self)?;
                    }
                }

                self.current = previous;
                result
            }
        }
    }
}
