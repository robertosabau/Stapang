use crate::{ errors::evaluator_error, structures::value};

use std::rc::Rc;

//Function to make addition
pub fn addition(val1:&value::Value,val2:&value::Value)->Result<value::Value,evaluator_error::ErrorType>{
    //Checking if any of the values are not valid
    match getting_pairs(val1, val2){
        Ok(pair) =>{
            match pair{
                Pair::Floats(num1, num2) =>{
                    return Ok(value::Value::set_as_float(num1+num2))
                }
                Pair::Texts(text1, text2) =>{
                    return Ok(value::Value::set_as_text(format!("{}{}",text1,text2)))
                }
                Pair::Booleans(_, _) =>{
                    return Err(evaluator_error::ErrorType::InternarError);
                }
                Pair::UIntegers(num1, num2) => {
                    match num1.checked_add(num2){
                        Some(num) => return Ok(value::Value::set_as_uint(num)),
                        None => return Err(evaluator_error::ErrorType::AritmeticOverflow { operator:"+".to_string(),num1:num1.to_string(), num2:num2.to_string() }),
                    }
                }
                Pair::Integers(num1,num2) =>{
                    match num1.checked_add(num2){
                        Some(num) => return Ok(value::Value::set_as_int(num)),
                        None => return Err(evaluator_error::ErrorType::AritmeticOverflow { operator:"+".to_string(),num1:num1.to_string(), num2:num2.to_string() }),
                    }
                }
            }
        }
        Err(error) => return Err(error),
    }
}
//Function to make subtraction 
pub fn subtraction(val1:&value::Value,val2:&value::Value)->Result<value::Value,evaluator_error::ErrorType>{
    //Checking if any of the values are not valid
    match getting_pairs(val1, val2){
        Ok(pair) =>{
            match pair{
                Pair::Floats(num1, num2) =>{
                    return Ok(value::Value::set_as_float(num1-num2))
                }
                Pair::Texts(_, _) =>{
                    return Err(evaluator_error::ErrorType::InvalidType)
                }
                Pair::Booleans(_, _) =>{
                    return Err(evaluator_error::ErrorType::InternarError);
                }
                Pair::UIntegers(num1, num2) => {
                    match num1.checked_sub(num2){
                        Some(num) => return Ok(value::Value::set_as_uint(num)),
                        None => return Err(evaluator_error::ErrorType::AritmeticOverflow { operator:"-".to_string(),num1:num1.to_string(), num2:num2.to_string() }),
                    }
                }
                Pair::Integers(num1,num2) =>{
                    match num1.checked_sub(num2){
                        Some(num) => return Ok(value::Value::set_as_int(num)),
                        None => return Err(evaluator_error::ErrorType::AritmeticOverflow { operator:"-".to_string(),num1:num1.to_string(), num2:num2.to_string() }),
                    }
                }
            }
        }
        Err(error) => return Err(error),
    }
}
//Function to make multiplication 
pub fn multiply(val1:&value::Value,val2:&value::Value)->Result<value::Value,evaluator_error::ErrorType>{
    //Checking if any of the values are not valid
    match getting_pairs(val1, val2){
        Ok(pair) =>{
            match pair{
                Pair::Floats(num1, num2) =>{
                    return Ok(value::Value::set_as_float(num1*num2))
                }
                Pair::Texts(_, _) =>{
                    return Err(evaluator_error::ErrorType::InvalidType)
                }
                Pair::Booleans(_, _) =>{
                    return Err(evaluator_error::ErrorType::InternarError);
                }
                Pair::UIntegers(num1, num2) => {
                    match num1.checked_mul(num2){
                        Some(num) => return Ok(value::Value::set_as_uint(num)),
                        None => return Err(evaluator_error::ErrorType::AritmeticOverflow { operator:"*".to_string(),num1:num1.to_string(), num2:num2.to_string() }),
                    }
                }
                Pair::Integers(num1,num2) =>{
                    match num1.checked_mul(num2){
                        Some(num) => return Ok(value::Value::set_as_int(num)),
                        None => return Err(evaluator_error::ErrorType::AritmeticOverflow { operator:"*".to_string(),num1:num1.to_string(), num2:num2.to_string() }),
                    }
                }
            }
        }
        Err(error) => return Err(error),
    }
}
//Function to divide
pub fn divide(val1:&value::Value,val2:&value::Value)->Result<value::Value,evaluator_error::ErrorType>{
    //Checking if any of the values are not valid
    match getting_pairs(val1, val2){
        Ok(pair) =>{
            match pair{
                Pair::Floats(num1, num2) =>{
                    if num2==0.0{
                        return Err(evaluator_error::ErrorType::DivisionByZero);
                    }
                    return Ok(value::Value::set_as_float(num1/num2))
                }
                Pair::Texts(_, _) =>{
                    return Err(evaluator_error::ErrorType::InvalidType)
                }
                Pair::Booleans(_, _) =>{
                    return Err(evaluator_error::ErrorType::InternarError);
                }
                Pair::UIntegers(num1, num2) => {
                    if num2==0{
                        return Err(evaluator_error::ErrorType::DivisionByZero);
                    }
                    match num1.checked_div(num2){
                        Some(num) => return Ok(value::Value::set_as_uint(num)),
                        None => return Err(evaluator_error::ErrorType::AritmeticOverflow { operator:"/".to_string(),num1:num1.to_string(), num2:num2.to_string() }),
                    }
                }
                Pair::Integers(num1,num2) =>{
                    if num2==0{
                        return Err(evaluator_error::ErrorType::DivisionByZero);
                    }
                    match num1.checked_div(num2){
                        Some(num) => return Ok(value::Value::set_as_int(num)),
                        None => return Err(evaluator_error::ErrorType::AritmeticOverflow { operator:"/".to_string(),num1:num1.to_string(), num2:num2.to_string() }),
                    }
                }
            }
        }
        Err(error) => return Err(error),
    }
}
//Function to make the module
pub fn module(val1:&value::Value,val2:&value::Value)->Result<value::Value,evaluator_error::ErrorType>{
    //Checking if any of the values are not valid
    match getting_pairs(val1, val2){
        Ok(pair) =>{
            match pair{
                Pair::Floats(num1, num2) =>{
                    if num2==0.0{
                        return Err(evaluator_error::ErrorType::DivisionByZero);
                    }
                    return Ok(value::Value::set_as_float(num1%num2))
                }
                Pair::Texts(_, _) =>{
                    return Err(evaluator_error::ErrorType::InvalidType)
                }
                Pair::Booleans(_, _) =>{
                    return Err(evaluator_error::ErrorType::InternarError);
                }
                Pair::UIntegers(num1, num2) => {
                    if num2==0{
                        return Err(evaluator_error::ErrorType::DivisionByZero);
                    }
                    match num1.checked_div(num2){
                        Some(_) => return Ok(value::Value::set_as_uint(num1%num2)),
                        None => return Err(evaluator_error::ErrorType::AritmeticOverflow { operator:"%".to_string(),num1:num1.to_string(), num2:num2.to_string() }),
                    }
                }
                Pair::Integers(num1,num2) =>{
                    if num2==0{
                        return Err(evaluator_error::ErrorType::DivisionByZero);
                    }
                    match num1.checked_div(num2){
                        Some(_) => return Ok(value::Value::set_as_int(num1%num2)),
                        None => return Err(evaluator_error::ErrorType::AritmeticOverflow { operator:"%".to_string(),num1:num1.to_string(), num2:num2.to_string() }),
                    }
                }
            }
        }
        Err(error) => return Err(error),
    }
}
//Function to make the and
pub fn and(val1:&value::Value,val2:&value::Value)->Result<value::Value,evaluator_error::ErrorType>{
    match getting_pairs(val1, val2){
        Ok(pair) =>{
                match pair{
                    Pair::Booleans(bool1, bool2) =>{
                    return Ok(value::Value::set_as_bool(bool1&&bool2));
                }
                _=>{ 
                    return Err(evaluator_error::ErrorType::InvalidType);
                }
                }
            }
        Err(error) =>return Err(error),
    }
}
//Function to make the or
pub fn or(val1:&value::Value,val2:&value::Value)->Result<value::Value,evaluator_error::ErrorType>{
    match getting_pairs(val1, val2){
        Ok(pair) =>{
                match pair{
                    Pair::Booleans(bool1, bool2) =>{
                    return Ok(value::Value::set_as_bool(bool1||bool2));
                }
                _=>{ 
                    return Err(evaluator_error::ErrorType::InvalidType);
                }
                }
            }
        Err(error) =>return Err(error),
    }
}
//Function to make the not
pub fn not(val1:&value::Value)->Result<value::Value,evaluator_error::ErrorType>{
    match val1.kind{
        value::ValueType::Boolean(val) => return Ok(value::Value::set_as_bool(!val)),
        _=> return Err(evaluator_error::ErrorType::InvalidType)
    }
}
//Function to make the equals
pub fn equals(val1:&value::Value,val2:&value::Value)->Result<value::Value,evaluator_error::ErrorType>{
    match getting_pairs(val1, val2){
        Ok(pair) =>{
            match pair{
                Pair::Floats(num1, num2) =>{
                    return Ok(value::Value::set_as_bool(num1==num2));
                }
                Pair::Texts(text1, text2) =>{
                    return Ok(value::Value::set_as_bool(text1==text2));
                }
                Pair::Booleans(bool1, bool2) =>{
                    return Ok(value::Value::set_as_bool(bool1==bool2));
                }
                Pair::UIntegers(num1, num2) => {
                    return Ok(value::Value::set_as_bool(num1==num2));
                }
                Pair::Integers(num1, num2) => {
                    return Ok(value::Value::set_as_bool(num1==num2));
                }
            }
    }
        Err(error) => return Err(error),
    }
}
//Function to make greater
pub fn greater(val1:&value::Value,val2:&value::Value)->Result<value::Value,evaluator_error::ErrorType>{
    match getting_pairs(val1, val2){
        Ok(pair) =>{
            match pair{
                Pair::Floats(num1, num2) =>{
                    return Ok(value::Value::set_as_bool(num1>num2));
                }
                Pair::Texts(text1, text2) =>{
                    return Ok(value::Value::set_as_bool(text1>text2));
                }
                Pair::Booleans(_, _) =>{
                    return Err(evaluator_error::ErrorType::InvalidType);
                }
                Pair::UIntegers(num1, num2) => {
                    return Ok(value::Value::set_as_bool(num1>num2));
                }
                Pair::Integers(num1, num2) => {
                    return Ok(value::Value::set_as_bool(num1>num2));
                }
            }
    }
        Err(error) => return Err(error),
    }
}
//Function to make less
pub fn less(val1:&value::Value,val2:&value::Value)->Result<value::Value,evaluator_error::ErrorType>{
    match getting_pairs(val1, val2){
        Ok(pair) =>{
            match pair{
                Pair::Floats(num1, num2) =>{
                    return Ok(value::Value::set_as_bool(num1<num2));
                }
                Pair::Texts(text1, text2) =>{
                    return Ok(value::Value::set_as_bool(text1<text2));
                }
                Pair::Booleans(_, _) =>{
                    return Err(evaluator_error::ErrorType::InvalidType);
                }
                Pair::UIntegers(num1, num2) => {
                    return Ok(value::Value::set_as_bool(num1<num2));
                }
                Pair::Integers(num1, num2) => {
                    return Ok(value::Value::set_as_bool(num1<num2));
                }
            }
    }
        Err(error) => return Err(error),
    }
}
//Function to make greater
pub fn greater_equal(val1:&value::Value,val2:&value::Value)->Result<value::Value,evaluator_error::ErrorType>{
    match getting_pairs(val1, val2){
        Ok(pair) =>{
            match pair{
                Pair::Floats(num1, num2) =>{
                    return Ok(value::Value::set_as_bool(num1>=num2));
                }
                Pair::Texts(text1, text2) =>{
                    return Ok(value::Value::set_as_bool(text1>=text2));
                }
                Pair::Booleans(_, _) =>{
                    return Err(evaluator_error::ErrorType::InvalidType);
                }
                Pair::UIntegers(num1, num2) => {
                    return Ok(value::Value::set_as_bool(num1>=num2));
                }
                Pair::Integers(num1, num2) => {
                    return Ok(value::Value::set_as_bool(num1>=num2));
                }
            }
    }
        Err(error) => return Err(error),
    }
}
//Function to make less
pub fn less_equal(val1:&value::Value,val2:&value::Value)->Result<value::Value,evaluator_error::ErrorType>{
    match getting_pairs(val1, val2){
        Ok(pair) =>{
            match pair{
                Pair::Floats(num1, num2) =>{
                    return Ok(value::Value::set_as_bool(num1<=num2));
                }
                Pair::Texts(text1, text2) =>{
                    return Ok(value::Value::set_as_bool(text1<=text2));
                }
                Pair::Booleans(_, _) =>{
                    return Err(evaluator_error::ErrorType::InvalidType);
                }
                Pair::UIntegers(num1, num2) => {
                    return Ok(value::Value::set_as_bool(num1<=num2));
                }
                Pair::Integers(num1, num2) => {
                    return Ok(value::Value::set_as_bool(num1<=num2));
                }
            }
    }
        Err(error) => return Err(error),
    }
}
//Function to get the pairs
fn getting_pairs(val1:&value::Value,val2:&value::Value)->Result<Pair,evaluator_error::ErrorType>{
    match (&val1.kind,&val2.kind){
        (value::ValueType::Text(text1), value::ValueType::Text(text2)) => Ok(Pair::Texts(text1.clone(),text2.clone())),
        (value::ValueType::Float(num1),value::ValueType::Float(num2))=>Ok(Pair::Floats(*num1,*num2)),
        (value::ValueType::UInt(num1), value::ValueType::UInt(num2)) => Ok(Pair::UIntegers(*num1,*num2)),
        (value::ValueType::Int(num1), value::ValueType::Int(num2)) => Ok(Pair::Integers(*num1,*num2)),
        (value::ValueType::Boolean(val1), value::ValueType::Boolean(val2)) => Ok(Pair::Booleans(*val1,*val2)),
        _=>Err(evaluator_error::ErrorType::InvalidType),
    }
}
//Enum for pairs
enum Pair {
    UIntegers(usize,usize),
    Integers(i64,i64),
    Floats(f64, f64),
    Texts(Rc<String>, Rc<String>),
    Booleans(bool,bool)
}