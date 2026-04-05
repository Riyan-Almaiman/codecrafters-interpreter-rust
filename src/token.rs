use crate::evaluator::ValueType;
use crate::expression::{BinaryExpression, ParseError};
use std::cmp::{Ordering, PartialEq, PartialOrd};
use std::num::{ParseFloatError, ParseIntError};
use std::ops::Add;

#[derive(Debug, Clone, PartialEq, PartialOrd)]

pub enum TokenType {
    // Single-character tokens.
    LEFT_PAREN,
    RIGHT_PAREN,
    LEFT_BRACE,
    RIGHT_BRACE,
    COMMA,
    DOT,
    MINUS,
    PLUS,
    SEMICOLON,
    SLASH,
    STAR,

    // One or two character tokens.
    BANG,
    BANG_EQUAL,
    EQUAL,
    EQUAL_EQUAL,
    GREATER,
    GREATER_EQUAL,
    LESS,
    LESS_EQUAL,
    // Literals.
    IDENTIFIER,
    STRING,
    NUMBER(NumberType),

    // Keywords.
    AND,
    CLASS,
    ELSE,
    FALSE,
    FUN,
    FOR,
    IF,
    NIL,
    OR,
    PRINT,
    RETURN,
    SUPER,
    THIS,
    TRUE,
    VAR,
    WHILE,

    EOF,
}
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub enum NumberType {
    Int(isize),
    Float(f64),
}

#[derive(Debug, Clone, PartialEq, PartialOrd)]
pub struct Token {
    pub(crate) token_type: TokenType,
    pub lexeme: String,
    pub literal: String,
    pub line: usize,
}
pub struct ComparisonResult {}
impl NumberType {
    pub fn to_string(&self) -> String {
        match self {
            NumberType::Int(i) => i.to_string(),
            NumberType::Float(f) => f.to_string(),
        }
    }
    pub(crate) fn to_f64(&self) -> f64 {
        match self {
            NumberType::Int(i) => *i as f64,
            NumberType::Float(f) => *f,
        }
    }

    pub fn add(self, other: Self) -> Self {
        match (self, other) {
            (NumberType::Int(a), NumberType::Int(b)) => NumberType::Int(a + b),

            (NumberType::Float(a), NumberType::Float(b)) => NumberType::Float(a + b),

            (NumberType::Int(a), NumberType::Float(b)) => NumberType::Float(a as f64 + b),
            (NumberType::Float(a), NumberType::Int(b)) => NumberType::Float(a + b as f64),
        }
    }
    pub fn sub(self, other: Self) -> Self {
        match (self, other) {
            (NumberType::Int(a), NumberType::Int(b)) => NumberType::Int(a - b),

            (NumberType::Float(a), NumberType::Float(b)) => NumberType::Float(a - b),

            (NumberType::Int(a), NumberType::Float(b)) => NumberType::Float(a as f64 - b),
            (NumberType::Float(a), NumberType::Int(b)) => NumberType::Float(a - b as f64),
        }
    }
    pub fn mult(self, other: Self) -> Self {
        match (self, other) {
            (NumberType::Int(a), NumberType::Int(b)) => NumberType::Int(a * b),

            (NumberType::Float(a), NumberType::Float(b)) => NumberType::Float(a * b),

            (NumberType::Int(a), NumberType::Float(b)) => NumberType::Float(a as f64 * b),
            (NumberType::Float(a), NumberType::Int(b)) => NumberType::Float(a * b as f64),
        }
    }
    pub fn div(self, other: Self) -> Self {
        match (self, other) {
            (NumberType::Int(a), NumberType::Int(b)) => NumberType::Float(a as f64 / b as f64),

            (NumberType::Float(a), NumberType::Float(b)) => NumberType::Float(a / b),

            (NumberType::Int(a), NumberType::Float(b)) => NumberType::Float(a as f64 / b),
            (NumberType::Float(a), NumberType::Int(b)) => NumberType::Float(a / b as f64),
        }
    }
}

