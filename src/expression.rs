use crate::evaluator::ValueType;
use crate::token::{self, Token, TokenType};
use core::panic;
use std::{iter::Peekable, slice::Iter};
#[derive(Clone, Debug)]

pub struct BinaryExpression {
    pub left: Box<Expression>,
    pub operator: Token,
    pub right: Box<Expression>,
}
#[derive(Clone, Debug)]
pub enum Statement {
    Expression(Expression),
    Print(Expression),
    Var {
        name: Token,
        initializer: Option<Expression>,
    },
    Return {
        keyword: Token,
        value: Option<Expression>,
    },
    Block(Vec<Statement>),
    If {
        condition: Expression,
        then_branch: Box<Statement>,
        else_branch: Option<Box<Statement>>,
    },
    While {
        condition: Expression,
        body: Box<Statement>,
    },
    For {
        initializer: Option<Box<Statement>>,
        condition: Option<Expression>,
        increment: Option<Expression>,
        body: Box<Statement>,
    },
    Function {
        name: Token,
        params: Vec<Token>,
        body: Vec<Statement>,
    },
    Class {
        name: Token,
        body: Vec<Statement>,
        parameters: Vec<Token>,
        inherits: Option<Token>,
    },
}

#[derive(Clone, Debug)]
pub enum Expression {
    Call {
        caller: Box<Expression>,
        parent: Token,
        arguments: Vec<Expression>,
    },
    Assignment {
        name: Token,
        value: Box<Expression>,
        id: usize,
    },
    Variable {
        token: Token,
        id: usize,
    },
    Binary(BinaryExpression),
    Unary {
        operator: Token,
        right: Box<Expression>,
    },
    Logical {
        left: Box<Expression>,
        operator: Token,
        right: Box<Expression>,
    },
    Literal(ValueType),
    Grouping(Box<Expression>),
    Get {
        object: Box<Expression>,
        name: Token,
    },
    Set {
        object: Box<Expression>,
        name: Token,
        value: Box<Expression>,
    },
    This {
        keyword: Token,
        id: usize,
    },
    Super {
        method: Token,
        id: usize,
    },
}
//(-93 + 56) * (54 * 52) / (58 + 42)
//(/ (* (group (- 93.0)) (group (* 54.0 52.0))) (group (+ 58.0 42.0)))
// (/ (* (group (+ (- 93.0) 56.0)) (group (* 54.0 52.0))) (group (+ 58.0 42.0)))
impl Expression {
    pub fn format_expression(&self) -> String {
        match self {
            Expression::Logical {
                left,
                operator,
                right,
            } => {
                format!(
                    "({} {} {})",
                    operator.lexeme,
                    left.format_expression(),
                    right.format_expression()
                )
            }
            Expression::Binary(expression) => {
                let left = expression.left.format_expression();
                let right = expression.right.format_expression();
                format!("({} {} {})", expression.operator.lexeme, left, right)
            }
            Expression::Unary { operator, right } => {
                format!("({} {})", operator.lexeme, right.format_expression())
            }
            Expression::Literal(value) => match value {
                ValueType::Number(n) => match n {
                    token::NumberType::Int(i) => format!("{}.0", i),
                    token::NumberType::Float(f) => {
                        let s = f.to_string();
                        if s.contains('.') {
                            s
                        } else {
                            format!("{}.0", s)
                        }
                    }
                },
                ValueType::String(s) => s.clone(),
                ValueType::Boolean(b) => b.to_string(),
                ValueType::Nil => "nil".to_string(),
                _ => panic!("cannot convert to string"),
            },
            Expression::Grouping(expression) => {
                format!("(group {})", expression.format_expression())
            }
            Expression::Variable { token, id } => token.lexeme.clone(),
            Expression::Assignment { name, value, id } => {
                format!("(= {} {})", name.lexeme, value.format_expression())
            }
            Expression::Call {
                caller,
                parent,
                arguments,
            } => {
                let args = arguments
                    .iter()
                    .map(|arg| arg.format_expression())
                    .collect::<Vec<_>>()
                    .join(" ");
                format!("(call {} {})", caller.format_expression(), args)
            }
            Expression::Get { object, name } => {
                format!("(. {} {})", object.format_expression(), name.lexeme)
            }

            Expression::Set {
                object,
                name,
                value,
            } => {
                format!(
                    "(= (. {} {}) {})",
                    object.format_expression(),
                    name.lexeme,
                    value.format_expression()
                )
            }
            Expression::This { keyword, id } => keyword.lexeme.clone(),
            Expression::Super { method, id } => method.lexeme.clone(),
        }
    }
}
#[derive(Clone, Debug)]

