use crate::structures::{node,variable,value_source,position_pairs,functions,parameter};
#[derive(PartialEq,Clone,Debug)]
pub struct IfData{
    pub instructions:Vec<node::Node>,
    pub else_instructions:Vec<node::Node>
}
#[derive(PartialEq,Clone,Debug)]
pub struct VarData{
    pub name: String,
    pub kind:variable::VariableType,
    pub asing_value:Option<value_source::ValueSource>,
    pub constant:bool
}
#[derive(PartialEq,Clone,Debug)]
pub struct ArrData{
    pub name: String,
    pub positions:position_pairs::PositionsPair,
    pub kind:variable::VariableType,
    pub asign_value:Option<Vec<value_source::ValueSource>>,
    pub constant:bool
}
#[derive(PartialEq,Clone,Debug)]
pub struct FunctionData{
    pub name:String,
    pub parameters:Vec<parameter::Parameter>,
    pub actions:Vec<node::Node>,
    pub return_value:functions::FunctionReturnType
}
#[derive(PartialEq,Clone,Debug)]
pub struct DoData{
    pub name: String,
    pub sublevels: Vec<String>,
    pub arguments: Vec<value_source::ValueSource>
}