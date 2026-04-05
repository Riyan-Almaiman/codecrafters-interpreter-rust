use crate::evaluator::ValueType;
use crate::token::{self, Token, TokenType};
use core::panic;
use std::{iter::Peekable, slice::Iter};
#[derive(Clone, Debug, PartialEq, PartialOrd)]

pub struct BinaryExpression {
    pub left: Box<Expression>,
    pub operator: Token,
    pub right: Box<Expression>,
}
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub enum Expression {
    Equality {
        expression: BinaryExpression,
    },
    Assignment {
        expression: BinaryExpression,
    },
    Comparison {
        expression: BinaryExpression,
    },
    Term {
        expression: BinaryExpression,
    },
    Factor {
        expression: BinaryExpression,
    },
    Unary {
        unary: Token,
        expression: Box<Expression>,
    },
    Group {
        expression: Box<Expression>,
    },
    Primary {
        expression: Token,
    },
    Command {
        command_token: Token,
        expression: Box<Expression>,
    },
    Var {
        variable: Token,
    },
    Identifier {
        token: Token,
    },
}
//(-93 + 56) * (54 * 52) / (58 + 42)
//(/ (* (group (- 93.0)) (group (* 54.0 52.0))) (group (+ 58.0 42.0)))
// (/ (* (group (+ (- 93.0) 56.0)) (group (* 54.0 52.0))) (group (+ 58.0 42.0)))
impl Expression {
    pub fn format_expression(&self) -> String {
        let text = match self {
            Expression::Equality { expression } => {
                let left = expression.left.format_expression();
                let right = expression.right.format_expression();
                let root = expression.operator.lexeme.clone();
                format!("({root} {left} {right})")
            }
            Expression::Comparison { expression } => {
                let left = expression.left.format_expression();
                let right = expression.right.format_expression();
                let root = expression.operator.lexeme.clone();
                format!("({root} {left} {right})")
            }
            Expression::Term { expression } => {
                let left = expression.left.format_expression();
                let right = expression.right.format_expression();
                let root = expression.operator.lexeme.clone();
                format!("({root} {left} {right})")
            }
            Expression::Factor { expression } => {
                let left = expression.left.format_expression();
                let right = expression.right.format_expression();
                let root = expression.operator.lexeme.clone();
                format!("({root} {left} {right})")
            }
            Expression::Unary { unary, expression } => {
                let unary = unary.lexeme.clone();
                let exp = expression.format_expression();
                format!("({unary} {exp})")
            }
            Expression::Primary { expression } => {
                let text = if expression.literal == "null".to_string() {
                    &expression.lexeme
                } else {
                    &expression.literal
                };

                return format!("{text}");
            }
            Expression::Group { expression } => {
                let exp = expression.format_expression();
                format!("(group {exp})")
            }
            _ => unimplemented!(),
        };
        text
    }
}
#[derive(Clone, Debug)]

pub struct ExpressionTree<'a> {
    pub tokens: Peekable<std::iter::Enumerate<Iter<'a, Token>>>,
    pub parse_error: Option<ParseError>,
    pub expressions: Vec<Expression>,
    pub previous: Option<Token>,
}
#[derive(Clone, Debug)]

pub struct ParseError {
    pub(crate) message: String,
    pub(crate) token: Option<Token>,
}
impl ParseError {
    pub fn format(&self) -> String {
        let token = self.token.clone().unwrap();
        let location = if token.lexeme.is_empty() {
            "end".to_string()
        } else {
            token.lexeme
        };
        format!(
            "[line {}] Error at {}: {}",
            token.line, location, self.message
        )
    }
}
impl Expression {}

impl<'a> ExpressionTree<'a> {
    pub fn new(tokens: &'a Vec<Token>) -> Self {
        Self {
            tokens: tokens.iter().enumerate().peekable(),
            parse_error: None,
            expressions: vec![],
            previous: None,
        }
    }
    pub fn parse(mut self) -> Result<Vec<Expression>, ParseError> {
        while !self.is_empty() && self.peek().token_type != TokenType::EOF {
            let exp = self.declaration()?;

            self.expressions.push(exp);

            if !self.is_empty() && self.peek().token_type == TokenType::SEMICOLON {
                self.get_next();
            }
        }
        Ok(self.expressions)
    }
    pub fn declaration(&mut self) -> Result<Expression, ParseError> {
        if !self.is_empty() && self.peek().is_command() {
            return self.command();
        }
        self.expression()
    }
    pub fn expression(&mut self) -> Result<Expression, ParseError> {
        self.assignment()
    }