pub struct ExpressionTree<'a> {
    pub tokens: Peekable<std::iter::Enumerate<Iter<'a, Token>>>,
    pub counter: usize,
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
            token.lexeme.clone()
        };
        format!(
            "[line {}] Error at {}: {}",
            token.line, location, self.message
        )
    }
}

impl<'a> ExpressionTree<'a> {
    pub fn new(tokens: &'a Vec<Token>) -> Self {
        Self {
            tokens: tokens.iter().enumerate().peekable(),
            counter: 0,
            previous: None,
        }
    }

    pub fn parse_expression(&mut self) -> Result<Expression, ParseError> {
        self.expression()
    }

    fn match_token(&mut self, t_type: TokenType) -> bool {
        if !self.is_empty() && self.peek().token_type == t_type {
            self.get_next();
            return true;
        }
        false
    }

    fn consume(&mut self, t_type: TokenType, message: &str) -> Result<Token, ParseError> {
        if !self.is_empty() && self.peek().token_type == t_type {
            Ok(self.get_next())
        } else {
            Err(ParseError {
                message: message.to_string(),
                token: Some(self.peek()),
            })
        }
    }

    pub fn parse(&mut self) -> Result<Vec<Statement>, ParseError> {
        let mut statements = Vec::new();
        while !self.is_empty() && self.peek().token_type != TokenType::EOF {
            statements.push(self.declaration()?);
        }
        Ok(statements)
    }

    fn declaration(&mut self) -> Result<Statement, ParseError> {
        if self.match_token(TokenType::FUN) {
            return self.function("function");
        }
        if self.match_token(TokenType::CLASS) {
            return self.class_declaration("class");
        }
        if self.match_token(TokenType::VAR) {
            return self.var_declaration();
        }

        self.statement()
    }

