use core::panic;
use std::{iter::Peekable, slice::Iter};

use crate::token::{self, Token, TokenType};

#[derive(Clone, Debug)]
pub enum Expression {
    Equality {
        left_comparison: Box<Expression>,
        operator: Token,
        right_comparison: Box<Expression>,
    },
    Comparison {
        left_term: Box<Expression>,
        operator: Token,
        right_term: Box<Expression>,
    },
    Term {
        left_factor: Box<Expression>,
        operator: Token,
        right_factor: Box<Expression>,
    },
    Factor {
        left_unary: Box<Expression>,
        operator: Token,
        right_unary: Box<Expression>,
    },
    Unary {
        unary: Token,
        expression: Box<Expression>,
    },
    Primary {
        literal: Option<Token>,
        expression: Option<Box<Expression>>,
    },
}
//(-93 + 56) * (54 * 52) / (58 + 42)
//(/ (* (group (- 93.0)) (group (* 54.0 52.0))) (group (+ 58.0 42.0)))
// (/ (* (group (+ (- 93.0) 56.0)) (group (* 54.0 52.0))) (group (+ 58.0 42.0)))
impl Expression {
    pub fn format_expression(&self) -> String {
        let text = match self {
            Expression::Equality {
                left_comparison,
                operator,
                right_comparison,
            } => {
                let left = left_comparison.format_expression();
                let right = right_comparison.format_expression();
                let root = operator.lexeme.clone();
                format!("({root} {left} {right})")
            }
            Expression::Comparison {
                left_term,
                operator,
                right_term,
            } => {
                let left = left_term.format_expression();
                let right = right_term.format_expression();
                let root = operator.lexeme.clone();
                format!("({root} {left} {right})")
            }
            Expression::Term {
                left_factor,
                operator,
                right_factor,
            } => {
                let left = left_factor.format_expression();
                let right = right_factor.format_expression();
                let root = operator.lexeme.clone();
                format!("({root} {left} {right})")
            }
            Expression::Factor {
                left_unary,
                operator,
                right_unary,
            } => {
                let left = left_unary.format_expression();
                let right = right_unary.format_expression();
                let root = operator.lexeme.clone();
                format!("({root} {left} {right})")
            }
            Expression::Unary { unary, expression } => {
                let unary = unary.lexeme.clone();
                let exp = expression.format_expression();
                format!("({unary} {exp})")
            }
            Expression::Primary {
                literal,
                expression,
            } => {
                if literal.is_some() {
                    let literal = literal.clone().unwrap();
                    let text = if literal.literal == "null".to_string() {
                        literal.lexeme
                    } else {
                        literal.literal
                    };

                    return format!("{text}");
                }
                if expression.is_some() {
                    let exp = expression.clone().unwrap().format_expression();
                    format!("(group {exp})")
                } else {
                    panic!("primary has both none");
                }
            }
        };
        text
    }
}
#[derive(Clone, Debug)]

pub struct ExpressionTree<'a> {
    pub tokens: Peekable<std::iter::Enumerate<Iter<'a, Token>>>,
    pub parse_error: Option<ParseError>,
    pub expression: Option<Expression>,
}
#[derive(Clone, Debug)]

