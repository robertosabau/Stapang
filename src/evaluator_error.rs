pub struct EvaluatorError{
    pub kind: ErrorType,
    pub line: usize,
}
pub enum ErrorType{
    BooleanExpected,
    StackEmpty,
    VariableNotDefined{name:String},
    ArrayNotDefined{name:String},
    InternarError,
    OutOfBound,
    InvalidType,
    DivisionByZero,
    ReadError,
    NumericConversionError,
    InvalidValue,
    VariableNotInicializated{name:String},
    ArrayNotInicializated{name:String,position:usize},
    SymbolRedefined{name:String},
    AritmeticOverflow{operator:String,num1:String,num2:String}
}