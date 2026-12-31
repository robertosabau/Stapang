#[derive(Debug, Clone,PartialEq)]
pub struct Token{
    pub kind: TokenType,
    pub line: u32,
}
#[derive(Clone,Debug, PartialEq, PartialOrd)]
pub enum TokenType{
    //Keyworlds instructions
    Pop, //Take out first element of the Stack
    Copy, //Copy the value on the top in a variable/position
    Push, //Put an element on the of the Stack
    Print, //Print the first element of the Stack
    Println, //Print the first element of the Stack with an line jump
    If, //Conditional
    Else, //An else situation
    While, //Loop
    Var, //Declaration variable
    Arr, //Declaration array
    Read, //Read keyworld
    Parse, //Parse value in stack
    Function, //Instruction to declare functions
    Return, //Instruction to return
    Do, //Instruction to do functions
    Increment, //Instruction to up 1 value a numeric value
    Decrement, //Instruction to down 1 value a numeric value
    Include, //Instruction to include a file
    //Keyworld no instructions
    True, //Boolean true
    False, //Boolean false
    Const, //To set an array or variable constant value
    //Operators
    Add, // +
    Sub, // -
    Mult, // *
    Div, // /
    Mod, // %
    Equ, // =
    Greater, // >
    Less, // <
    GreaterEqu, //>=
    LessEqu, //<=
    Not, // Not
    And, //AND
    Or, //OR
    //Values
    Ide{value:Box<str>}, //Variable
    Num{num_kind:NumberType}, //Number
    Str{value:Box<str>}, //String
    //Types
    FloatType, //Type for float numbers
    IntType, //Type for integers
    UIntType, //Type for index numbers
    BoolType, //Type for boolean values
    StrType, //Type for strings
    AnyType, //Type to have every value posible
    //Especial Caracters
    OPA, //Open Parentesis
    CPA, //Close Parentesis
    OCB, //Open Curvy Bracket
    CCB, //Close Curvy Bracket
    OBR, //Open Bracket
    CBR, //Close Bracket
    COL, //Colon
    COM, //Comma
    DOT, //Dot
    NEL, //Newline
    Asign, //Equal
    EOL, // End of Line
}
#[derive(Clone,Debug, PartialEq, PartialOrd,Copy)]
pub enum NumberType{
    Uint(usize),
    Int(i64),
    Float(f64),
}