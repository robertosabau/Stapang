use std::fmt;

pub struct ParserError{
    pub kind: ErrorType,
    pub line: usize,
    pub file:String,
}
pub enum ErrorType{
    KeyWorldExpected,
    ValueExcepted,
    SemiColonExpected,
    OpenBracketExpected,
    CloseBrakectExpected,
    NumberExpected,
    OpenCurvyBrackedExpected,
    CloseCurvyBrackedExpected,
    ColonExpected,
    TypeExpected,
    IdentifierExpected,
    OpenParenthesisExpected,
    CloseParenthesisExpected,
    CommaExpected,
    StructureExpected,
    StringExpected,
    AsignedValueExpected,
}

//Implementation to display the parser errors
impl fmt::Display for ParserError{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let msg = match &self.kind {
            ErrorType::KeyWorldExpected => "Keyword".to_string(),
            ErrorType::ValueExcepted => "Value".to_string(),
            ErrorType::SemiColonExpected => "';'".to_string(),
            ErrorType::OpenBracketExpected => "'['".to_string(),
            ErrorType::CloseBrakectExpected => "']'".to_string(),
            ErrorType::NumberExpected => "An unsigned number".to_string(),
            ErrorType::OpenCurvyBrackedExpected => "'{{'".to_string(),
            ErrorType::CloseCurvyBrackedExpected => "'}}'".to_string(),
            ErrorType::ColonExpected => "':'".to_string(),
            ErrorType::TypeExpected => "Type".to_string(),
            ErrorType::IdentifierExpected => "Identifier".to_string(),
            ErrorType::OpenParenthesisExpected => "'('".to_string(),
            ErrorType::CloseParenthesisExpected => "')'".to_string(),
            ErrorType::CommaExpected => "','".to_string(),
            ErrorType::StructureExpected => "data structure".to_string(),
            ErrorType::StringExpected => "string".to_string(),
            ErrorType::AsignedValueExpected => "asign value".to_string(),
        };
        write!(f, "Syntax Error: {} expected in line {} in file {}", msg, self.line, self.file)
    }
}