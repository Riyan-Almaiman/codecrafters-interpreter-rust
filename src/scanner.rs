use crate::token::{NumberType, Token, TokenType};
use std::num::{ParseFloatError, ParseIntError};
use std::{
    fmt::format,
    iter::{Peekable, Scan},
    str::CharIndices,
};

pub struct Scanner<'a> {
    pub chars: Peekable<CharIndices<'a>>,
    pub tokens: Vec<Token>,
    pub start: usize,
    pub current: usize,
    pub line: usize,
    pub errors: Vec<String>,
}

impl<'a> Scanner<'a> {
    pub fn new(source: &'a str) -> Self {
        Self {
            chars: source.char_indices().peekable(),
            tokens: Vec::new(),
            start: 0,
            current: 0,
            line: 1,
            errors: Vec::new(),
        }
    }
    pub fn parse_number(&self, num: &str) -> NumberType {
        if num.contains('.') {
            NumberType::Float(num.parse::<f64>().unwrap())
        } else {
            NumberType::Int(num.parse::<isize>().unwrap())
        }

    }
    pub fn scan(mut self) -> Self {
         loop {
             if !self.advance() {
                 break;
             }
        }
        self
    }

    pub fn parse_char(&mut self, c: char) {
        match c {
            '\n' => {
                self.line += 1;
            }
            '\r' => {}
            ' ' => self.traverse_blanks(),
            '\t' => self.traverse_blanks(),

            '(' => {
                self.tokens.push(Token {
                    token_type: TokenType::LEFT_PAREN,
                    lexeme: "(".to_string(),
                    line: self.line,
                    literal: "null".to_string(),
                });
            }
            ')' => {
                self.tokens.push(Token {
                    token_type: TokenType::RIGHT_PAREN,
                    lexeme: ")".to_string(),
                    line: self.line,
                    literal: "null".to_string(),
                });
            }
            '{' => {
                self.tokens.push(Token {
                    token_type: TokenType::LEFT_BRACE,
                    lexeme: "{".to_string(),
                    line: self.line,
                    literal: "null".to_string(),
                });
            }
            '}' => {
                self.tokens.push(Token {
                    token_type: TokenType::RIGHT_BRACE,
                    lexeme: "}".to_string(),
                    line: self.line,
                    literal: "null".to_string(),
                });
            }
            ',' => {
                self.tokens.push(Token {
                    token_type: TokenType::COMMA,
                    lexeme: ",".to_string(),
                    line: self.line,
                    literal: "null".to_string(),
                });
            }
            '.' => {
                self.tokens.push(Token {
                    token_type: TokenType::DOT,
                    lexeme: ".".to_string(),
                    line: self.line,
                    literal: "null".to_string(),
                });
            }
            '-' => {
                self.tokens.push(Token {
                    token_type: TokenType::MINUS,
                    lexeme: "-".to_string(),
                    line: self.line,
                    literal: "null".to_string(),
                });
            }
            '+' => {
                self.tokens.push(Token {
                    token_type: TokenType::PLUS,
                    lexeme: "+".to_string(),
                    line: self.line,
                    literal: "null".to_string(),
                });
            }
            ';' => {
                self.tokens.push(Token {
                    token_type: TokenType::SEMICOLON,
                    lexeme: ";".to_string(),
                    line: self.line,
                    literal: "null".to_string(),
                });
            }
            '/' => {
                if self.peek() == Some('/') {
                    self.go_to_next_line();
                } else {
                    self.tokens.push(Token {
                        token_type: TokenType::SLASH,
                        lexeme: "/".to_string(),
                        line: self.line,
                        literal: "null".to_string(),
                    });
                }
            }
            '*' => {
                self.tokens.push(Token {
                    token_type: TokenType::STAR,
                    lexeme: "*".to_string(),
                    line: self.line,
                    literal: "null".to_string(),
                });
            }

            '=' => {
                if self.peek() == Some('=') {
                    self.chars.next();
                    self.tokens.push(Token {
                        token_type: TokenType::EQUAL_EQUAL,
                        lexeme: "==".to_string(),
                        line: self.line,
                        literal: "null".to_string(),
                    });
                } else {
                    self.tokens.push(Token {
                        token_type: TokenType::EQUAL,
                        lexeme: "=".to_string(),
                        line: self.line,
                        literal: "null".to_string(),
                    });
                }
            }
            '!' => {
                if self.peek() == Some('=') {
                    self.chars.next();
                    self.tokens.push(Token {
                        token_type: TokenType::BANG_EQUAL,
                        lexeme: "!=".to_string(),
                        line: self.line,
                        literal: "null".to_string(),
                    });
                } else {
                    self.tokens.push(Token {
                        token_type: TokenType::BANG,
                        lexeme: "!".to_string(),
                        line: self.line,
                        literal: "null".to_string(),
                    });
                }
            }
            '<' => {
                if self.peek() == Some('=') {
                    self.chars.next();
                    self.tokens.push(Token {
                        token_type: TokenType::LESS_EQUAL,
                        lexeme: "<=".to_string(),
                        line: self.line,
                        literal: "null".to_string(),
                    });
                } else {
                    self.tokens.push(Token {
                        token_type: TokenType::LESS,
                        lexeme: "<".to_string(),
                        line: self.line,
                        literal: "null".to_string(),
                    });
                }
            }
            '>' => {
                if self.peek() == Some('=') {
                    self.chars.next();
                    self.tokens.push(Token {
                        token_type: TokenType::GREATER_EQUAL,
                        lexeme: ">=".to_string(),
                        line: self.line,
                        literal: "null".to_string(),
                    });
                } else {
                    self.tokens.push(Token {
                        token_type: TokenType::GREATER,
                        lexeme: ">".to_string(),
                        line: self.line,
                        literal: "null".to_string(),
                    });
                }
            }
            '"' => {
                self.find_string_literal();
            }
            _ => {
                if Self::isDigit(c) {
                    let next = self.find_number(c);
                    if let Some(c) = next {
                        self.parse_char(c);
                    }
                } else if Self::isAlpha(c) {
                    let next = self.parse_identifier(c);
                    if let Some(c) = next {
                        self.parse_char(c);
                    }
                } else {
                    self.errors.push(self.format_char_error(c));
                }
            }
        };
    }
    pub fn advance(&mut self) -> bool {
        if let Some((i, c)) = self.chars.next() {
            self.parse_char(c);
            true
        } else {
            self.tokens.push(Token {
                token_type: TokenType::EOF,
                lexeme: "".to_string(),
                line: self.line,
                literal: "null".to_string(),
            });
            false
        }
    }
    pub fn find_number(&mut self, n: char) -> Option<char> {
        let mut number = String::new();
        let mut decimals = String::new();
        let mut found_dot = false;
        let mut next = None;
        number.push(n);
        while let Some((i, c)) = self.chars.next() {
            if c == '.' {
                if found_dot {
                    break;
                }
                found_dot = true;
            } else {
                if Self::isDigit(c) {
                    if !found_dot {
                        number.push(c);
                    } else {
                        decimals.push(c);
                    }
                } else {
                    next = Some(c);
                    break;
                }
            }
        }

        let literal = if decimals.is_empty() {
            "0".to_string()
        } else {
            let mut dec = String::new();
            let mut found_non_zero = false;
            for (i, d) in decimals.char_indices().rev() {
                if !found_non_zero {
                    if d != '0' {
                        found_non_zero = true;
                        dec.push(d);
                    }
                } else {
                    dec.push(d);
                }
            }
            if dec.is_empty() {
                "0".to_string()
            } else {
                dec.chars().rev().collect()
            }
        };
        let lexeme = if decimals.is_empty() {
            number.clone()
        } else {
            format!("{}.{}", number, decimals)
        };
        self.tokens.push(Token {
            token_type: TokenType::NUMBER(self.parse_number(lexeme.as_str())),
            lexeme: lexeme,
            literal: format!("{}.{}", number, literal),
            line: self.line,
        });
        next
    }

