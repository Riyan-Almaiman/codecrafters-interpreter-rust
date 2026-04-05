use std::collections::HashMap;

use crate::{
    evaluator::{Callable, ValueType},
    expression::{Expression, ExpressionTree, Statement},
    function::Function,
    token::{NumberType, Token},
};
pub enum Signal {
    None,
    Return(ValueType),
    Break,
    Continue,
}
#[derive(Debug, Clone)]

pub struct Variables {
    pub variables: HashMap<String, ValueType>,
}
pub struct Program {
    pub scopes: Vec<Variables>,
}
#[derive(Debug, Clone)]
struct Clock;
impl Callable for Clock {
    fn arg_count(&self) -> usize {
        0
    }
    fn name(&self) -> String { "native function".to_string() }
    fn call(&self, _program: &mut Program, _args: Vec<ValueType>) -> Result<ValueType, ValueType> {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs_f64();
        Ok(ValueType::Number(NumberType::Float(now))) // Assuming NumberType::Float exists
    }
}
impl Program {
    pub fn new() -> Self {
        let mut globals = Variables {
            variables: HashMap::new(),
        };

        globals.variables.insert(
            "clock".to_string(),
            ValueType::Callable(std::sync::Arc::new(Clock)),
        );

        Self {
            scopes: vec![globals],
        }
    }
    pub fn execute(&mut self, statement: &Statement) -> Result<Signal, ValueType> {
        match statement {
            Statement::Return { value, .. } => {
            let return_val = if let Some(expr) = value {
                self.evaluate(expr)?
            } else {
                ValueType::Nil
            };
            Ok(Signal::Return(return_val))
        }
            Statement::Function { name, params, body } => {
                let function = Function {
                    name: name.lexeme.clone(),
                    params: params.iter().map(|t| t.lexeme.clone()).collect(),
                    body: body.clone(),
                    closure: self.scopes.clone(),
                };

                self.scopes.last_mut().unwrap().variables.insert(
                    name.lexeme.clone(),
                    ValueType::Callable(std::sync::Arc::new(function)),
                );
                Ok(Signal::None)
            }
            Statement::For {
                initializer,
                condition,
                increment,
                body,
            } => {
                self.scopes.push(Variables {
                    variables: HashMap::new(),
                });

                if let Some(init) = initializer {
                    self.execute(init)?;
                }

                loop {
                    if let Some(cond) = condition {
                        let cond_val = self.evaluate(cond)?;
                        if !cond_val.get_bool() {
                            break;
                        }
                    }

                    let signal = self.execute(body)?;
                    match signal {
                        Signal::Break => break,
                        Signal::Return(_) => {
                            self.scopes.pop();
                            return Ok(signal);
                        }
                        _ => {}
                    }

                    if let Some(inc) = increment {
                        self.evaluate(inc)?;
                    }
                }

                self.scopes.pop();
                Ok(Signal::None)
            }
            Statement::While { condition, body } => {
                while self.evaluate(condition)?.get_bool() {
                    let signal = self.execute(body)?;
                    match signal {
                        Signal::Break => break,
                        Signal::Continue => continue,
                        Signal::Return(_) => return Ok(signal),
                        _ => {}
                    }
                }
                Ok(Signal::None)
            }
            Statement::If {
                condition,
                then_branch,
                else_branch,
            } => {
                let condition_val = self.evaluate(condition)?;
                if condition_val.get_bool() {
                    self.execute(then_branch)
                } else if let Some(else_stmt) = else_branch {
                    self.execute(else_stmt)
                } else {
                    Ok(Signal::None)
                }
            }
            Statement::Block(statements) => {
                self.scopes.push(Variables {
                    variables: HashMap::new(),
                });
                for s in statements {
                    let signal = self.execute(s)?;
                    if !matches!(signal, Signal::None) {
                        self.scopes.pop();
                        return Ok(signal);
                    }
                }
                self.scopes.pop();
                Ok(Signal::None)
            }
            Statement::Print(expr) => {
                let value = self.evaluate(expr)?;
                println!("{}", value.to_string());
                Ok(Signal::None)
            }
            Statement::Expression(expr) => {
                self.evaluate(expr)?;
                Ok(Signal::None)
            }
            Statement::Var { name, initializer } => {
                let value = if let Some(init) = initializer {
                    self.evaluate(init)?
                } else {
                    ValueType::Nil
                };
                self.scopes
                    .last_mut()
                    .unwrap()
                    .variables
                    .insert(name.lexeme.clone(), value);
                Ok(Signal::None)
            }
        }
    }
    pub fn execute_block(&mut self, statements: &Vec<Statement>) -> Result<Signal, ValueType> {
        self.scopes.push(Variables {
            variables: HashMap::new(),
        });

        for statement in statements {
            let signal = self.execute(statement)?;
            if !matches!(signal, Signal::None) {
                self.scopes.pop();
                return Ok(signal);
            }
        }

        self.scopes.pop();
        Ok(Signal::None)
    }
    fn get_variable(&self, name: &Token) -> Result<ValueType, ValueType> {
        for scope in self.scopes.iter().rev() {
            if let Some(value) = scope.variables.get(&name.lexeme) {
                return Ok(value.clone());
            }
        }
        Err(ValueType::String(format!(
            "Undefined variable '{}'.",
            name.lexeme
        )))
    }
}
