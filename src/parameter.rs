use crate::structures::variable;
#[derive(PartialEq,Clone,Debug)]
pub struct Parameter{
    pub style:ParameterType,
    pub name:String,
    pub kind: variable::VariableType,
    pub constant:bool,
}

impl Parameter{
    pub fn new(name:String,kind:variable::VariableType,style:ParameterType,constant:bool)->Self{
        Self {
            name,
            kind,
            style,
            constant
        }
    }
}
#[derive(PartialEq,Clone,Debug)]
pub enum ParameterType{
    Variable,
    Array,
}