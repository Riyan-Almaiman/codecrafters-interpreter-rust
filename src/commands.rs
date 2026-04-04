use crate::{evaluator::ValueType, expression::Expression, token::{Token, TokenType}};

impl Token {
      pub fn is_command(&self) -> bool {
       match self.token_type {
            TokenType::PRINT => true,

            _ => return false,
        }
    
    }
    pub fn run(&self , arg: ValueType ) -> ValueType {
        match self.token_type {
            TokenType::PRINT => {
                    Token::print_cmd(arg)
            }
            _ => unimplemented!(),
        }
    }

    fn print_cmd(arg: ValueType) -> ValueType {
            println!("{}", arg.to_string());
            return ValueType::Void

    }
}
