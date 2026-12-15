use crate::variable;
#[derive(PartialEq,Clone,Debug)]
pub struct Parameter{
    pub name:String,
    pub kind: variable::VariableType,
}

impl Parameter{
    pub fn new(name:String,kind:variable::VariableType)->Self{
        Self {
            name,
            kind,
        }
    }
}