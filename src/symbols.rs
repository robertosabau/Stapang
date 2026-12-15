use crate::parameter;
use crate::node;
#[derive(PartialEq,Clone,Debug)]
pub enum Symbols{
    Function{parameters:Vec<parameter::Parameter>,actions:Vec<node::Node>,return_value:FunctionReturnType}
}
#[derive(PartialEq,Clone,Debug)]
pub enum FunctionReturnType{
    Uint,
    Int,
    Float,
    String,
    Bool,
    Any,
    None
}