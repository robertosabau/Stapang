use crate::structures::{symbol_table::SymbolTable,value,variable};
use crate::errors::evaluator_error;
use std::io;

//Function to make the traitment of the print instruction
pub fn print_traitment(symbols:&mut SymbolTable,jump:&bool,nl:&bool)->Result<bool,evaluator_error::ErrorType>{
    if *jump&&*nl{
        println!();
        return Ok(true);
    }
    //Pop of the stack
    let value= match symbols.pop_stack(){
        Ok(val) => val,
        Err(_) => return Err(evaluator_error::ErrorType::StackEmpty{expected:1,found:0}),
    };
    let text=match value.kind{
        value::ValueType::Text(text) =>text,
        value::ValueType::Float(num) =>num.to_string().into(),
        value::ValueType::Int(num) =>num.to_string().into(),
        value::ValueType::UInt(num) =>num.to_string().into(),
        value::ValueType::Boolean(bool) =>bool.to_string().into(),
        value::ValueType::Null => return Ok(false),
    };
    //Printing the value that was in the first position of the stack, with line jump in case is println
    match jump{
        true => println!("{}",text),
        false => print!("{}",text),
    }
    //Flushing the output buffer
    use std::io::Write;
    std::io::stdout().flush().unwrap();
    Ok(true)
}

//Function to make the traitment of the read instruction
pub fn treatment_read(symbols:&mut SymbolTable,format:&variable::VariableType)->Result<bool,evaluator_error::ErrorType>{
    let val;
    if !(format.valid_to_read()){
        return Err(evaluator_error::ErrorType::InvalidType);
    }
    let mut input=String::new();
    match io::stdin().read_line(&mut input) {
        Ok(0) => {}
        Ok(_) => {}
        Err(_) => {
            return Err(evaluator_error::ErrorType::ReadError);
        }
    }
    input=input.trim_end_matches(&['\n', '\r'][..]).to_string();
    match *format{
        variable::VariableType::Text => val=value::Value::set_as_text(input),
        variable::VariableType::Float =>{
            match input.parse::<f64>(){
                Ok(number) =>{
                    val=value::Value::set_as_float(number);
                }
                Err(_) =>{
                    return Err(evaluator_error::ErrorType::ConversionError{value:input,format:String::from("float")});
                }
            }
        }
        variable::VariableType::Int =>{
            match input.parse::<i64>(){
                Ok(number) =>{
                    val=value::Value::set_as_int(number);
                }
                Err(_) =>{
                    return Err(evaluator_error::ErrorType::ConversionError{value:input,format:String::from("int")});
                }
            }
        }
        variable::VariableType::UInt =>{
            match input.parse::<usize>(){
                Ok(number) =>{
                    val=value::Value::set_as_uint(number);
                }
                Err(_) =>{
                    return Err(evaluator_error::ErrorType::ConversionError{value:input,format:String::from("uint")});
                }
            }
        }
        _=>unreachable!(),
    }
    symbols.push_stack(val);
    Ok(true)
}