impl Token {
    pub fn to_string(&self) -> String {
        match &self.token_type {
            TokenType::NUMBER(i) => format!("NUMBER {} {}", self.lexeme, self.literal),
            _ => format!("{:?} {} {}", self.token_type, self.lexeme, self.literal),
        }
    }

    pub fn get_number(&self) -> NumberType {
        match &self.token_type {
            TokenType::NUMBER(num) => num.clone(),
            _ => panic!("not a number"),
        }
    }

    pub fn match_identifier(s: &str) -> TokenType {
        match s {
            "and" => TokenType::AND,
            "class" => TokenType::CLASS,
            "else" => TokenType::ELSE,
            "false" => TokenType::FALSE,
            "for" => TokenType::FOR,
            "fun" => TokenType::FUN,
            "if" => TokenType::IF,
            "nil" => TokenType::NIL,
            "or" => TokenType::OR,
            "print" => TokenType::PRINT,
            "return" => TokenType::RETURN,
            "super" => TokenType::SUPER,
            "this" => TokenType::THIS,
            "true" => TokenType::TRUE,
            "var" => TokenType::VAR,
            "while" => TokenType::WHILE,
            _ => TokenType::IDENTIFIER,
        }
    }
    // pub fn eval(&self, first: ValueType, second: Option<ValueType>) -> ValueType {
    //     if self.is_equality() {
    //         return self.use_equality(first, second.unwrap())
    //     }
    //     if self.is_comparison(){
    //         return self.use_comparison(first, second.unwrap())
    //     }
    //     if self.is_term() {
    //         return self.use_term(first, second.unwrap())
    //     }
    //     if self.is_factor() {
    //         return self.use_factor(first, second.unwrap())
    //     }
    //     if self.is_unary() {
    //         return self.use_unary(first)
    //     }
    //     if self.is_primary() {
    //        return  self.use_primary()
    //     }
    //     panic!()
    // }
    pub fn is_primary(&self) -> bool {
        let op = match self.token_type {
            TokenType::NUMBER(_) => &self.lexeme,
            TokenType::STRING => &self.lexeme,
            TokenType::TRUE => &self.lexeme,
            TokenType::FALSE => &self.lexeme,
            TokenType::NIL => &self.lexeme,
            _ => return false,
        };

        true
    }
  
