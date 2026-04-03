#[derive(Debug, Clone, PartialEq)]

pub enum TokenType {
    // Single-character tokens.
    LEFT_PAREN,
    RIGHT_PAREN,
    LEFT_BRACE,
    RIGHT_BRACE,
    COMMA,
    DOT,
    MINUS,
    PLUS,
    SEMICOLON,
    SLASH,
    STAR,

    // One or two character tokens.
    BANG,
    BANG_EQUAL,
    EQUAL,
    EQUAL_EQUAL,
    GREATER,
    GREATER_EQUAL,
    LESS,
    LESS_EQUAL,
    // Literals.
    IDENTIFIER,
    STRING,
    NUMBER,

    // Keywords.
    AND,
    CLASS,
    ELSE,
    FALSE,
    FUN,
    FOR,
    IF,
    NIL,
    OR,
    PRINT,
    RETURN,
    SUPER,
    THIS,
    TRUE,
    VAR,
    WHILE,

    EOF,
}
#[derive(Debug, Clone)]
pub struct Token {
    pub(crate) token_type: TokenType,
    pub lexeme: String,
    pub literal: String,
    pub line: usize,
}

impl Token {
    pub fn to_string(&self) -> String {
        match &self.token_type {
            _ => format!("{:?} {} {}", self.token_type, self.lexeme, self.literal),
        }
    }
    pub fn match_identifier(s: &str) -> TokenType {
        match s {
            "and" => TokenType::AND,
            "class" => TokenType::CLASS,
            "else" => TokenType::ELSE,
            "false" => TokenType::FALSE,
            "for" => TokenType::FOR,
            "fun" => TokenType::FUN,
            "if" => TokenType::IF,
            "nil" => TokenType::NIL,
            "or" => TokenType::OR,
            "print" => TokenType::PRINT,
            "return" => TokenType::RETURN,
            "super" => TokenType::SUPER,
            "this" => TokenType::THIS,
            "true" => TokenType::TRUE,
            "var" => TokenType::VAR,
            "while" => TokenType::WHILE,
            _ => TokenType::IDENTIFIER,
        }
    }
    pub fn is_operator(&self) -> Option<String> {
        let op = match self.token_type {
            TokenType::BANG => "!",
            TokenType::BANG_EQUAL => "!=",
            TokenType::EQUAL => "=",
            TokenType::EQUAL_EQUAL => "==",
            TokenType::GREATER => ">",
            TokenType::GREATER_EQUAL => ">=",
            TokenType::LESS => "<",
            TokenType::LESS_EQUAL => "<=",
            TokenType::PLUS => "+",
            TokenType::MINUS => "-",
            TokenType::STAR => "*",
            TokenType::SLASH => "/",
            _ => return None,
        };

        Some(op.to_string())
    }
    pub fn is_literal(&self) -> Option<String> {
        let op = match self.token_type {
            TokenType::NUMBER => &self.lexeme,
            TokenType::STRING => &self.lexeme,
            TokenType::TRUE => &self.lexeme,
            TokenType::FALSE => &self.lexeme,
            TokenType::NIL => &self.lexeme,
            _ => return None,
        };

        Some(op.to_string())
    }
    pub fn is_unary(&self) -> Option<String> {
        let op = match self.token_type {
            TokenType::MINUS => &self.lexeme,
            TokenType::BANG => &self.lexeme,

            _ => return None,
        };

        Some(op.to_string())
    }

    pub fn is_equality(&self) -> Option<String> {
        let op = match self.token_type {
            TokenType::BANG_EQUAL => &self.lexeme,
            TokenType::EQUAL_EQUAL => &self.lexeme,

            _ => return None,
        };

        Some(op.to_string())
    }
    pub fn is_comparison(&self) -> Option<String> {
        let op = match self.token_type {
            TokenType::GREATER => &self.lexeme,
            TokenType::GREATER_EQUAL => &self.lexeme,
            TokenType::LESS => &self.lexeme,
            TokenType::LESS_EQUAL => &self.lexeme,

            _ => return None,
        };

        Some(op.to_string())
    }
    pub fn is_factor(&self) -> Option<String> {
        let op = match self.token_type {
            TokenType::SLASH => &self.lexeme,
            TokenType::STAR => &self.lexeme,

            _ => return None,
        };

        Some(op.to_string())
    }
    pub fn is_term(&self) -> Option<String> {
        let op = match self.token_type {
            TokenType::PLUS => &self.lexeme,
            TokenType::MINUS => &self.lexeme,

            _ => return None,
        };

        Some(op.to_string())
    }


}
