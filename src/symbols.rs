use crate::parameter;

enum Symbols{
    Function{name:String,parameters:Vec<parameter::Parameter>,return_value:FunctionReturnType}
}

enum FunctionReturnType{
    Uint,
    Int,
    Float,
    String,
    Bool,
    Any,
    Void
}