    pub fn primary(&mut self) -> Result<Expression, ParseError> {
        if !self.is_empty() {
            let next = self.get_next();
            if matches!(next.token_type, TokenType::LEFT_PAREN) {
                let exp = self.expression()?;

                if !self.is_empty() && matches!(self.peek().token_type, TokenType::RIGHT_PAREN) {
                    self.get_next();
                    return Ok(Expression::Group {
                        expression: Box::new(exp),
                    });
                } else {
                    return Err(ParseError {
                        message: "Expect ')' after expression.".to_string(),
                        token: self.previous.clone(),
                    });
                }
            } else if next.is_primary() {
                return Ok(Expression::Primary { expression: next });
            } else if next.token_type == TokenType::IDENTIFIER {
                return Ok(Expression::Identifier { token: next });
            } else {
                return Err(ParseError {
                    token: Some(next),
                    message: "Expect expression.".to_string(),
                });
            }
        } else {
            return Err(ParseError {
                token: Some(Token {
                    token_type: TokenType::EOF,
                    lexeme: "".to_string(),
                    literal: "".to_string(),
                    line: 0,
                }),
                message: "Expect expression.".to_string(),
            });
        }
    }
    pub fn get_next(&mut self) -> Token {
        if let Some((i, token)) = self.tokens.next() {
            let token = token.clone();
            self.previous = Some(token.clone());
            token
        } else {
            panic!("get next panic")
        }
    }

    pub fn unary(&mut self) -> Result<Expression, ParseError> {
        if !self.is_empty() && self.peek().is_unary() {
            let operator = self.get_next();
            let right = self.unary()?;
            return Ok(Expression::Unary {
                unary: operator,
                expression: Box::new(right),
            });
        }
        self.primary()
    }
    pub fn factor(&mut self) -> Result<Expression, ParseError> {
        let mut expr = self.unary()?;

        while !self.is_empty() && self.peek().is_factor() {
            let operator = self.get_next();
            let right = self.unary()?;

            expr = Expression::Factor {
                expression: BinaryExpression {
                    left: Box::new(expr),
                    operator,
                    right: Box::new(right),
                },
            };
        }
        Ok(expr)
    }

    pub fn term(&mut self) -> Result<Expression, ParseError> {
        let mut expr = self.factor()?;

        while !self.is_empty() && self.peek().is_term() {
            let operator = self.get_next();

            let right = self.factor()?;

            expr = Expression::Term {
                expression: BinaryExpression {
                    left: Box::new(expr),
                    operator,
                    right: Box::new(right),
                },
            };
        }

        Ok(expr)
    }

    pub fn comparison(&mut self) -> Result<Expression, ParseError> {
        let mut expr = self.term()?;

        while !self.is_empty() && self.peek().is_comparison() {
            let operator = self.get_next();
            let right = self.term()?;
            expr = Expression::Comparison {
                expression: BinaryExpression {
                    left: Box::new(expr),
                    operator,
                    right: Box::new(right),
                },
            };
        }

        Ok(expr)
    }

    pub fn var(&mut self) -> Result<Expression, ParseError> {
        if self.peek().token_type == TokenType::VAR {
            let var_token = self.get_next();

            let identifier_token =
                if !self.is_empty() && self.peek().token_type == TokenType::IDENTIFIER {
                    self.get_next()
                } else {
                    return Err(ParseError {
                        message: "Expect variable name.".to_string(),
                        token: Some(var_token),
                    });
                };
            return Ok(Expression::Var {
                variable: identifier_token,
            });
        } else {
            self.equality()
        }
    }

    pub fn equality(&mut self) -> Result<Expression, ParseError> {
        let mut expr = self.comparison()?;
        while !self.is_empty() && self.peek().is_equality() {
            let operator = self.get_next();
            let right = self.comparison()?;
            expr = Expression::Equality {
                expression: BinaryExpression {
                    left: Box::new(expr),
                    operator,
                    right: Box::new(right),
                },
            };
        }

        Ok(expr)
    }
    pub fn assignment(&mut self) -> Result<Expression, ParseError> {
        let mut expr = self.var()?;
        while !self.is_empty() && self.peek().token_type == TokenType::EQUAL {
            if  matches!(expr, Expression::Identifier { token: _ }) && matches!(expr, Expression::Var { variable: _}) {
                return Err(ParseError {
                    message: "Invalid assignment.".to_string(),
                    token: self.previous.clone(),
                });
            }
            let operator = self.get_next();
            let right = self.equality()?;
            expr = Expression::Assignment {
                expression: BinaryExpression {
                    left: Box::new(expr),
                    operator,
                    right: Box::new(right),
                },
            };
        }

        Ok(expr)
    }
    pub fn command(&mut self) -> Result<Expression, ParseError> {
        let command = self.get_next();
        let right = self.assignment()?;

        return Ok(Expression::Command {
            expression: Box::new(right),
            command_token: command,
        });
    }
    pub fn peek(&mut self) -> Token {
        if let Some((i, token)) = self.tokens.peek() {
            return (*token).clone();
        } else {
            panic!("peeked end")
        }
    }
    pub fn is_empty(&mut self) -> bool {
        if let Some((i, token)) = self.tokens.peek() {
            false
        } else {
            true
        }
    }
}
