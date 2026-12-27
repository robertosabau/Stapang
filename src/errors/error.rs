use crate::{errors::lexer_error,errors::parser_error,errors::evaluator_error};

pub enum Error{
    Lexer{error:lexer_error::LexerError},
    Parser{error:parser_error::ParserError},
    Evaluator{error:evaluator_error::EvaluatorError}

}