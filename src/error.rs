use crate::{lexer_error,parser_error,evaluator_error};

pub enum Error{
    Lexer{error:lexer_error::LexerError},
    Parser{error:parser_error::ParserError},
    Evaluator{error:evaluator_error::EvaluatorError}

}