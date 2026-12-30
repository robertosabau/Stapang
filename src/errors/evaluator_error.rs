use std::fmt;

pub struct EvaluatorError{
    pub kind: ErrorType,
    pub line: usize,
    pub file: String,
}
#[derive(PartialEq)]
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
    InitializedArrayWithLenghtExpected{number:usize},
    FunctionExpected,
    DoesNotImplement{origin:String,function:String},
    IntentChangingConstValue,
    MaxRecursionDepthExceeded,
}
//Implementation to display the evaluator errors
impl fmt::Display for EvaluatorError{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.kind==ErrorType::InternarError{
            return write!(f,"Internal Error: An unexpected error occurred inside the interpreter");
        }
        let msg = match &self.kind {
            ErrorType::BooleanExpected => "Boolean value expected at the top of the stack".to_string(),
            ErrorType::StackEmpty { expected, found } =>{ 
                if *expected==1{
                    format!("Expected {} value in the stack but found only {}", expected,found)
                }
                else{
                    format!("Expected {} values in the stack but found only {}", expected,found)
                }
            },
            ErrorType::VariableNotDefined { name } => format!("Variable '{}' is not defined", name),
            ErrorType::ArrayNotDefined { name } => format!("Array '{}' is not defined'", name),
            ErrorType::InternarError => unreachable!(),
            ErrorType::OutOfBound => "Attempted to access an array position out of bounds".to_string(),
            ErrorType::InvalidType => "Invalid type used".to_string(),
            ErrorType::DivisionByZero => "Division by zero in".to_string(),
            ErrorType::ReadError => "Unable to read from standard input".to_string(),
            ErrorType::ConversionError { value, format } => format!("Failed to convert \"{}\" into {}", value,format),
            ErrorType::InvalidValue => "Attempted to assign an incompatible value to a variable or array position".to_string(),
            ErrorType::VariableNotInicializated { name } => format!("Variable '{}' is not initialized", name),
            ErrorType::ArrayNotInicializated { name, position } => format!("Position {} in array '{}' is not initialized",position, name),
            ErrorType::SymbolRedefined { name } => format!("Tried to redefine symbol {}", name),
            ErrorType::AritmeticOverflow { operator, num1, num2 } => format!("Arithmetic overflow while evaluating {} {} {}", num1,operator,num2),
            ErrorType::MemoryAllocationFailed { byte } => format!("iled to allocate {} bytes", byte),
            ErrorType::SymbolNotDefined { name } => format!("{} not defined", name),
            ErrorType::InvalidArgument => "Invalid argument".to_string(),
            ErrorType::InvalidReturnValue => "Invalid return value".to_string(),
            ErrorType::InitializedArrayWithLenghtExpected { number } => format!("An array initializer of lenght {}", number),
            ErrorType::FunctionExpected => "Function expected".to_string(),
            ErrorType::DoesNotImplement { origin, function } => format!("{} does not implement {}", origin,function),
            ErrorType::IntentChangingConstValue => "Tried to modify a constant used".to_string(),
            ErrorType::MaxRecursionDepthExceeded => "Recursion depth limit exceeded".to_string(),
        };
        write!(f, "Runtime Error: {} in line {} in file {}", msg, self.line, self.file)
    }
}