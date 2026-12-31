
use crate::{errors::evaluator_error, structures::value};
#[derive(Clone)]
pub struct Variable{
    pub kind: VariableType,
    value: value::Value,
    constant:bool,
}
#[derive(PartialEq,Clone,Debug)]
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
        match self.is_compatible(value.clone()){
            Ok(val) =>{
                self.value=val;
                return Ok(true);
            },
            Err(err) => return Err(err),
        }
    }
    //Function to get the value
    pub fn get_value(&self)->value::Value{
        self.value.clone()
    }
    //Function to check if is compatible the value with the variable
    fn is_compatible(&self, val:value::Value)->Result<value::Value,evaluator_error::ErrorType>{
        //Checking if is a constant and need has been initializated
        if self.constant&&self.value.kind!=value::ValueType::Null{
            return Err(evaluator_error::ErrorType::IntentChangingConstValue);
        }
        //Case the variable is any type
        if self.kind==VariableType::Any{
            return Ok(val);
        }
        //Cases of every type
        match (self.kind.clone(),val.kind){
            //Case string value and string variable
            (VariableType::Text,value::ValueType::Text(val))=>{
                return Ok(value::Value::set_as_text(val.to_string()));
            }
            //Case boolean value and boolean variable
            (VariableType::Boolean,value::ValueType::Boolean(val))=>{
                return Ok(value::Value::set_as_bool(val));
            }
            //Case uint value and uint variable
            (VariableType::UInt,value::ValueType::UInt(val))=>{
                return Ok(value::Value::set_as_uint(val));
            }
            //Case int value and int variable
            (VariableType::Int,value::ValueType::Int(val))=>{
                return Ok(value::Value::set_as_int(val));
            }
            //Case float value and float variable
            (VariableType::Float,value::ValueType::Float(val))=>{
                return Ok(value::Value::set_as_float(val));
            }
            _=>{
                return Err(evaluator_error::ErrorType::InvalidValue);
            }
        }
    }
}
impl VariableType{
    pub fn valid_to_read(&self)->bool{
        matches!(self,VariableType::Text)||matches!(self,VariableType::Float)||matches!(self,VariableType::Int)||matches!(self,VariableType::UInt)
    }
}