    pub fn parse_identifier(&mut self, c: char) -> Option<char> {
        let mut identifier = String::new();
        identifier.push(c);
        let mut next = None;
        while let Some((i, c)) = self.chars.next() {
            if c.is_whitespace() {
                break;
            }
            if !Self::isAlpha(c) && !Self::isDigit(c) {
                next = Some(c);
                break;
            }

            identifier.push(c);
        }
        let token_type = Token::match_identifier(&identifier);
        self.tokens.push(Token {
            token_type,
            lexeme: identifier,
            literal: "null".to_string(),
            line: self.line,
        });
        next
    }
    pub fn find_string_literal(&mut self) {
        let mut literal = String::new();

        while let Some((i, c)) = self.chars.next() {
            if c == '"' {
                self.tokens.push(Token {
                    token_type: TokenType::STRING,
                    lexeme: format!("\"{}\"", literal),
                    literal: literal.clone(),
                    line: self.line,
                });
                return;
            } else {
                if c == '\n' {
                    self.errors.push(self.format_string_literal_error());
                    self.line += 1;
                    return;
                }

                literal.push(c);
            }
        }

        self.errors.push(self.format_string_literal_error());
    }
    pub fn traverse_blanks(&mut self) {
        loop {
            if let Some(c) = self.peek() {
                if c == '\n' {
                    self.line += 1;
                    self.chars.next();

                    continue;
                }
                if c != ' ' && c != '\t' {
                    break;
                }
            } else {
                break;
            }

            self.chars.next();
        }
    }
    pub fn isAlpha(c: char) -> bool {
        return (c >= 'a' && c <= 'z') || (c >= 'A' && c <= 'Z') || c == '_';
    }
    pub fn isDigit(c: char) -> bool {
        return c >= '0' && c <= '9';
    }
    pub fn go_to_next_line(&mut self) {
        loop {
            if self.peek() == Some('\n') || self.chars.peek().is_none() {
                self.line += 1;
                self.chars.next();
                break;
            }
            self.chars.next();
        }
    }
    pub fn peek(&mut self) -> Option<char> {
        match self.chars.peek() {
            Some((_, c)) => Some(*c),
            None => None,
        }
    }
    pub fn format_char_error(&self, c: char) -> String {
        format!(
            "[line {}] Error: Unexpected character: {}",
            self.line.to_string(),
            c
        )
    }
    pub fn format_string_literal_error(&self) -> String {
        format!(
            "[line {}] Error: Unterminated string.",
            self.line.to_string(),
        )
    }
}