    fn statement(&mut self) -> Result<Statement, ParseError> {
        if self.match_token(TokenType::FOR) {
            return self.for_statement();
        }

        if self.match_token(TokenType::IF) {
            return self.if_statement();
        }
        if self.match_token(TokenType::PRINT) {
            return self.print_statement();
        }
        if self.match_token(TokenType::RETURN) {
            return self.return_statement();
        }
        if self.match_token(TokenType::WHILE) {
            return self.while_statement();
        }
        if self.match_token(TokenType::LEFT_BRACE) {
            return Ok(Statement::Block(self.block()?));
        }

        self.expression_statement()
    }
    fn class_declaration(&mut self, kind: &str) -> Result<Statement, ParseError> {
        let name = self.consume(TokenType::IDENTIFIER, &format!("Expect {} name.", kind))?;
        let super_class = if self.peek().token_type == TokenType::LESS {
            self.consume(TokenType::LESS, "")?;
            let inherits_from = self.consume(TokenType::IDENTIFIER, "Expect superclass name.")?;
            if name.lexeme == inherits_from.lexeme {
                return Err(ParseError {
                    message: "A class can't inherit from itself.".to_string(),
                    token: Some(inherits_from),
                });
            }
            Some(inherits_from)
        } else {
            None
        };
        self.consume(TokenType::LEFT_BRACE, "Expect '{' before class body.")?;

        let mut methods = Vec::new();

        while !self.check(TokenType::RIGHT_BRACE) && !self.is_empty() {
            methods.push(self.function("method")?);
        }

        self.consume(TokenType::RIGHT_BRACE, "Expect '}' after class body.")?;

        Ok(Statement::Class {
            name,
            body: methods,
            parameters: Vec::new(),
            inherits: super_class,
        })
    }
    fn return_statement(&mut self) -> Result<Statement, ParseError> {
        let keyword = self.previous.clone().unwrap();
        let mut value = None;

        if !self.check(TokenType::SEMICOLON) {
            value = Some(self.expression()?);
        }

        self.consume(TokenType::SEMICOLON, "Expect ';' after return value.")?;
        Ok(Statement::Return { keyword, value })
    }
    fn function(&mut self, kind: &str) -> Result<Statement, ParseError> {
        let name = self.consume(TokenType::IDENTIFIER, &format!("Expect {} name.", kind))?;

        self.consume(
            TokenType::LEFT_PAREN,
            &format!("Expect '(' after {} name.", kind),
        )?;
        let mut parameters = Vec::new();

        if !self.check(TokenType::RIGHT_PAREN) {
            loop {
                parameters.push(self.consume(TokenType::IDENTIFIER, "Expect parameter name.")?);

                if !self.match_token(TokenType::COMMA) {
                    break;
                }
            }
        }
        self.consume(TokenType::RIGHT_PAREN, "Expect ')' after parameters.")?;

        self.consume(
            TokenType::LEFT_BRACE,
            &format!("Expect '{{' before {} body.", kind),
        )?;
        let body = self.block()?;

        Ok(Statement::Function {
            name,
            params: parameters,
            body,
        })
    }
    fn for_statement(&mut self) -> Result<Statement, ParseError> {
        self.consume(TokenType::LEFT_PAREN, "Expect '(' after 'for'.")?;

        let initializer = if self.match_token(TokenType::SEMICOLON) {
            None
        } else if self.match_token(TokenType::VAR) {
            let name = self.consume(TokenType::IDENTIFIER, "Expect variable name.")?;
            let mut init = None;
            if self.match_token(TokenType::EQUAL) {
                init = Some(self.expression()?);
            }
            self.consume(
                TokenType::SEMICOLON,
                "Expect ';' after variable declaration.",
            )?;
            Some(Box::new(Statement::Var {
                name,
                initializer: init,
            }))
        } else {
            let expr = self.expression()?;
            self.consume(TokenType::SEMICOLON, "Expect ';' after expression.")?;
            Some(Box::new(Statement::Expression(expr)))
        };

        let condition = if !self.match_token(TokenType::SEMICOLON) {
            Some(self.expression()?)
        } else {
            None
        };
        self.consume(TokenType::SEMICOLON, "Expect ';' after loop condition.")?;

        let increment = if !self.match_token(TokenType::RIGHT_PAREN) {
            let expr = self.expression()?;
            self.consume(TokenType::RIGHT_PAREN, "Expect ')' after for clauses.")?;
            Some(expr)
        } else {
            None
        };
        let body = Box::new(self.declaration()?);

        Ok(Statement::For {
            initializer,
            condition,
            increment,
            body,
        })
    }
    fn while_statement(&mut self) -> Result<Statement, ParseError> {
        self.consume(TokenType::LEFT_PAREN, "Expect '(' after 'while'.")?;
        let condition = self.expression()?;
        self.consume(TokenType::RIGHT_PAREN, "Expect ')' after condition.")?;

        let body = Box::new(self.declaration()?);

        Ok(Statement::While { condition, body })
    }
    fn if_statement(&mut self) -> Result<Statement, ParseError> {
        self.consume(TokenType::LEFT_PAREN, "Expect '(' after 'if'.")?;
        let condition = self.expression()?;
        self.consume(TokenType::RIGHT_PAREN, "Expect ')' after if condition.")?;

        let then_branch = Box::new(self.declaration()?);

        let mut else_branch = None;
        if self.match_token(TokenType::ELSE) {
            else_branch = Some(Box::new(self.declaration()?));
        }

        Ok(Statement::If {
            condition,
            then_branch,
            else_branch,
        })
    }
    fn block(&mut self) -> Result<Vec<Statement>, ParseError> {
        let mut statements = Vec::new();

        // Keep parsing declarations until we see '}' or hit EOF
        while !self.is_empty() && self.peek().token_type != TokenType::RIGHT_BRACE {
            statements.push(self.declaration()?);
        }

        self.consume(TokenType::RIGHT_BRACE, "Expect '}' after block.")?;
        Ok(statements)
    }
    fn var_declaration(&mut self) -> Result<Statement, ParseError> {
        let name = self.consume(TokenType::IDENTIFIER, "Expect variable name.")?;

        let mut initializer = None;
        if self.match_token(TokenType::EQUAL) {
            initializer = Some(self.expression()?);
        }

        self.consume(
            TokenType::SEMICOLON,
            "Expect ';' after variable declaration.",
        )?;
        Ok(Statement::Var { name, initializer })
    }

