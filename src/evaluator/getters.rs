use crate::structures::{symbol_table::SymbolTable,value_source::{self,ValueSource},value};
use crate::errors::{evaluator_error};


//Function to get position for an array
pub fn get_position_array(symbols:&mut SymbolTable,position: &Box<ValueSource>)->Result<usize,evaluator_error::ErrorType>{
    match &**position{
        value_source::ValueSource::Literal(val) =>{
            if let value::ValueType::UInt(num)=val.kind{
                return Ok(num as usize);
            }
            else{
                return Err(evaluator_error::ErrorType::InvalidType);
            }
        }
        value_source::ValueSource::Identifier(identifier) =>{
            match identifier{
                value_source::Identifier::Variable(name) =>{
                    match symbols.get_variable_value(name){
                        Ok(value) =>{
                            if let value::ValueType::UInt(num)=value.kind{
                                return Ok(num);
                            }
                            else{
                                return Err(evaluator_error::ErrorType::InvalidType);
                            }
                        }
                        Err(error) => return Err(error),
                    }
                }
                value_source::Identifier::Array { name, position } =>{
                    //Checking if the array was defined
                    if !symbols.contains_array(name){
                        //Code for array do not found
                        return Err(evaluator_error::ErrorType::ArrayNotDefined { name:name.to_string() });
                    }
                    match get_position_array(symbols, position){
                        Ok(num) => return Ok(num),
                        Err(error) => return Err(error),
                    }
                }
            }
        }
    }
}

//Function to get the objective value
pub fn get_value_from_value_source(symbols:&mut SymbolTable,value:&value_source::ValueSource)->Result<value::Value,evaluator_error::ErrorType>{
    //Checking if a literal value
        if let value_source::ValueSource::Literal(value_to_use)=value{
            //Code for ok status
            return Ok(value_to_use.clone());
        }
        //Checking if is an identifier to get the identifier
        if let value_source::ValueSource::Identifier(ide)=value{
            match ide{
                //Case is a variable
                value_source::Identifier::Variable(name) =>{
                    match symbols.get_variable_value(&name){
                        Ok(value) =>{
                            if value.is_a_null(){
                                    return Err(evaluator_error::ErrorType::VariableNotInicializated { name:name.to_string() });
                                }
                            return Ok(value);
                            }
                        Err(error) => return Err(error),
                    }
                }
                //Case is a array
                value_source::Identifier::Array { name, position } =>{
                    let index:usize=match get_position_array(symbols, &position){
                        Ok(num) => num,
                        Err(error) => return Err(error),
                    };
                    match symbols.get_array_position_value(&name, index){
                        Ok(val) =>{
                            if val.is_a_null(){
                                return Err(evaluator_error::ErrorType::ArrayNotInicializated { name:name.to_string(),position:index});
                            }
                            return Ok(val);
                        }
                        Err(error) => return Err(error),
                    }
                }
            }
        }
        else{
            Err(evaluator_error::ErrorType::InternarError)
        }
}