pub struct EvaluatorError{
    pub kind: ErrorType,
    pub line: usize,
    pub file:String,
}
pub enum ErrorType{
    BooleanExpected,
    StackEmpty{expected:u8,found:u8},
    VariableNotDefined{name:String},
    ArrayNotDefined{name:String},
    InternarError,
    OutOfBound,
    InvalidType,
    DivisionByZero,
    ReadError,
    ConversionError{value:String,format:String},
    InvalidValue,
    VariableNotInicializated{name:String},
    ArrayNotInicializated{name:String,position:usize},
    SymbolRedefined{name:String},
    AritmeticOverflow{operator:String,num1:String,num2:String},
    MemoryAllocationFailed{byte:usize},
    SymbolNotDefined{name:String},
    InvalidArgument,
    InvalidReturnValue,
    InitializedArrayWithLenghtExpected{number:usize}
}