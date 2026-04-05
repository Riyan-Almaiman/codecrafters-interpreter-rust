use std::collections::HashMap;

use crate::{
    evaluator::ValueType,
    expression::{Expression, ExpressionTree, Statement},
};
pub enum Signal {
    None,
    Return(ValueType),
    Break,
    Continue,
}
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
    pub fn execute(&mut self, statement: &Statement) -> Result<Signal, ValueType> {
        match statement {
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
                    return self.execute(then_branch);
                } else if let Some(else_stmt) = else_branch {
                    return self.execute(else_stmt);
                }

                Ok(Signal::None)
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
}
