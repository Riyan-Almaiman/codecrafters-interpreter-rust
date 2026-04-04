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
    Void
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
            _ => panic!("not a string value {:?}", self),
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
            Expression::Command { command_token, expression } => {
                        let exp = expression.evaluate();
                        if exp.is_error(){
                            return exp
                        }
                        command_token.run(exp)


            },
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
