use crate::expression::{Expression, TwoSidedExpression};
use crate::token::NumberType;

#[derive(PartialEq, PartialOrd)]
pub enum ValueType {
    Number(NumberType),
    String(String),
    Boolean(bool),
    Expression(Expression),
    Nil
}
impl ValueType {
        pub fn get_bool(&self) -> bool {
            match self {
                ValueType::Boolean(b) => *b,
                _ => panic!("not a boolean value"),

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
        let res = match self {
            Expression::Equality { expression } => self.equality_left_right(expression),
            Expression::Comparison { expression } => self.equality_left_right(expression),
            Expression::Term { expression } => self.equality_left_right(expression),
            Expression::Factor { expression } => self.equality_left_right(expression),

            Expression::Unary { unary, expression } => {
                        let operand = expression.evaluate();
                        unary.eval(operand, None)
            }
            Expression::Group { expression } => {
                    expression.evaluate()
            }
            Expression::Primary { expression } => expression.use_primary()
        };

        res
    }

    pub fn equality_left_right(&self, expression: &TwoSidedExpression) -> ValueType {
        let left = expression.left.evaluate();
        let right = expression.right.evaluate();
        expression.operator.eval(left, Some(right))
    }
}
