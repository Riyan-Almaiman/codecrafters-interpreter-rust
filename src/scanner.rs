use std::{
    iter::{Peekable, Scan},
    str::CharIndices,
};

use crate::token::{Token, TokenType};

pub struct Scanner<'a> {
   pub chars: Peekable<CharIndices<'a>>,
    pub tokens: Vec<Token>,
    pub start: usize,
    pub current: usize,
    pub line: usize,
    pub error_count: usize
}

impl<'a> Scanner<'a> {
    pub fn new(source: &'a str) -> Self {
        Self {
            chars: source.char_indices().peekable(),
            tokens: Vec::new(),
            start: 0,
            current: 0,
            line: 1,
            error_count: 0
        }
    }
    pub fn parse_char(&mut self, c: char) {
                match c {
                    '\n'=> {
                        self.line+=1;
                    }
                    '\r' => {}
                    '(' => {
                        self.tokens.push(Token{token_type: TokenType::LEFT_PAREN, lexeme: "(".to_string(), line: self.line, literal: "null".to_string()});
                    }
                    ')' => {
                        self.tokens.push(Token{token_type: TokenType::RIGHT_PAREN, lexeme: ")".to_string(),line: self.line, literal: "null".to_string()});
                    },
                     '{' => {
                        self.tokens.push(Token{token_type: TokenType::LEFT_BRACE, lexeme: "{".to_string(),line: self.line, literal: "null".to_string()});
                    }, '}' => {
                        self.tokens.push(Token{token_type: TokenType::RIGHT_BRACE, lexeme: "}".to_string(),line: self.line, literal: "null".to_string()});
                    }, ',' => {
                        self.tokens.push(Token{token_type: TokenType::COMMA, lexeme: ",".to_string(),line: self.line, literal: "null".to_string()});
                    },
                     '.' => {
                        self.tokens.push(Token{token_type: TokenType::DOT, lexeme: ".".to_string(), line: self.line,literal: "null".to_string()});
                    },
                        '-' => {
                        self.tokens.push(Token{token_type: TokenType::MINUS, lexeme: "-".to_string(),line: self.line, literal: "null".to_string()});
                    },    '+' => {
                        self.tokens.push(Token{token_type: TokenType::PLUS, lexeme: "+".to_string(), line: self.line,literal: "null".to_string()});
                    },
                        ';' => {
                        self.tokens.push(Token{token_type: TokenType::SEMICOLON, lexeme: ";".to_string(), line: self.line,literal: "null".to_string()});
                    },    '/' => {
                        self.tokens.push(Token{token_type: TokenType::SLASH, lexeme: "/".to_string(),line: self.line, literal: "null".to_string()});
                    },    '*' => {
                        self.tokens.push(Token{token_type: TokenType::STAR, lexeme: "*".to_string(), line: self.line, literal: "null".to_string()});
                    },

                    _ =>  {
                        self.tokens.push(Token{token_type: TokenType::ERROR(c.to_string()), lexeme: "".to_string(), line: self.line, literal: "null".to_string()});
                        self.error_count +=1;
                    }

                };


    }
    pub fn advance(&mut self) -> bool {
        if let Some((i, c)) = self.chars.next() {
             self.parse_char(c);
             true
            }
            else {
                self.tokens.push(Token{token_type: TokenType::EOF,   lexeme: "".to_string(), line: self.line,  literal: "null".to_string()});
                false
            }
    }

    pub fn at_end(&mut self) -> bool {
        if let Some(c) = self.chars.peek() {
            true
        } else {
            false
        }
    }
}
