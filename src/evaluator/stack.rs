use crate::structures::{symbol_table::SymbolTable,value_source,node,variable,value};
use crate::errors::{evaluator_error};
use crate::evaluator::{getters};

//Function to make the traitment of the copy instruction
pub fn copy_traitment(ide:&value_source::Identifier,symbols:&mut SymbolTable)->Result<bool,evaluator_error::ErrorType>{
    let value= match symbols.copy_stack(){
        Ok(val) => val,
        Err(_) => return Err(evaluator_error::ErrorType::StackEmpty{expected:1,found:0}),
    };
    match ide{
        value_source::Identifier::Variable(name) =>{
            match symbols.set_variable_value(name, value){
                Ok(_) => return Ok(true),
                Err(error) => return Err(error),
            }
        }
        value_source::Identifier::Array { name, position } =>{
                //Getting position in the array
                let index:usize=match getters::get_position_array(symbols, &position){
                    Ok(num) => num,
                    Err(error) => return Err(error),
                };
                match symbols.set_array_position_value(&name, index, value){
                    Ok(_) => return Ok(true),
                    Err(error) => return Err(error),
                }
            }
    }
}

//Function to make the traitment of the push instruction
pub fn push_traitment(node:&node::NodeType,symbols:&mut SymbolTable)->Result<bool,evaluator_error::ErrorType>{
    //Checking if we have entered with the correct node to get the atributes
    if let node::NodeType::Pushnode {value} = node {
        match getters::get_value_from_value_source(symbols, value){
            Ok(value) =>{ 
                symbols.push_stack(value);    
                return Ok(true)
            },
            Err(err) => return Err(err),
        }
    }
    //return error (It's not supossed to happend, but just in case)
    else{
        //Code for internar error
        return Err(evaluator_error::ErrorType::InternarError);
    }
}

//Function to make the traitment of the pop instruction
pub fn pop_traitment(symbols:&mut SymbolTable,ide:&value_source::Identifier)->Result<bool, evaluator_error::ErrorType>{
    let val = match symbols.pop_stack() {
        Ok(value) => value,
        Err(_) => {
                return Err(evaluator_error::ErrorType::StackEmpty{expected:1,found:0});
        }
    };
    match ide{
        value_source::Identifier::Variable(name) =>{
            match symbols.set_variable_value(&name, val){
                Ok(_) => return Ok(true),
                Err(error) => return Err(error),
            }
        }
        value_source::Identifier::Array { name, position } =>{
                //Getting position in the array
                let index:usize=match getters::get_position_array(symbols, &position){
                    Ok(num) => num,
                    Err(error) => return Err(error),
                };
                match symbols.set_array_position_value(&name, index, val){
                    Ok(_) => return Ok(true),
                    Err(error) => return Err(error),
                }
            }
    }
}

