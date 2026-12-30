use crate::{errors::lexer_error,errors::parser_error,errors::evaluator_error};

use std::fmt;
pub enum Error{
    Lexer{error:lexer_error::LexerError},
    Parser{error:parser_error::ParserError},
    Evaluator{error:evaluator_error::EvaluatorError}

}
impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Lexer { error } => write!(f, "{}", error),
            Error::Parser { error } => write!(f, "{}", error),
            Error::Evaluator { error } => write!(f, "{}", error),
        }
    }
}