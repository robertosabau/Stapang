use crate::structures::parameter;
use crate::node;

#[derive(PartialEq,Clone,Debug)]
pub struct Function{
    pub parameters:Vec<parameter::Parameter>,
    pub actions:Vec<node::Node>,
    pub return_value:FunctionReturnType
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