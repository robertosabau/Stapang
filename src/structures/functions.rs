use crate::structures::parameter;
use crate::node;

#[derive(PartialEq,Clone,Debug)]
pub struct Function{
    pub parameters:Box<[parameter::Parameter]>,
    pub actions:Box<[node::Node]>,
    pub return_value:FunctionReturnType
}
#[derive(PartialEq,Clone,Debug,Copy)]
pub enum FunctionReturnType{
    Uint,
    Int,
    Float,
    String,
    Bool,
    Any,
    None
}