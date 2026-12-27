use crate::structures::value_source;

#[derive(PartialEq,Clone,Debug)]
pub struct PositionsPair{
    pub declared_position:Option<Box<value_source::ValueSource>>,
    pub asigned_position:Option<usize>,
}