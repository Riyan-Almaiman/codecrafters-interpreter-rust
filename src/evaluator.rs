use std::ops::Add;
use crate::expression::{Expression, BinaryExpression};
use crate::token::NumberType;

#[derive(PartialEq, PartialOrd)]
pub enum ValueType {
    Number(NumberType),
    String(String),
    Boolean(bool),
    Expression(Expression),
    Nil,
}
impl ValueType {
    pub fn get_bool(&self) -> bool {
        match self {
            ValueType::Boolean(b) => *b,
            ValueType::Nil => false,
            ValueType::Expression(_) => panic!("tried to parse expression as bool"),
            _=> true
        }
    }
    pub fn to_string(&self) -> String {
        match self {
            ValueType::Number(n) => n.to_string(),
            ValueType::String(s) => s.clone(),
            ValueType::Boolean(b) => b.to_string(),
            ValueType::Nil => "nil".to_string(),
            _ => panic!("not a string value"),
        }
    }
    pub fn add(&self, other: &ValueType) -> ValueType {
         match self {
             ValueType::Number(left) => {
                    if let ValueType::Number(right) = other {
                          ValueType::Number(left.clone().add(right.clone()))
                    }else {
                        panic!("cant add {} and {}", self.to_string(), other.to_string());
                    }
             }
             ValueType::String(s) => {
                 if let ValueType::String(right) = other {
                     ValueType::String(s.clone().add(&right))
                 }
                 else {
                     panic!("cant add {} and {}", self.to_string(), other.to_string());
                 }
             }
             _ =>                     panic!("cant add {} and {}", self.to_string(), other.to_string())
             
         }
    }
}

impl Expression {
    pub fn evaluate(&self) -> ValueType {
        eprintln!(" {:?}", self);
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
                unary.use_unary(operand)
            }

            Expression::Group { expression } => expression.evaluate(),
            Expression::Primary { expression } => expression.use_primary(),
        }
    }


}
