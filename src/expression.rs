use core::panic;
use std::{ iter::Peekable, slice::Iter};

use crate::token::{ self, Token, TokenType};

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
            Expression::Unary {
                unary,
                expression,
            } => {
             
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
}

impl Expression {}

impl<'a> ExpressionTree<'a> {
    pub fn new(tokens: &'a Vec<Token>) -> Self {
        Self {
            tokens: tokens.iter().enumerate().peekable(),
        }
    }
    pub fn parse(&mut self) -> Expression {
        self.expression()
    }
    pub fn expression(&mut self) -> Expression {
        self.equality()
    }
    pub fn collect_group(&mut self) -> Expression {
        let mut tokens: Vec<Token> = Vec::new();

        let mut found_right = 0;
        let mut found_left = 1;

        while let Some((i, token)) = self.tokens.next() {
            if matches!(token.token_type, TokenType::RIGHT_PAREN) {
                found_right += 1;
                if found_left == found_right {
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
            return new_tree.parse();
        } else {
            panic!("incomplete parenthesis")
        }
    }
    pub fn primary(&mut self) ->Expression {
        
        if !self.is_empty()  {
            let next = self.get_next();
            if matches!(next.token_type, TokenType::LEFT_PAREN) {
                let exp = self.collect_group();
                return Expression::Primary {
                    literal: None,
                    expression: Some(Box::new(exp)),
                };
            } else {
                return Expression::Primary {
                    literal: Some(next),
                    expression: None,
                };
            }
        }
        else {
            panic!("")
        }

    }
    pub fn get_next(&mut self) -> Token {
        if let Some((i, token)) = self.tokens.next() {
            token.clone()
        } else {
            panic!("get next panic")
        }
    }


    pub fn unary(&mut self) -> Expression {
     
        let mut exp = None;
        while !self.is_empty() && self.peek().is_unary()  {
            let u = self.get_next();
            let next =  self.unary();
            exp = Some(Expression::Unary { unary:u, expression: Box::new(next) })
        }
        if let Some(unary) = exp {
            unary
        }
        else {
            self.primary()

        }
    
    }
    pub fn factor(&mut self) -> Expression {
        let mut expr = self.unary();

        while !self.is_empty() && self.peek().is_factor()  {
            let operator = self.get_next();
            let right = self.unary();

            expr = Expression::Factor {
                left_unary: Box::new(expr.clone()),
                operator: operator,
                right_unary: Box::new(right),
            };
        }

        expr
    }
    pub fn term(&mut self) -> Expression {
        let mut expr = self.factor();
     
        while !self.is_empty() && self.peek().is_term() {

            let operator = self.get_next();

            let right = self.factor();

            expr = Expression::Term {
                left_factor: Box::new(expr.clone()),
                operator: operator,
                right_factor: Box::new(right),
            };
        }

        expr
    }

    pub fn comparison(&mut self) -> Expression {
        let mut expr = self.term();

        while !self.is_empty() && self.peek().is_comparison()  {
            let operator = self.get_next();
            let right = self.term();

            expr = Expression::Comparison {
                left_term: Box::new(expr.clone()),
                operator: operator,
                right_term: Box::new(right),
            };
        }

        expr
    }
    pub fn equality(&mut self) -> Expression {
        let mut expr = self.comparison();
        while  !self.is_empty() && self.peek().is_equality()  {
            let operator = self.get_next();
            let right = self.comparison();

            expr = Expression::Equality {
                left_comparison: Box::new(expr.clone()),
                operator: operator,
                right_comparison: Box::new(right),
            };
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
