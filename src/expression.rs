use core::panic;
use std::{iter::Peekable, slice::Iter};

use crate::{expression, token::{self, Token, TokenType}};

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
        unary_type: Option<Token>,
        expression: Box<Expression>,
    },
    Primary {
        literal: Option<Token>,
        expression: Option<Box<Expression>>,
    },
}
impl Expression {

        pub fn format_expression(&self) -> String {
             let text =   match self {
                    Expression::Equality { left_comparison, operator, right_comparison } => {
                            let left = left_comparison.format_expression();
                            let right = right_comparison.format_expression();
                            let root = operator.lexeme.clone();
                            format!("{root} {left} {right}")
                    },
                    Expression::Comparison { left_term, operator, right_term } => {
                         let left = left_term.format_expression();
                            let right = right_term.format_expression();
                            let root = operator.lexeme.clone();
                            format!("{root} {left} {right}")
                    },
                    Expression::Term { left_factor, operator, right_factor } => {
                            let left = left_factor.format_expression();
                            let right = right_factor.format_expression();
                            let root = operator.lexeme.clone();
                            format!("{root} {left} {right}")
                    }
                    Expression::Factor { left_unary, operator, right_unary } => {
                            let left = left_unary.format_expression();
                            let right = right_unary.format_expression();
                            let root = operator.lexeme.clone();
                            format!("{root} {left} {right}")
                    },
                    Expression::Unary { unary_type, expression } => {
                         
                            if let Some(unary) = unary_type {
                                let  unary = unary.lexeme.clone();
                                let exp = expression.format_expression();
                                    format!("{unary}{exp}")

                            }
                            else {
                                    let exp = expression.format_expression();
                                    format!("{exp}")

                            }
                    },
                    Expression::Primary { literal, expression } => {
                                if literal.is_some() {
                                    let literal = literal.clone().unwrap().lexeme.clone();
                                             return format!("{literal}");

                                }
                                if expression.is_some() {
                                        let exp = expression.clone().unwrap().format_expression();
                                        format!("({exp})")
                                }
                                else {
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
    pub expression: Option<Expression>,
    pub pos: usize,
}

impl Expression {}

impl<'a> ExpressionTree<'a> {
    pub fn new(tokens: &'a Vec<Token>) -> Self {
        Self {
            expression: None,
            tokens: tokens.iter().enumerate().peekable(),
            pos: 0,
        }
    }
    pub fn parse(&mut self) -> Option<Expression>  {
                                                       println!("parse ");

        while let Some((i, token)) = self.tokens.next() {

            if matches!(token.token_type, TokenType::EOF) {
                break;
            }
           self.expression(token.clone());
        }

        self.expression.clone()

    }
    pub fn expression(&mut self, token: Token)  {

        let mut exp: Option<Expression> = None;
                                               println!("{:?}", token);

            if token.is_equality().is_some() && self.expression.is_some() {
                exp = self.equality(token.clone());
            } else if token.is_comparison().is_some() && self.expression.is_some() {
                exp = self.comparison(token.clone())
            } else if token.is_term().is_some() && self.expression.is_some() {
                exp = self.term(token.clone())
            } else if token.is_factor().is_some() && self.expression.is_some() {
                exp = self.factor(token.clone())
            } else if token.is_unary().is_some() && exp.is_none() {
                exp = self.unary(token.clone())
            } else {
                exp = self.primary(token.clone())
            }
        

        self.expression = exp
    }
    pub fn collect_group(&mut self) -> Option<Vec<Token>> {
        let mut tokens = Vec::new();
        let mut found_right = false;
        while let Some((i, token)) = self.tokens.next() {
            if matches!(token.token_type, TokenType::RIGHT_PAREN) {
                found_right = true;
                break;
            }

            tokens.push(token.clone());
        }
        if found_right {
            return Some(tokens);
        } else {
            None
        }
    }
    pub fn primary(&mut self, token: Token) -> Option<Expression> {
        if matches!(token.token_type, TokenType::LEFT_PAREN) {
            let tokens = self.collect_group();
                                                           println!("{:?}", tokens);

            if let Some(tokens) = tokens {
                let mut new_tree = ExpressionTree::new(&tokens);

                new_tree.parse();
                                                                                           println!("new tree {:?}", new_tree);

                if new_tree.expression.is_none() {
                    return None
                }
               return Some(Expression::Primary { literal: None, expression: Some(Box::new(new_tree.expression.unwrap().clone()))  }) ;
            } else {
                return None;
            }
        } else {
           return Some(Expression::Primary {literal: Some(token), expression: None });
        }

    }
    pub fn get_next(&mut self) -> Option<Expression> {
           if let Some((i, token)) = self.tokens.next() {
                self.expression(token.clone());
             
        }else {
            return None 
        }
        let right = self.expression.clone();
        self.expression = None;
        right
    }
       pub fn get_previous(&mut self) -> Option<Expression> {
          
        let previous = self.expression.clone();
        self.expression = None;
        previous
    }
    pub fn unary(&mut self, token: Token) -> Option<Expression> {
    

        let right = match self.get_next() {
            Some(Expression::Unary {
                unary_type,
                expression,
            }) => {
                return Some(Expression::Unary {
                    unary_type: Some(token),
                    expression: Box::new(Expression::Unary {
                        unary_type,
                        expression,
                    }),
                });
            }
            Some(Expression::Primary {
                literal,
                expression,
            }) => {
                return Some(Expression::Unary {
                    unary_type: Some(token),
                    expression: Box::new(Expression::Primary {
                        literal,
                        expression,
                    }),
                });
            }
            _ => return None,
        };

    }
    pub fn factor(&mut self, token: Token) -> Option<Expression> {
        let left = self.get_previous();

        let left = if let Some(left) = left {
            left
        } else {
            return None;
        };

        let right = self.get_next();

        if right.is_some() {
           
            return Some(Expression::Factor {
                left_unary: Box::new(left),
                operator: token,
                right_unary: Box::new(right.unwrap()),
            });
        }

        None
    }
    pub fn term(&mut self, token: Token) -> Option<Expression> {
        let left = self.get_previous();
        let left = if let Some(left) = left {
            left
        } else {
            return None;
        };

        let right = self.get_next();

        if right.is_some() {
           
            return Some(Expression::Term {
                left_factor: Box::new(left),
                operator: token,
                right_factor: Box::new(right.unwrap()),
            });
        }

        None
    }
    pub fn equality(&mut self, token: Token) -> Option<Expression> {
        let left = self.get_previous();

        let left = if let Some(left) = left {
            left
        } else {
            return None;
        };

        let right = self.get_next();

        if right.is_some() {
       
            return Some(Expression::Equality {
                left_comparison: Box::new(left),
                operator: token,
                right_comparison: Box::new(right.unwrap()),
            });
        }

        None
    }

    pub fn comparison(&mut self, token: Token) -> Option<Expression> {
         let left = self.get_previous();

        let left = if let Some(left) = left {
            left
        } else {
            return None;
        };

        let right = self.get_next();

        if right.is_some() {
          
            return Some(Expression::Comparison {
                left_term: Box::new(left),
                operator: token,
                right_term: Box::new(right.unwrap()),
            });
        }

        None
    }
    pub fn is_end(&self) -> bool {
        self.tokens.len() - 1 == self.pos
    }
    pub fn peek(&mut self) -> Option<&(usize, &'a Token)> {
        if !self.is_end() {
            return self.tokens.peek();
        }
        None
    }
}
