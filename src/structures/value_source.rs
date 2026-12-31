use crate::structures::value;
#[derive(PartialEq,Clone,Debug)]
pub enum ValueSource{
    Literal(value::Value),
    Identifier(Identifier)
}
#[derive(PartialEq,Clone,Debug)]
pub enum Identifier{
    Variable(Box<str>),
    Array{
        name:Box<str>,
        position:Box<ValueSource>,
    },
}