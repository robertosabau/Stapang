use crate::{ errors::evaluator_error::{self}, structures::value};
use crate::structures::variable;
#[derive(Clone)]
pub struct Array{
    pub kind: variable::VariableType,
    pub values: Box<[value::Value]>,
    constant:bool,
}
impl Array {
    //Constructor of a Array
    pub fn new(kind:variable::VariableType,position:usize,is_constant:bool)->Result<Array, evaluator_error::ErrorType>{
        let mut values: Vec<value::Value> = Vec::new();
        let bytes = position.checked_mul(std::mem::size_of::<value::Value>()).ok_or(evaluator_error::ErrorType::MemoryAllocationFailed {byte: usize::MAX});
        match values.try_reserve_exact(position) {
            Ok(_) => {
                values.resize(position, value::Value::set_as_null());
                Ok(Self {
                    kind,
                    values:values.into_boxed_slice(),
                    constant:is_constant,
                })
            },
            Err(_) => Err(evaluator_error::ErrorType::MemoryAllocationFailed {byte:bytes?}),
    }
    }//Function to set the value in a save way
    pub fn set_value(&mut self,value:value::Value,position:usize)->Result<bool,evaluator_error::ErrorType>{
        if position>=self.len(){
            return Err(evaluator_error::ErrorType::OutOfBound);
        }
        self.is_compatible(&value, position)?;
        self.values[position] = value;
        Ok(true)
    }
    //Function to get the value
    pub fn get_value(&self,position:usize)->Result<value::Value,evaluator_error::ErrorType>{
        //Checking if the position is out of bounds
        if position>=self.len(){
            return Err(evaluator_error::ErrorType::OutOfBound);
        }
        Ok(self.values[position].clone())
    }
    //Function to check if is compatible the value with the variable
    fn is_compatible(&self, val: &value::Value, position: usize) -> Result<(), evaluator_error::ErrorType> {
        if self.constant && self.values[position].kind != value::ValueType::Null {
            return Err(evaluator_error::ErrorType::IntentChangingConstValue);
        }
        if self.kind == variable::VariableType::Any {
            return Ok(());
        }
        match (&self.kind, &val.kind) {
            (variable::VariableType::Text, value::ValueType::Text(_))
            | (variable::VariableType::Boolean, value::ValueType::Boolean(_))
            | (variable::VariableType::UInt, value::ValueType::UInt(_))
            | (variable::VariableType::Int, value::ValueType::Int(_))
            | (variable::VariableType::Float, value::ValueType::Float(_)) => Ok(()),
            _ => Err(evaluator_error::ErrorType::InvalidValue),
        }
    }
    //Function to return the length of the array
    pub fn len(&self) -> usize {
        self.values.len()
    }
}