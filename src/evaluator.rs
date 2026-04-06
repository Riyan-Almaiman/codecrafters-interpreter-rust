use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;

use crate::class::Class;
use crate::environment::{EnvRef, Environment, Signal};
use crate::expression::Expression;
use crate::program::Program;
use crate::token::{NumberType, TokenType};
use crate::{class, function};

#[derive(Debug, Clone)]
pub enum ValueType {
    Number(NumberType),
    String(String),
    Boolean(bool),
    Nil,
    Error {
        line: usize,
        message: String,
    },
    Void,
    Callable(std::sync::Arc<dyn Callable>),
    Class {
        class: std::sync::Arc<Class>,
        methods: HashMap<String, function::Function>,
    },
    Instance {
        class: Arc<Class>,
        values: Rc<RefCell<HashMap<String, ValueType>>>,
    },
}
pub trait Callable: std::fmt::Debug {
    fn call(&self, program: &mut Program, args: Vec<ValueType>) -> Result<ValueType, ValueType>;
    fn arg_count(&self) -> usize;
    fn name(&self) -> String;
}
impl PartialEq for ValueType {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (ValueType::Number(a), ValueType::Number(b)) => a == b,
            (ValueType::String(a), ValueType::String(b)) => a == b,
            (ValueType::Boolean(a), ValueType::Boolean(b)) => a == b,
            (ValueType::Nil, ValueType::Nil) => true,
            (ValueType::Void, ValueType::Void) => true,
            (ValueType::Callable(a), ValueType::Callable(b)) => std::sync::Arc::ptr_eq(a, b),
            _ => false,
        }
    }
}
impl ValueType {
    pub fn is_error(&self) -> bool {
        if let ValueType::Error { .. } = self {
            true
        } else {
            false
        }
    }

    pub fn get_bool(&self) -> bool {
        match self {
            ValueType::Boolean(b) => *b,
            ValueType::Nil => false,
            _ => true,
        }
    }
    pub fn to_string(&self) -> String {
        match self {
            ValueType::Number(n) => n.to_string(),
            ValueType::String(s) => s.clone(),
            ValueType::Boolean(b) => b.to_string(),
            ValueType::Nil => "nil".to_string(),
            ValueType::Error { line, message } => {
                format!("{}\n[line {}]", message, line)
            }
            ValueType::Callable(function) => {
                format!("<fn {}>", function.name())
            }
            ValueType::Class { class, methods } => {
                format!("{}", class.name)
            }
            ValueType::Instance { class, values } => {
                format!("{} instance", class.name)
            }
            _ => panic!("cannot convert to string"),
        }
    }
}

impl Expression {
    pub fn evaluate(&self, program: &mut Program) -> Result<ValueType, ValueType> {
        match self {
            Expression::Variable { token, id } => {
                let val = if let Some(distance) = program.locals.get(&id) {
                    Environment::get_at(Rc::clone(&program.current), *distance, &token.lexeme)
                } else {
                    program.global.borrow().get(&token.lexeme)
                };
                match val {
                    Some(val) => Ok(val),
                    None => Err(ValueType::Error {
                        line: token.line,
                        message: format!("Undefined variable '{}'.", token.lexeme),
                    }),
                }
            }
            Expression::Get { object, name } => {
                let obj = object.evaluate(program)?;
                if let ValueType::Instance { class, values } = obj {
                    let map = values.borrow();

                    if let Some(val) = map.get(&name.lexeme) {
                        Ok(val.clone())
                    } else if let Some(methods) = class.methods.get(&name.lexeme) {
                        Ok(ValueType::Callable(Arc::new(methods.clone())))
                    } else {
                        Err(ValueType::Error {
                            line: name.line,
                            message: format!("Undefined property '{}'.", name.lexeme),
                        })
                    }
                } else {
                    Err(ValueType::Error {
                        line: name.line,
                        message: "Only instances have properties.".to_string(),
                    })
                }
            }
            Expression::Set {
                object,
                name,
                value,
            } => {
                let obj = object.evaluate(program)?;
                if let ValueType::Instance { values, .. } = obj {
                    let val = value.evaluate(program)?;
                    values.borrow_mut().insert(name.lexeme.clone(), val.clone());
                    Ok(val)
                } else {
                    Err(ValueType::Error {
                        line: name.line,
                        message: "Only instances have fields.".to_string(),
                    })
                }
            }
            Expression::Assignment { name, value, id } => {
                let val = value.evaluate(program)?;
                if let Some(distance) = program.locals.get(&id) {
                    let env = Environment::previous(Rc::clone(&program.current), *distance);
                    env.borrow_mut()
                        .values
                        .insert(name.lexeme.clone(), val.clone());
                    Ok(val)
                } else {
                    program
                        .global
                        .borrow_mut()
                        .values
                        .insert(name.lexeme.clone(), val.clone());
                    Ok(val)
                }
            }

            Expression::Call {
                caller, arguments, ..
            } => {
                let callee = caller.evaluate(program)?;

                let mut args = Vec::new();
                for arg in arguments {
                    args.push(arg.evaluate(program)?);
                }

                if let ValueType::Callable(function) = callee {
                    if args.len() != function.arg_count() {
                        return Err(ValueType::String(format!(
                            "Expected {} arguments but got {}.",
                            function.arg_count(),
                            args.len()
                        )));
                    }
                    function.call(program, args)
                } else if let ValueType::Class { class, methods  } = callee {
                    class.call(program, args)
                } else {
                    Err(ValueType::String("Can only call functions.".to_string()))
                }
            }

            Expression::Binary(binary) => {
                let left = binary.left.evaluate(program)?;
                let right = binary.right.evaluate(program)?;
                let op = &binary.operator;

                let result = if op.is_equality() {
                    op.use_equality(left, right)
                } else if op.is_comparison() {
                    op.use_comparison(left, right)
                } else if op.is_term() {
                    op.use_term(left, right)
                } else if op.is_factor() {
                    op.use_factor(left, right)
                } else {
                    ValueType::Error {
                        line: op.line,
                        message: "Unknown binary operator".into(),
                    }
                };

                if result.is_error() {
                    Err(result)
                } else {
                    Ok(result)
                }
            }

            Expression::Logical {
                left,
                operator,
                right,
            } => {
                let left_val = left.evaluate(program)?;
                if operator.token_type == TokenType::OR {
                    if left_val.get_bool() {
                        return Ok(left_val);
                    }
                } else {
                    if !left_val.get_bool() {
                        return Ok(left_val);
                    }
                }
                right.evaluate(program)
            }

            Expression::Unary { operator, right } => {
                let operand = right.evaluate(program)?;
                let result = operator.use_unary(operand);
                if result.is_error() {
                    Err(result)
                } else {
                    Ok(result)
                }
            }

            Expression::Literal(value) => Ok(value.clone()),
            Expression::Grouping(expr) => expr.evaluate(program),
        }
    }
}
