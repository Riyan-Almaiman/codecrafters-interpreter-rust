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
    Reference { name: String, value: Box<ValueType> },
}
impl ValueType {
    pub fn is_error(&self) -> bool {
        if let ValueType::Error { .. } = self {
            true
        } else {
            false
        }
    }
    pub fn get_value(self) ->  ValueType {

        if let ValueType::Reference { name: _, value } = self {
            *value.clone()
        } else {
            self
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
            _=> panic!("cannot convert to string"),
        }
    }


}

impl Program {
 

    pub fn evaluate(&mut self, expression: &Expression) -> ValueType {
        match expression {
            Expression::Equality { expression } => {
                self.eval_binary(expression, |op, l, r| op.use_equality(l.get_value(), r.get_value()))
            }
            Expression::Comparison { expression } => {
                self.eval_binary(expression, |op, l, r| op.use_comparison(l.get_value(), r.get_value()))
            }
            Expression::Factor { expression } => {
                self.eval_binary(expression, |op, l, r| op.use_factor(l.get_value(), r.get_value()))
            }
            Expression::Term { expression } => {
                self.eval_binary(expression, |op, l, r| op.use_term(l.get_value(), r.get_value()))
            }

            Expression::Unary { unary, expression } => {
                let operand = self.evaluate(expression);
                if operand.is_error() {
                    return operand;
                }
                unary.use_unary(operand.get_value())
            }

            Expression::Group { expression } => self.evaluate(expression),
            Expression::Primary { expression } => expression.use_primary(),
            Expression::Command { command_token, expression } => {
                        let exp = self.evaluate(expression);
                        if exp.is_error(){
                            return exp
                        }
                        command_token.run(exp.get_value())


            },
            Expression::Var { variable } => {
                    let name = variable.lexeme.clone();
                    if let Some(value) = self.variables.get(&name) {
                            ValueType::Reference { name: name.clone(), value: Box::new(value.clone()) }
                    } else {
                        self.variables.insert(name.clone(), NULL);
                        ValueType::Reference { name: name.clone(), value: Box::new(NULL) }
                    }
            },
            Expression::Identifier { token } => {
                let name = token.lexeme.clone();
                 if let Some(value) = self.variables.get(&name) {
                   ValueType::Reference { name: name.clone(), value: Box::new(value.clone()) }
                } else {
                    ValueType::Error {
                        line: token.line,
                        message: format!("Undefined variable '{}'", name)
                }
            }
        }
            Expression::Assignment { expression } => {
               let res= self.eval_assignment(expression);
                res

            },
        }}

pub fn eval_assignment(&mut self, expression: &BinaryExpression) -> ValueType {
        let left = self.evaluate(&expression.left);

    let value_to_assign = self.evaluate(&expression.right).clone();
        
    if value_to_assign.is_error() {
        return value_to_assign;
    }

       let value_to_assign = if let ValueType::Reference { name, value } = value_to_assign {
            if let Some(value) = self.variables.get(&name) {
               value.clone()
            } else {
                return ValueType::Error {
                    line: 0,
                    message: format!("Undefined variable '{}'", name),
                };
            }

        }else {
                value_to_assign
        };
       let reference = if let ValueType::Reference { name, value } = left {
            if let Some(_) = self.variables.get(&name) {
                self.variables.insert(name.clone(),value_to_assign.clone()); 
                name
            } else {
                return ValueType::Error {
                    line: 0,
                    message: format!("Undefined variable '{}'", name),
                };
            }
        } else {
            return ValueType::Error {
                line: 0,
                message: "Invalid assignment target.".to_string(),
            };
        };
        
       return ValueType::Reference { name: reference, value: Box::new(value_to_assign) } 
    

}
    pub fn eval_binary<F>(&mut self, expression: &BinaryExpression, f: F) -> ValueType
    where
        F: Fn(&Token, ValueType, ValueType) -> ValueType,
    {
        let left = self.evaluate(&expression.left);
        let right = self.evaluate(&expression.right);
        if left.is_error() {
            return left
        }
        if right.is_error() {
            return right
        }
      f(&expression.operator, left, right)


    }
}
