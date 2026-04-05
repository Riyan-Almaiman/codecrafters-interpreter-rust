use crate::expression::{BinaryExpression, Expression};
use crate::program::Program;
use crate::token::{NumberType, Token, TokenType};

#[derive(PartialEq, PartialOrd, Debug, Clone)]
pub enum ValueType {
    Number(NumberType),
    String(String),
    Boolean(bool),
    Nil,
    Error { line: usize, message: String },
    Void,
    Variable{name: String, value: Box<ValueType>, line: usize},
}
impl ValueType {
    pub fn is_error(&self) -> bool {
        if let ValueType::Error { .. } = self {
            true
        } else {
            false
        }
    }
    pub fn get_variable_name(&self) -> &String {
        if let ValueType::Variable { name, .. } = self {
            name
        } else {
            panic!("not a variable")
        }
    }
    pub fn get_variable_value(&self) -> &ValueType {
        if let ValueType::Variable { value, .. } = self {
            value
        } else {
            panic!("not a variable")
        }
    }
    pub fn is_variable(&self) -> bool {
        if let ValueType::Variable { .. } = self {
            true
        } else {
            false
        }
    }
    pub fn get_bool(&self) -> bool {
        match self {
            ValueType::Boolean(b) => *b,
            ValueType::Nil => false,
           ValueType::Variable { name, value, line } => value.get_bool(),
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
            ValueType::Variable { name, value, line }=> value.to_string(),
            _=> panic!("cannot convert to string"),
        }
    }


}

impl Program {
 

    pub fn evaluate(&mut self, expression: &Expression) -> ValueType {
        match expression {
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
                let operand = self.evaluate(expression);
                if operand.is_error() {
                    return operand;
                }
                unary.use_unary(operand)
            }

            Expression::Group { expression } => self.evaluate(expression),
            Expression::Primary { expression } => expression.use_primary(),
            Expression::Command { command_token, expression } => {
                        let exp = self.evaluate(expression);
                        if exp.is_error(){
                            return exp
                        }
                        command_token.run(exp)


            },
            Expression::Var { variable, value } => {
                if let Some(value) = value {
                    let evaluated_value: ValueType = self.evaluate(value);
                    if evaluated_value.is_error() {
                        return evaluated_value;
                    }
                    ValueType::Variable{name: variable.lexeme.clone(), value: Box::new(evaluated_value), line: variable.line}
                } else {
                    ValueType::Variable{name: variable.lexeme.clone(), value: Box::new(ValueType::Nil), line: variable.line}
                }
            },
            Expression::Identifier { token } => {
                let name = token.lexeme.clone();
                 if let Some(value) = self.variables.get(&name) {
                   ValueType::Variable{name: name.clone(), value: Box::new(value.clone()), line: token.line}
                } else {
                    ValueType::Error {
                        line: token.line,
                        message: format!("Undefined variable '{}'", name)
                }
            }
        }
    }}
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
       let res = f(&expression.operator, left, right);
      match &res {
            ValueType::Variable { name, value, line } => {
               
                    self.variables.insert(name.clone(), *value.clone());
               
            }
            _ => (),
        }
       res

    }
}