    fn print_statement(&mut self) -> Result<Statement, ParseError> {
        let value = self.expression()?;
        self.consume(TokenType::SEMICOLON, "Expect ';' after value.")?;
        Ok(Statement::Print(value))
    }

    fn expression_statement(&mut self) -> Result<Statement, ParseError> {
        let expr = self.expression()?;
        self.consume(TokenType::SEMICOLON, "Expect ';' after expression.")?;
        Ok(Statement::Expression(expr))
    }

    pub fn expression(&mut self) -> Result<Expression, ParseError> {
        self.assignment()
    }

    pub fn assignment(&mut self) -> Result<Expression, ParseError> {
        let expr = self.or()?;

        if self.match_token(TokenType::EQUAL) {
            let equals = self.previous.clone().unwrap();
            let value = self.assignment()?;

            match expr {
                Expression::Variable { token, id } => {
                    return Ok(Expression::Assignment {
                        name: token,
                        value: Box::new(value),
                        id,
                    });
                }

                Expression::Get { object, name } => {
                    return Ok(Expression::Set {
                        object,
                        name,
                        value: Box::new(value),
                    });
                }

                _ => {
                    return Err(ParseError {
                        message: "Invalid assignment target.".to_string(),
                        token: Some(equals),
                    });
                }
            }
        }
        Ok(expr)
    }

    fn or(&mut self) -> Result<Expression, ParseError> {
        let mut expr = self.and()?;

        while self.match_token(TokenType::OR) {
            let operator = self.previous.clone().unwrap();
            let right = self.and()?;
            expr = Expression::Logical {
                left: Box::new(expr),
                operator,
                right: Box::new(right),
            };
        }
        Ok(expr)
    }

    fn and(&mut self) -> Result<Expression, ParseError> {
        let mut expr = self.equality()?;

        while self.match_token(TokenType::AND) {
            let operator = self.previous.clone().unwrap();
            let right = self.equality()?;
            expr = Expression::Logical {
                left: Box::new(expr),
                operator,
                right: Box::new(right),
            };
        }
        Ok(expr)
    }

    pub fn primary(&mut self) -> Result<Expression, ParseError> {
        if !self.is_empty() {
            let next = self.get_next();

            if matches!(next.token_type, TokenType::LEFT_PAREN) {
                let exp = self.expression()?;
                self.consume(TokenType::RIGHT_PAREN, "Expect ')' after expression.")?;
                return Ok(Expression::Grouping(Box::new(exp)));
            }
            if next.token_type == TokenType::THIS {
                let id = self.counter;
                self.counter += 1;
                return Ok(Expression::This { keyword: next, id });
            }
            if next.token_type == TokenType::SUPER {
                let keyword = next;

                self.consume(TokenType::DOT, "Expect '.' after 'super'.")?;

                let method =
                    self.consume(TokenType::IDENTIFIER, "Expect superclass method name.")?;

                let id = self.counter;
                self.counter += 1;

                return Ok(Expression::Super { method, id });
            }
            if next.is_primary() {
                return Ok(Expression::Literal(next.get_value_type_literal()));
            }

            if next.token_type == TokenType::IDENTIFIER {
                let id = self.counter;
                self.counter += 1;
                return Ok(Expression::Variable { token: next, id });
            }

            return Err(ParseError {
                token: Some(next),
                message: "Expect expression.".to_string(),
            });
        }

        panic!("primary panic")
    }

