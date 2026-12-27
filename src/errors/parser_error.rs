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