use crate::errors::{evaluator_error};
use crate::structures::{symbol_table::SymbolTable,value};


//Tractement for len node
pub fn len_tractement(symbols:&mut SymbolTable,name:&String)->Result<bool,evaluator_error::ErrorType>{
    if !symbols.cointais_identifier(name){
        return Err(evaluator_error::ErrorType::SymbolNotDefined { name: name.clone() });
    }
    //Case is array
    if symbols.contains_array(name){
        let array=symbols.get_array(name)?;
        symbols.push_stack(value::Value::set_as_uint(array.positions));
        return Ok(true);
    }
    //Case is variable
    if symbols.is_variable(name){
        let var= symbols.get_variable_value(name)?;
        match var.kind{
            value::ValueType::Text(value) => symbols.push_stack(value::Value::set_as_uint(value.chars().count())),
            _=>return Err(evaluator_error::ErrorType::DoesNotImplement { origin: name.clone(), function: String::from("len") }),
        }
    }
    Err(evaluator_error::ErrorType::DoesNotImplement {
    origin: name.clone(),
    function: String::from("len"),
    })
}