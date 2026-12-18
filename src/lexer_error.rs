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