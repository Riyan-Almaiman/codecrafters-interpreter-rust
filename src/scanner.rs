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
    pub done: bool
}

impl<'a> Scanner<'a> {
    pub fn new(source: &'a str) -> Self {
        Self {
            chars: source.char_indices().peekable(),
            tokens: Vec::new(),
            start: 0,
            current: 0,
            line: 0,
            done: false
        }
    }

    pub fn advance(&mut self) -> char {
        if let Some((i, c)) = self.chars.next() {
             c
            }
            else {
                self.tokens.push(Token{token_type: TokenType::EOF,  lexeme: "".to_string(), line: 0, literal: "null".to_string()});
                self.done = true;
                return '\0'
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
