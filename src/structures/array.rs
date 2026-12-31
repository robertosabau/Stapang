use crate::{ errors::evaluator_error::{self}, structures::value};
use crate::structures::variable;
#[derive(Clone)]
pub struct Array{
    pub kind: variable::VariableType,
    pub values: Vec<value::Value>,
    pub positions:usize,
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
                    values,
                    positions: position,
                    constant:is_constant,
                })
            },
            Err(_) => Err(evaluator_error::ErrorType::MemoryAllocationFailed {byte:bytes?}),
    }
    }//Function to set the value in a save way
    pub fn set_value(&mut self,value:value::Value,position:usize)->Result<bool,evaluator_error::ErrorType>{
        if position>=self.positions{
            return Err(evaluator_error::ErrorType::OutOfBound);
        }
        match self.is_compatible(value.clone(),&position){
            Ok(val) =>{
                self.values[position]=val;
                return Ok(true);
            }

            Err(err) =>return Err(err),
        }
    }
    //Function to get the value
    pub fn get_value(&self,position:usize)->Result<value::Value,evaluator_error::ErrorType>{
        //Checking if the position is out of bounds
        if position>=self.positions{
            return Err(evaluator_error::ErrorType::OutOfBound);
        }
        Ok(self.values[position].clone())
    }
    //Function to check if is compatible the value with the variable
    fn is_compatible(&self, val:value::Value,position:&usize)->Result<value::Value,evaluator_error::ErrorType>{
        //Checking if is a constant and need has been initializated
        if self.constant&&self.values[*position].kind!=value::ValueType::Null{
            return Err(evaluator_error::ErrorType::IntentChangingConstValue);
        }
        //Case the variable is any type
        if self.kind==variable::VariableType::Any{
            return Ok(val);
        }
        //Cases of every type
        match (self.kind.clone(),val.kind){
            //Case string value and string variable
            (variable::VariableType::Text,value::ValueType::Text(val))=>{
                return Ok(value::Value::set_as_text(val.to_string()));
            }
            //Case boolean value and boolean variable
            (variable::VariableType::Boolean,value::ValueType::Boolean(val))=>{
                return Ok(value::Value::set_as_bool(val));
            }
            //Case uint value and uint variable
            (variable::VariableType::UInt,value::ValueType::UInt(val))=>{
                return Ok(value::Value::set_as_uint(val));
            }
            //Case int value and int variable
            (variable::VariableType::Int,value::ValueType::Int(val))=>{
                return Ok(value::Value::set_as_int(val));
            }
            //Case float value and float variable
            (variable::VariableType::Float,value::ValueType::Float(val))=>{
                return Ok(value::Value::set_as_float(val));
            }
            _=>{
                return Err(evaluator_error::ErrorType::InvalidValue);
            }
        }
    }
}