pub struct ParseError {
    message: String,
    token: Option<Token>,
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
            expression: None,
        }
    }
    pub fn parse(&mut self) {
        let (exp, err) = self.expression();

        if let Some(exp) = exp {
            if let Some(token) = self.tokens.next() {
                if matches!(token.1.token_type, TokenType::EOF) {
                    self.expression = Some(exp);
                } else {
                    self.parse_error = Some(ParseError {
                        message: "Expect expression".to_string(),
                        token: Some(token.1.clone()),
                    });
                }
            } else {
                self.expression = Some(exp);
            }
        }
        if let Some(err) = err {
            self.parse_error = Some(err)
        }
    }
    pub fn expression(&mut self) -> (Option<Expression>, Option<ParseError>) {
        self.equality()
    }
    pub fn collect_group(&mut self) -> (Option<Expression>, Option<ParseError>) {
        let mut tokens: Vec<Token> = Vec::new();
        let mut found_right = 0;
        let mut found_left = 1;
        let mut right_token = None;
        while let Some((i, token)) = self.tokens.next() {
            if matches!(token.token_type, TokenType::RIGHT_PAREN) {
                found_right += 1;
                if found_left == found_right {
                    right_token = Some(token);
                    break;
                }
            }
            if matches!(token.token_type, TokenType::LEFT_PAREN) {
                found_left += 1;
            }

            tokens.push(token.clone());
        }
        let mut new_tree: ExpressionTree<'_> = ExpressionTree::new(&tokens);
        if found_right == found_left {
            new_tree.parse();
            if new_tree.parse_error.is_none() &&  new_tree.expression.is_none(){
                 return (
                None,
                Some(ParseError {
                    message: "Expect expression.".to_string(),
                    token: right_token.cloned(),
                }),
            );
            }
            if new_tree.parse_error.is_some() {
                return (None, new_tree.parse_error);
            } else {
                return (Some(Expression::Primary { literal:None, expression: Some(Box::new(new_tree.expression.unwrap())) }), None);
            }
        } else {
            return (
                None,
                Some(ParseError {
                    message: "Expect ')' after expression.".to_string(),
                    token: tokens.get(tokens.len() - 1).cloned(),
                }),
            );
        }
    }
    pub fn primary(&mut self) -> (Option<Expression>, Option<ParseError>) {

        if !self.is_empty() {
            let next = self.get_next();
            if matches!(next.token_type, TokenType::LEFT_PAREN) {
                return self.collect_group();
            } else if next.is_literal() {
                return (
                    Some(Expression::Primary {
                        literal: Some(next),
                        expression: None,
                    }),
                    None,
                );
            } else {
                return (
                    None,
                    Some(ParseError {
                        token: Some(next),
                        message: "Expect expression.".to_string(),
                    }),
                );
            }
        } else {
            (None, None)
        }
    }
    pub fn get_next(&mut self) -> Token {
        if let Some((i, token)) = self.tokens.next() {
            token.clone()
        } else {
            panic!("get next panic")
        }
    }

    pub fn unary(&mut self) -> (Option<Expression>, Option<ParseError>) {
        let mut exp = None;

        if !self.is_empty() && self.peek().is_unary() {
            let u = self.get_next();
            let next = self.unary();
            if let (Some(next), _) = next {
                exp = Some((
                    Some(Expression::Unary {
                        unary: u,
                        expression: Box::new(next),
                    }),
                    None,
                ))
            } else {
                return next;
            }
        }       

        if exp.is_some() {
            exp.unwrap()
        } else {
            self.primary()
        }
    }
    pub fn factor(&mut self) -> (Option<Expression>, Option<ParseError>) {
        let mut expr = self.unary();

        while !self.is_empty() && self.peek().is_factor() {
            let operator = self.get_next();
            let right: (Option<Expression>, Option<ParseError>) = self.unary();

            if right.0.is_some() && expr.0.is_some() {
                expr = (
                    Some(Expression::Factor {
                        left_unary: Box::new(expr.0.unwrap().clone()),
                        operator: operator,
                        right_unary: Box::new(right.0.unwrap()),
                    }),
                    None,
                );
            } else if right.1.is_some() {
                expr = right;
            }
        }

        expr
    }
    pub fn term(&mut self) -> (Option<Expression>, Option<ParseError>) {
        let mut expr: (Option<Expression>, Option<ParseError>) = self.factor();

        while !self.is_empty() && self.peek().is_term() {
            let operator = self.get_next();

            let right: (Option<Expression>, Option<ParseError>) = self.factor();
         
            if right.0.is_some() && expr.0.is_some() {
                expr = (
                    Some(Expression::Term {
                        left_factor: Box::new(expr.0.unwrap().clone()),
                        operator: operator,
                        right_factor: Box::new(right.0.unwrap()),
                    }),
                    None,
                );
            } else  {
                expr = right;
            }
        }

        expr
    }

    pub fn comparison(&mut self) -> (Option<Expression>, Option<ParseError>) {
        let mut expr: (Option<Expression>, Option<ParseError>) = self.term();

        while !self.is_empty() && self.peek().is_comparison() {
            let operator = self.get_next();
            let right = self.term();
            if right.0.is_some() && expr.0.is_some() {
                expr = (
                    Some(Expression::Comparison {
                        left_term: Box::new(expr.0.unwrap().clone()),
                        operator: operator,
                        right_term: Box::new(right.0.unwrap()),
                    }),
                    None,
                );
            } else if right.1.is_some() {
                expr = right;
            }
        }

        expr
    }
    pub fn equality(&mut self) -> (Option<Expression>, Option<ParseError>) {
        let mut expr = self.comparison();
        while !self.is_empty() && self.peek().is_equality() {
            let operator = self.get_next();
            let right: (Option<Expression>, Option<ParseError>) = self.comparison();
            if right.0.is_some() && expr.0.is_some() {
                expr = (
                    Some(Expression::Equality {
                        left_comparison: Box::new(expr.0.unwrap().clone()),
                        operator: operator,
                        right_comparison: Box::new(right.0.unwrap()),
                    }),
                    None,
                );
            } else if right.1.is_some() {
                expr = right;
            }
        }

        expr
    }

    pub fn peek(&mut self) -> Token {

        if let Some((i, token)) = self.tokens.peek() {

            return (**token).clone().clone();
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
