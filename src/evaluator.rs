use crate::expression::{BinaryExpression, Expression};
use crate::program::{NULL, Program};
use crate::token::{NumberType, Token, TokenType};

#[derive(PartialEq, PartialOrd, Debug, Clone)]
pub enum ValueType {
    Number(NumberType),
    String(String),
    Boolean(bool),
    Nil,
    Error { line: usize, message: String },
    Void,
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
    pub fn evaluate(&mut self, expression: &Expression) -> ValueType {
        match expression {
            Expression::Binary(binary) => {
                let left = self.evaluate(&binary.left);
                if left.is_error() {
                    return left;
                }

                let right = self.evaluate(&binary.right);
                if right.is_error() {
                    return right;
                }

                let op = &binary.operator;

                if op.is_equality() {
                    return op.use_equality(left, right);
                }
                if op.is_comparison() {
                    return op.use_comparison(left, right);
                }
                if op.is_term() {
                    return op.use_term(left, right);
                }
                if op.is_factor() {
                    return op.use_factor(left, right);
                }

                ValueType::Error {
                    line: op.line,
                    message: "Unknown binary operator".into(),
                }
            }

            Expression::Unary { operator, right } => {
                let operand = self.evaluate(right);
                if operand.is_error() {
                    return operand;
                }
                operator.use_unary(operand)
            }

            Expression::Literal(value) => value.clone(),

            Expression::Grouping(expr) => self.evaluate(expr),

            Expression::Variable(token) => {
                for scope in self.scopes.iter().rev() {
                    if let Some(val) = scope.variables.get(&token.lexeme) {
                        return val.clone();
                    }
                }

                ValueType::Error {
                    line: token.line,
                    message: format!("Undefined variable '{}'.", token.lexeme),
                }
            }

            Expression::Assignment { name, value } => {
                let val = self.evaluate(value);
                if val.is_error() {
                    return val;
                }

                for scope in self.scopes.iter_mut().rev() {
                    if scope.variables.contains_key(&name.lexeme) {
                        scope.variables.insert(name.lexeme.clone(), val.clone());
                        return val;
                    }
                }

                ValueType::Error {
                    line: name.line,
                    message: format!("Undefined variable '{}'.", name.lexeme),
                }
            }
        }
    }
}
