use std::fmt;

pub struct LexerError{
    pub kind: ErrorType,
    pub line: usize,
    pub file:String,
}
pub enum ErrorType{
    UnclosedString,
    InvalidCharacter{car:char},
    InvalidIndentifier{ide:String},
    InvalidNumber{num:String},
}
//Implementation to display the lexer errors
impl fmt::Display for LexerError{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let msg = match &self.kind {
            ErrorType::UnclosedString => "Unterminated string".to_string(),
            ErrorType::InvalidCharacter { car } => format!("Invalid character '{}'", car),
            ErrorType::InvalidIndentifier { ide } => format!("Invalid identifier \"{}\"", ide),
            ErrorType::InvalidNumber { num } => format!("Invalid number \"{}\"", num),
        };
        write!(f, "Syntax Error: {} found in line {} in file {}", msg, self.line, self.file)
    }
}