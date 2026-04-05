use crate::expression::Expression;
use crate::program::Program;
use crate::token::{NumberType, TokenType};

#[derive(Debug, Clone)]
pub enum ValueType {
    Number(NumberType),
    String(String),
    Boolean(bool),
    Nil,
    Error { line: usize, message: String },
    Void,
    Callable(std::sync::Arc<dyn Callable>),
}
pub trait Callable: Send + Sync + std::fmt::Debug {
    fn call(
        &self,
        program: &mut Program,
        arguments: Vec<ValueType>,
    ) -> Result<ValueType, ValueType>;
    fn arg_count(&self) -> usize;
}
impl PartialEq for ValueType {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (ValueType::Number(a), ValueType::Number(b)) => a == b,
            (ValueType::String(a), ValueType::String(b)) => a == b,
            (ValueType::Boolean(a), ValueType::Boolean(b)) => a == b,
            (ValueType::Nil, ValueType::Nil) => true,
            (ValueType::Void, ValueType::Void) => true,
            // Functions are equal only if they point to the same memory allocation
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
            _ => panic!("cannot convert to string"),
        }
    }
}

impl Program {
    pub fn evaluate(&mut self, expression: &Expression) -> Result<ValueType, ValueType> {
        match expression {
            Expression::Call {
                caller,
                parent,
                arguments,
            } => {
                let function_val = self.evaluate(caller)?;

                let mut args = Vec::new();
                for arg in arguments {
                    args.push(self.evaluate(arg)?);
                }

                if let ValueType::Callable(callable) = function_val {
                    if args.len() != callable.arg_count() {
                        return Err(ValueType::Error {
                            line: parent.line,
                            message: format!(
                                "Expected {} arguments but got {}.",
                                callable.arg_count(),
                                args.len()
                            ),
                        });
                    }
                    callable.call(self, args)
                } else {
                    Err(ValueType::Error {
                        line: parent.line,
                        message: "Can only call functions.".into(),
                    })
                }
            }
            Expression::Binary(binary) => {
                let left = self.evaluate(&binary.left)?;
                let right = self.evaluate(&binary.right)?;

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

            Expression::Unary { operator, right } => {
                let operand = self.evaluate(right)?;
                let result = operator.use_unary(operand);
                if result.is_error() {
                    Err(result)
                } else {
                    Ok(result)
                }
            }

            Expression::Literal(value) => Ok(value.clone()),

            Expression::Grouping(expr) => self.evaluate(expr),

            Expression::Variable(token) => {
                for scope in self.scopes.iter().rev() {
                    if let Some(val) = scope.variables.get(&token.lexeme) {
                        return Ok(val.clone());
                    }
                }
                Err(ValueType::Error {
                    line: token.line,
                    message: format!("Undefined variable '{}'.", token.lexeme),
                })
            }

            Expression::Assignment { name, value } => {
                let val = self.evaluate(value)?;
                for scope in self.scopes.iter_mut().rev() {
                    if scope.variables.contains_key(&name.lexeme) {
                        scope.variables.insert(name.lexeme.clone(), val.clone());
                        return Ok(val);
                    }
                }
                Err(ValueType::Error {
                    line: name.line,
                    message: format!("Undefined variable '{}'.", name.lexeme),
                })
            }
            Expression::Logical {
                left,
                operator,
                right,
            } => {
                let left_val = self.evaluate(left)?;

                if operator.token_type == TokenType::OR {
                    if left_val.get_bool() {
                        return Ok(left_val);
                    }
                } else {
                    if !left_val.get_bool() {
                        return Ok(left_val);
                    }
                }

                self.evaluate(right)
            }
        }
    }
}