    pub fn use_primary(&self) -> ValueType {
        match &self.token_type {
            TokenType::NUMBER(n) => ValueType::Number(n.clone()),
            TokenType::STRING => ValueType::String(self.literal.clone()),
            TokenType::TRUE => ValueType::Boolean(true),
            TokenType::FALSE => ValueType::Boolean(false),
            TokenType::NIL => ValueType::Nil,
            _ => panic!("not a literal type"),
        }
    }
    pub fn is_unary(&self) -> bool {
        let op = match self.token_type {
            TokenType::MINUS => &self.lexeme,
            TokenType::BANG => &self.lexeme,

            _ => return false,
        };

        true
    }
    pub fn use_unary(&self, operand: ValueType) -> ValueType {
        match self.token_type {
            TokenType::MINUS => match operand {
                ValueType::Number(n) => match n {
                    NumberType::Int(i) => ValueType::Number(NumberType::Int(-i)),
                    NumberType::Float(f) => ValueType::Number(NumberType::Float(-f)),
                },
                _ => ValueType::Error {
                    message: "Operand must be a number.".to_string(),
                    line: self.line,
                },
            },
            TokenType::BANG => ValueType::Boolean(!operand.get_bool()),

            _ => panic!("cannot use unary operator"),
        }
    }
    pub fn is_equality(&self) -> bool {
        let op = match self.token_type {
            TokenType::BANG_EQUAL => &self.lexeme,
            TokenType::EQUAL_EQUAL => &self.lexeme,
            TokenType::EQUAL => &self.lexeme,

            _ => return false,

        };

        true
    }
    pub fn use_equality(&self, first_arg: ValueType, second_arg: ValueType) -> ValueType {
   
        match self.token_type {
            TokenType::BANG_EQUAL => ValueType::Boolean(first_arg != second_arg),
            TokenType::EQUAL_EQUAL => ValueType::Boolean(first_arg == second_arg),
            TokenType::EQUAL => {
                    if !first_arg.is_variable() {
                        return ValueType::Error{message: "Invalid variable assignment.".to_string(), line: self.line}
                    }
                    let value = if second_arg.is_variable() {
                        second_arg.get_variable_value()
                    } else {
                        &second_arg
                    };
                  return ValueType::Variable{name: first_arg.get_variable_name().to_string(), value: Box::new(value.clone()), line: self.line}

            },
            _ => panic!("not a equality"),
        }
    }
    pub fn is_comparison(&self) -> bool {
        let op = match self.token_type {
            TokenType::GREATER => &self.lexeme,
            TokenType::GREATER_EQUAL => &self.lexeme,
            TokenType::LESS => &self.lexeme,
            TokenType::LESS_EQUAL => &self.lexeme,

            _ => return false,
        };

        true
    }
    pub fn use_comparison(&self, left: ValueType, right: ValueType) -> ValueType {
           match left {
            ValueType::Number(left) => {
                if let ValueType::Number(right) = right {
                    let left = left.to_f64();
                    let right = right.to_f64();

                    match self.token_type {
                        TokenType::BANG_EQUAL => ValueType::Boolean(left != right),
                        TokenType::EQUAL_EQUAL =>ValueType::Boolean(left == right),
                        TokenType::GREATER => ValueType::Boolean(left > right),
                        TokenType::GREATER_EQUAL => ValueType::Boolean(left >= right),
                        TokenType::LESS => ValueType::Boolean(left < right),
                        TokenType::LESS_EQUAL =>  ValueType::Boolean(left <= right),
                        _ => panic!("Invalid comparison operator"),
                    }
                } else {
                    ValueType::Error{message: "Operands must be numbers.".to_string(), line: self.line}
                }
            }
          
            _ => ValueType::Error{message: "Operands must be numbers.".to_string(), line: self.line},
        }
    }
    pub fn is_factor(&self) -> bool {
        let op = match self.token_type {
            TokenType::SLASH => &self.lexeme,
            TokenType::STAR => &self.lexeme,

            _ => return false,
        };

        true
    }
    pub fn use_factor(&self, first_arg: ValueType, second_arg: ValueType) -> ValueType {
        match (first_arg, second_arg) {
            (ValueType::Number(first_number), ValueType::Number(second_number)) => {
                match self.token_type {
                    TokenType::SLASH => ValueType::Number(first_number.div(second_number)),
                    TokenType::STAR => ValueType::Number(first_number.mult(second_number)),
                    _ => panic!("not a factor"),
                }
            }
            _ => ValueType::Error {
                message: "Operands must be numbers.".to_string(),
                line: self.line,
            },
        }
    }
    pub fn is_term(&self) -> bool {
        let op = match self.token_type {
            TokenType::PLUS => &self.lexeme,
            TokenType::MINUS => &self.lexeme,

            _ => return false,
        };

        true
    }
    pub fn use_term(&self, first_arg: ValueType, second_arg: ValueType) -> ValueType {
        let first_arg = if first_arg.is_variable() {
            first_arg.get_variable_value().clone()
        } else {
            first_arg
        };
        let second_arg = if second_arg.is_variable() {
            second_arg.get_variable_value().clone()
        } else {
            second_arg
        };
        match (first_arg, second_arg) {
            (ValueType::Number(first_number), ValueType::Number(second_number)) => {
                match self.token_type {
                    TokenType::PLUS => ValueType::Number(first_number.add(second_number)),
                    TokenType::MINUS => ValueType::Number(first_number.sub(second_number)),
                    _ => panic!("not term"),
                }
            }
            (ValueType::String(first), ValueType::String(second)) => match self.token_type {
                TokenType::PLUS => ValueType::String(first.add(&second)),
                TokenType::MINUS => {
                    panic!(
                        "cant subtract {} and {}",
                        first.to_string(),
                        second.to_string()
                    );
                }
                _ => panic!("not term"),
            },
            _ => ValueType::Error {
                message: "Operands must be two numbers or two strings.".to_string(),
                line: self.line,
            },
        }
    }


}
