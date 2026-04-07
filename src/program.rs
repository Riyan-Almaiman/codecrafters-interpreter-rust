use std::{cell::RefCell, collections::HashMap, rc::Rc, sync::Arc};

use crate::{
    class::Class,
    clock::Clock,
    environment::{EnvRef, Environment, Signal},
    evaluator::ValueType,
    expression::Statement,
    function::{Function, FunctionType},
};

#[derive(Debug, Clone)]

pub struct Program {
    pub global: EnvRef,
    pub current: EnvRef,
    pub locals: HashMap<usize, usize>,
}

impl Program {
    pub fn new() -> Self {
        let global_env = Rc::new(RefCell::new(Environment::new(None, None)));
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
                inherits,
            } => {
                let mut methods = HashMap::new();
                self.current
                    .borrow_mut()
                    .values
                    .insert(name.lexeme.clone(), ValueType::Nil);

                let inherits = if let Some(inherits) = inherits {
                    let super_class = self.current.borrow().get(&inherits.lexeme);

                    if let Some(ValueType::Callable(class)) = super_class {
                        if let Some(super_class) = class.get_class() {
                            Some(Box::new((*super_class).clone()))
                        } else {
                            return Err(ValueType::Error {
                                line: inherits.line,
                                message: format!(
                                    "Superclass '{}' is not a class.",
                                    inherits.lexeme
                                ),
                            });
                        }
                    } else {
                        return Err(ValueType::Error {
                            line: inherits.line,
                            message: format!("Superclass '{}' not found.", inherits.lexeme),
                        });
                    }
                } else {
                    None
                };
                let enclosing = Rc::clone(&self.current);

                if let Some(super_class) = &inherits {
                    let super_env = Rc::new(RefCell::new(Environment::new(
                        Some(Rc::clone(&self.current)),
                        None,
                    )));

                    super_env.borrow_mut().values.insert(
                        "super".to_string(),
                        ValueType::Callable(Arc::new((**super_class).clone())),
                    );

                    self.current = super_env; 
                }
                for stmt in body {
                    if let Statement::Function {
                        name: method_name,
                        params,
                        body,
                    } = stmt
                    {
                        let function_type = if method_name.lexeme == "init" {
                            FunctionType::Initializer(method_name.lexeme.clone())
                        } else {
                            FunctionType::Method(method_name.lexeme.clone())
                        };

                        let function = Function {
                            function_type,
                            name: method_name.lexeme.clone(),
                            params: params.iter().map(|t| t.lexeme.clone()).collect(),
                            body: body.clone(),
                            closure: Rc::clone(&self.current),
                        };

                        methods.insert(method_name.lexeme.clone(), function);
                    }
                }
                    if inherits.is_some() {
                        self.current = enclosing;
                    }

                let class = Class {
                    inherits,
                    name: name.lexeme.clone(),
                    methods,
                };
                self.current
                    .borrow_mut()
                    .values
                    .insert(name.lexeme.clone(), ValueType::Callable(Arc::new(class)));
                Ok(Signal::None)
            }
            Statement::Block(statements) => {
                let block_env = Rc::new(RefCell::new(Environment::new(
                    Some(Rc::clone(&self.current)),
                    None,
                )));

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
                    function_type: FunctionType::Function(name.lexeme.clone()),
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
                self.current =
                    Rc::new(RefCell::new(Environment::new(Some(previous.clone()), None)));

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
