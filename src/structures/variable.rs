
use crate::{errors::evaluator_error, structures::value};
#[derive(Clone)]
pub struct Variable{
    pub kind: VariableType,
    value: value::Value,
    constant:bool,
}
#[derive(PartialEq,Clone,Debug,Copy)]
pub enum VariableType{
    Text,
    Float,
    Boolean,
    Int,
    UInt,
    Any,
}

impl Variable{
    //Constructor of a Variable
    pub fn new(kind:VariableType,is_constant:bool)->Self{
        Self {
            kind,
            value: value::Value::set_as_null(),
            constant:is_constant
        }
    }
    //Function to set the value in a save way
    pub fn set_value(&mut self,value:value::Value)->Result<bool,evaluator_error::ErrorType>{
        self.is_compatible(&value)?;
        self.value = value;
        Ok(true)
    }
    //Function to get the value
    pub fn get_value(&self)->value::Value{
        self.value.clone()
    }
    fn is_compatible(&self, val: &value::Value) -> Result<(), evaluator_error::ErrorType> {
        if self.constant && self.value.kind != value::ValueType::Null {
            return Err(evaluator_error::ErrorType::IntentChangingConstValue);
        }
        if self.kind == VariableType::Any {
            return Ok(());
        }
        match (&self.kind, &val.kind) {
            (VariableType::Text, value::ValueType::Text(_))
            | (VariableType::Boolean, value::ValueType::Boolean(_))
            | (VariableType::UInt, value::ValueType::UInt(_))
            | (VariableType::Int, value::ValueType::Int(_))
            | (VariableType::Float, value::ValueType::Float(_)) => Ok(()),
            _ => Err(evaluator_error::ErrorType::InvalidValue),
        }
    }
}
impl VariableType{
    pub fn valid_to_read(&self)->bool{
        matches!(self,VariableType::Text|VariableType::Float|VariableType::Int|VariableType::UInt)
    }
}