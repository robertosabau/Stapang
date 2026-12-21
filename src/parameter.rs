use crate::variable;
#[derive(PartialEq,Clone,Debug)]
pub struct Parameter{
    pub style:ParameterType,
    pub name:String,
    pub kind: variable::VariableType,
}

impl Parameter{
    pub fn new(name:String,kind:variable::VariableType,style:ParameterType)->Self{
        Self {
            name,
            kind,
            style
        }
    }
}
#[derive(PartialEq,Clone,Debug)]
pub enum ParameterType{
    Variable,
    Array,
}