    pub fn equality(&mut self) -> Result<Expression, ParseError> {
        let mut expr = self.comparison()?;

        while !self.is_empty() && self.peek().is_equality() {
            let operator = self.get_next();
            let right = self.comparison()?;
            expr = Expression::Binary(BinaryExpression {
                left: Box::new(expr),
                operator,
                right: Box::new(right),
            });
        }
        Ok(expr)
    }

    pub fn comparison(&mut self) -> Result<Expression, ParseError> {
        let mut expr = self.term()?;

        while !self.is_empty() && self.peek().is_comparison() {
            let operator = self.get_next();
            let right = self.term()?;
            expr = Expression::Binary(BinaryExpression {
                left: Box::new(expr),
                operator,
                right: Box::new(right),
            });
        }
        Ok(expr)
    }

    pub fn term(&mut self) -> Result<Expression, ParseError> {
        let mut expr = self.factor()?;

        while !self.is_empty() && self.peek().is_term() {
            let operator = self.get_next();
            let right = self.factor()?;
            expr = Expression::Binary(BinaryExpression {
                left: Box::new(expr),
                operator,
                right: Box::new(right),
            });
        }
        Ok(expr)
    }

    pub fn factor(&mut self) -> Result<Expression, ParseError> {
        let mut expr = self.unary()?;

        while !self.is_empty() && self.peek().is_factor() {
            let operator = self.get_next();
            let right = self.unary()?;
            expr = Expression::Binary(BinaryExpression {
                left: Box::new(expr),
                operator,
                right: Box::new(right),
            });
        }
        Ok(expr)
    }

    pub fn unary(&mut self) -> Result<Expression, ParseError> {
        if !self.is_empty() && self.peek().is_unary() {
            let operator = self.get_next();
            let right = self.unary()?;
            return Ok(Expression::Unary {
                operator,
                right: Box::new(right),
            });
        }
        self.call()
    }

    fn call(&mut self) -> Result<Expression, ParseError> {
        let mut expr = self.primary()?;

        loop {
            if self.match_token(TokenType::LEFT_PAREN) {
                expr = self.finish_call(expr)?;
            } else if self.match_token(TokenType::DOT) {
                let name = self.consume(TokenType::IDENTIFIER, "Expect property name after '.'")?;
                expr = Expression::Get {
                    object: Box::new(expr),
                    name,
                };
            } else {
                break;
            }
        }

        Ok(expr)
    }

    fn finish_call(&mut self, callee: Expression) -> Result<Expression, ParseError> {
        let mut arguments = Vec::new();
        if !self.check(TokenType::RIGHT_PAREN) {
            loop {
                arguments.push(self.expression()?);
                if !self.match_token(TokenType::COMMA) {
                    break;
                }
            }
        }

        let paren = self.consume(TokenType::RIGHT_PAREN, "Expect ')' after arguments.")?;

        Ok(Expression::Call {
            caller: Box::new(callee),
            parent: paren,
            arguments,
        })
    }
    pub fn get_next(&mut self) -> Token {
        if let Some((_, token)) = self.tokens.next() {
            self.previous = Some(token.clone());
            token.clone()
        } else {
            panic!("get next panic")
        }
    }

    pub fn peek(&mut self) -> Token {
        if let Some((_, token)) = self.tokens.peek() {
            token.clone().clone()
        } else {
            panic!("peek panic")
        }
    }
    pub fn check(&mut self, t_type: TokenType) -> bool {
        if self.is_empty() {
            return false;
        }
        self.peek().token_type == t_type
    }
    pub fn is_empty(&mut self) -> bool {
        self.tokens.peek().is_none()
    }
}