//Function to make the traiment of the parse instruction
pub fn parse_traitment(symbols:&mut SymbolTable,format:&variable::VariableType)->Result<bool,evaluator_error::ErrorType>{
    //Getting value in the top of the stack
    let mut val = match symbols.pop_stack() {
        Ok(value) => value,
        Err(_) => {
                return Err(evaluator_error::ErrorType::StackEmpty{expected:1,found:0});
        }
    };
    //Looking if the type is any
    if *format==variable::VariableType::Any{
        return Err(evaluator_error::ErrorType::InvalidType)
    }
    //Seeing the type of this value
    val=match (&val.kind,format){
        //Original is an text and we want a text
        (value::ValueType::Text(_), variable::VariableType::Text) => val,
        //Original is a text and we want a float
        (value::ValueType::Text(text), variable::VariableType::Float) =>{
            match text.parse::<f64>(){
                Ok(num) => value::Value::set_as_float(num),
                Err(_) => return Err(evaluator_error::ErrorType::ConversionError { value: text.to_string(), format: String::from("float")}),
            }
        },
        //Original is a text and we want a boolean
        (value::ValueType::Text(text), variable::VariableType::Boolean) => value::Value::set_as_bool(**text!=""),
        //Original is a text and we want an int
        (value::ValueType::Text(text), variable::VariableType::Int) =>{
            match text.parse::<i64>(){
                Ok(num) => value::Value::set_as_int(num),
                Err(_) => return Err(evaluator_error::ErrorType::ConversionError { value: text.to_string(), format: String::from("int")}),
            }
        },
        //Original is a text and we want an uint
        (value::ValueType::Text(text), variable::VariableType::UInt) => {
            match text.parse::<usize>(){
                Ok(num) => value::Value::set_as_uint(num),
                Err(_) => return Err(evaluator_error::ErrorType::ConversionError { value: text.to_string(), format: String::from("uint")}),
            }
        },
        //Original is an uint and we want a text
        (value::ValueType::UInt(num), variable::VariableType::Text) => value::Value::set_as_text(num.to_string()),
        //Original is an uint and we want a float
        (value::ValueType::UInt(num), variable::VariableType::Float) => value::Value::set_as_float(*num as f64),
        //Original is an uint and we want a boolean
        (value::ValueType::UInt(num), variable::VariableType::Boolean) => value::Value::set_as_bool(*num!=0),
        //Original is an uint and we want an int
        (value::ValueType::UInt(num), variable::VariableType::Int) => {
            match i64::try_from(*num){
                Ok(number) => value::Value::set_as_int(number),
                Err(_) => return Err(evaluator_error::ErrorType::ConversionError { value: num.to_string(), format:String::from("int") }),
            }
        },
        //Original is an uint and we want an uint
        (value::ValueType::UInt(_), variable::VariableType::UInt) => val,
        //Original is an int and we want a text
        (value::ValueType::Int(num), variable::VariableType::Text) => value::Value::set_as_text(num.to_string()),
        //Original is an int and we want a float
        (value::ValueType::Int(num), variable::VariableType::Float) => value::Value::set_as_float(*num as f64),
        //Original is an int and we want a boolean
        (value::ValueType::Int(num), variable::VariableType::Boolean) =>value::Value::set_as_bool(*num!=0),
        //Original is an int and we want an int
        (value::ValueType::Int(_), variable::VariableType::Int) => val,
        //Original is an int and we want an uint
        (value::ValueType::Int(num), variable::VariableType::UInt) => {
            match usize::try_from(*num){
                Ok(number) => value::Value::set_as_uint(number),
                Err(_) => return Err(evaluator_error::ErrorType::ConversionError { value: num.to_string(), format:String::from("uint") }),
            }
        },
        //Original is a float and we want a text
        (value::ValueType::Float(num), variable::VariableType::Text) => value::Value::set_as_text(num.to_string()),
        //Original is a float and we want a float
        (value::ValueType::Float(_), variable::VariableType::Float) => val,
        //Original is a float and we want a boolean
        (value::ValueType::Float(num), variable::VariableType::Boolean) => value::Value::set_as_bool(*num!=0.0),
        //Original is a float and we want an int
        (value::ValueType::Float(num), variable::VariableType::Int) => {
            if num.is_finite()&&*num>=(i64::MIN as f64)&&*num<(i64::MAX as f64){
                value::Value::set_as_int(*num as i64)
            }
            else{
                return Err(evaluator_error::ErrorType::ConversionError { value: num.to_string(), format: String::from("int")})
            }
        },
        //Original is a float and we want an uint
        (value::ValueType::Float(num), variable::VariableType::UInt) => {
            if num.is_finite()&&*num>=0.0&&*num<(usize::MAX as f64){
                value::Value::set_as_uint(*num as usize)
            }
            else{
                return Err(evaluator_error::ErrorType::ConversionError { value: num.to_string(), format: String::from("uint")})
            }
        },
        //Original is a boolean and we want a text
        (value::ValueType::Boolean(val), variable::VariableType::Text) => value::Value::set_as_text(val.to_string()),
        //Original is a boolean and we want a float
        (value::ValueType::Boolean(val), variable::VariableType::Float) =>{
            if *val{
                value::Value::set_as_float(1.0)
            }
            else{
                value::Value::set_as_float(0.0)
            }
        },
        //Original is a boolean and we want a boolean
        (value::ValueType::Boolean(_), variable::VariableType::Boolean) => val,
        //Original is a boolean and we want an int
        (value::ValueType::Boolean(val), variable::VariableType::Int) => {
            if *val{
                value::Value::set_as_int(1)
            }
            else{
                value::Value::set_as_int(0)
            }
        },
        //Original is a boolean and we want a uint
        (value::ValueType::Boolean(val), variable::VariableType::UInt) => {
            if *val{
                value::Value::set_as_uint(1)
            }
            else{
                value::Value::set_as_uint(0)
            }
        },
        _=>return Err(evaluator_error::ErrorType::InvalidType),
    };
    symbols.push_stack(val);
    Ok(true)
}