use crate::expression::{BinaryExpression, Expression};
use crate::token::{NumberType, Token, TokenType};
use std::ops::Add;

#[derive(PartialEq, PartialOrd, Debug)]
pub enum ValueType {
    Number(NumberType),
    String(String),
    Boolean(bool),
    Expression(Expression),
    Nil,
    Error { line: usize, message: String },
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
            ValueType::Expression(_) => panic!("tried to parse expression as bool"),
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
            _ => panic!("not a string value"),
        }
    }
    pub fn add(&self, other: &ValueType) -> ValueType {
        match self {
            ValueType::Number(left) => {
                if let ValueType::Number(right) = other {
                    ValueType::Number(left.clone().add(right.clone()))
                } else {
                    panic!("cant add {} and {}", self.to_string(), other.to_string());
                }
            }
            ValueType::String(s) => {
                if let ValueType::String(right) = other {
                    ValueType::String(s.clone().add(&right))
                } else {
                    panic!("cant add {} and {}", self.to_string(), other.to_string());
                }
            }
            _ => panic!("cant add {} and {}", self.to_string(), other.to_string()),
        }
    }
    pub fn compare(&self, other: &ValueType, comparison: TokenType) -> bool {
        match self {
            ValueType::Number(left) => {
                if let ValueType::Number(right) = other {
                    let left = left.to_f64();
                    let right = right.to_f64();

                    match comparison {
                        TokenType::BANG_EQUAL => left != right,
                        TokenType::EQUAL_EQUAL => left == right,
                        TokenType::GREATER => left > right,
                        TokenType::GREATER_EQUAL => left >= right,
                        TokenType::LESS => left < right,
                        TokenType::LESS_EQUAL => left <= right,
                        _ => panic!("Invalid comparison operator"),
                    }
                } else {
                    panic!("cant add {} and {}", self.to_string(), other.to_string());
                }
            }
            ValueType::String(left) => {
                if let ValueType::String(right) = other {
                    match comparison {
                        TokenType::BANG_EQUAL => left != right,
                        TokenType::EQUAL_EQUAL => left == right,
                        TokenType::GREATER => left > right,
                        TokenType::GREATER_EQUAL => left >= right,
                        TokenType::LESS => left < right,
                        TokenType::LESS_EQUAL => left <= right,
                        _ => panic!("Invalid comparison operator"),
                    }
                } else {
                    panic!("cant add {} and {}", self.to_string(), other.to_string());
                }
            }
            _ => panic!("cant add {} and {}", self.to_string(), other.to_string()),
        }
    }
}

impl Expression {
    pub fn evaluate(&self) -> ValueType {
        let res = self.inner_eval();

        match res {
            ValueType::Expression(e) => e.evaluate(),
            _ => res,
        }
    }

    pub fn inner_eval(&self) -> ValueType {
        match self {
            Expression::Equality { expression } => {
                self.eval_binary(expression, |op, l, r| op.use_equality(l, r))
            }
            Expression::Comparison { expression } => {
                self.eval_binary(expression, |op, l, r| op.use_comparison(l, r))
            }
            Expression::Factor { expression } => {
                self.eval_binary(expression, |op, l, r| op.use_factor(l, r))
            }
            Expression::Term { expression } => {
                self.eval_binary(expression, |op, l, r| op.use_term(l, r))
            }

            Expression::Unary { unary, expression } => {
                let operand = expression.evaluate();
                if operand.is_error() {
                    return operand;
                }
                unary.use_unary(operand)
            }

            Expression::Group { expression } => expression.evaluate(),
            Expression::Primary { expression } => expression.use_primary(),
        }
    }
    pub fn eval_binary<F>(&self, expression: &BinaryExpression, f: F) -> ValueType
    where
        F: Fn(&Token, ValueType, ValueType) -> ValueType,
    {
        let left = expression.left.evaluate();
        let right = expression.right.evaluate();
        if left.is_error() {
            return left
        }
        if right.is_error() {
            return right
        }
        f(&expression.operator, left, right)
    }
}
