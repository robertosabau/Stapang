use crate::structures::{node,variable,value_source,position_pairs};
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