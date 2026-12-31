use crate::structures::variable;
#[derive(PartialEq,Clone,Debug)]
pub struct Parameter{
    pub style:ParameterType,
    pub name:Box<str>,
    pub kind: variable::VariableType,
    pub constant:bool,
}

impl Parameter{
    pub fn new(name:Box<str>,kind:variable::VariableType,style:ParameterType,constant:bool)->Self{
        Self {
            name,
            kind,
            style,
            constant
        }
    }
}
#[derive(PartialEq,Clone,Debug,Copy)]
pub enum ParameterType{
    Variable,
    Array,
}