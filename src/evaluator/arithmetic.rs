use crate::structures::{symbol_table::SymbolTable,node,value_source,value};
use crate::errors::{evaluator_error};
use crate::evaluator::{calculator,getters};


//Function to treat an operation
pub fn operation_treatment(symbols:&mut SymbolTable,node:&node::NodeType)->Result<bool,evaluator_error::ErrorType>{
    let return_value;
    let val2 = match symbols.pop_stack() {
        Ok(value) => value,
        Err(_) => {
            if *node==node::NodeType::NotNode{
                return Err(evaluator_error::ErrorType::StackEmpty{expected:1,found:0});
            }
            return Err(evaluator_error::ErrorType::StackEmpty{expected:2,found:0});
        }
    };
    if *node!=node::NodeType::NotNode{
        let val1 = match symbols.pop_stack() {
            Ok(value) => value,
            Err(_) => {
                //Code for error of not element in stack
                return Err(evaluator_error::ErrorType::StackEmpty{expected:2,found:1});
            }
        };
        //Match to make the operation
        match node{
            //Addittion
            node::NodeType::AddNode=>{
                match calculator::addition(&val1,&val2){
                    Ok(value) =>{
                        return_value=value;
                    }
                    //Returning code for invalid type
                    Err(err) => return Err(err),
                }
            }
            //Substraction
            node::NodeType::SubNode=>{
                match calculator::subtraction(&val1,&val2){
                    Ok(value) =>{
                        return_value=value;
                    }
                    //Returning code for invalid type
                    Err(err) => return Err(err),
                }
            }
            //multiplication
            node::NodeType::MultNode=>{
                match calculator::multiply(&val1,&val2){
                    Ok(value) =>{
                        return_value=value;
                    }
                    //Returning code for invalid type
                    Err(err) => return Err(err),
                }
            }
            //Dividiton
            node::NodeType::DivNode=>{
                match calculator::divide(&val1,&val2){
                    Ok(value) =>{
                        return_value=value;
                    }
                    Err(type_error) =>{
                        return Err(type_error);
                    }
                }
            }
            //Module
            node::NodeType::ModNode=>{
                match calculator::module(&val1,&val2){
                    Ok(value) =>{
                        return_value=value;
                    }
                    //Returning code for invalid type
                    Err(type_error) =>{
                        return Err(type_error);
                    }
                }
            }
            //AND
            node::NodeType::AndNode=>{
                match calculator::and(&val1,&val2){
                    Ok(value) =>{
                        return_value=value;
                    }
                    //Returning code for invalid type
                    Err(err) => return Err(err),
                }
            }
            //OR
            node::NodeType::OrNode=>{
                match calculator::or(&val1,&val2){
                    Ok(value) =>{
                        return_value=value;
                    }
                    //Returning code for invalid type
                    Err(err) => return Err(err),
                }
            }
            //Equal
            node::NodeType::EquNode=>{
                match calculator::equals(&val1,&val2){
                    Ok(value) =>{
                        return_value=value;
                    }
                    //Returning code for invalid type
                    Err(err) => return Err(err),
                }
            }
            //Bigger
            node::NodeType::GreaterNode=>{
                match calculator::greater(&val1,&val2){
                    Ok(value) =>{
                        return_value=value;
                    }
                    //Returning code for invalid type
                    Err(err) => return Err(err),
                }
            }
            //lower
            node::NodeType::LessNode=>{
                match calculator::less(&val1,&val2){
                    Ok(value) =>{
                        return_value=value;
                    }
                    Err(err) =>{
                            return Err(err);
                    }
                }
            }
            //bigger or equal
            node::NodeType::GreaterEquNode=>{
                match calculator::greater_equal(&val1,&val2){
                    Ok(value) =>{
                        return_value=value;
                    }
                    //Returning code for invalid type
                    Err(err) => return Err(err),
                }
            }
            //lower or equal
            node::NodeType::LessEquNode=>{
                match calculator::less_equal(&val1,&val2){
                    Ok(value) =>{
                        return_value=value;
                    }
                    //Returning code for invalid type
                    Err(err) => return Err(err),
                }
            }
            _=>{
                //Code for internar error
                return Err(evaluator_error::ErrorType::InternarError);
            }
        }
    }
    else{
        match calculator::not(&val2){
            Ok(value) =>{
                return_value=value;
            }
            //Returning code for invalid type
            Err(err) => return Err(err),
        }
    }
    //Putting the value at the stack to have it
    symbols.push_stack(return_value);
    //Code for everything okey
    Ok(true)
}

pub fn increment_decrement_tractment(symbols:&mut SymbolTable,ide:&Option<value_source::Identifier>,instruction:node::NodeType)->Result<bool,evaluator_error::ErrorType>{
    let mut value;
    //Match in function of ide
    match &ide{
        Some(identifier) =>{
            match identifier.clone(){
                value_source::Identifier::Variable(name) =>{
                    value=match symbols.get_variable_value(&name){
                        Ok(val) => val,
                        Err(error) => return Err(error),
                    };
                }
                value_source::Identifier::Array { name, position } =>{
                    //Getting position in the array
                    let index:usize=match getters::get_position_array(symbols, &position){
                        Ok(num) => num,
                        Err(error) => return Err(error),
                    };
                    value=match symbols.get_array_position_value(&name, index){
                        Ok(val) => val,
                        Err(error) => return Err(error),
                    };
                }
            }
        },
        None => {
            value=match symbols.copy_stack(){
                Ok(val) => val,
                Err(_) => return Err(evaluator_error::ErrorType::StackEmpty{expected:1,found:0}),
            };
        },
    }
    value=match value.kind{
        value::ValueType::UInt(num) =>{
            if let node::NodeType::IncrementNode { .. }=instruction{
                value::Value::set_as_uint(num+1)
            }
            else{
                value::Value::set_as_uint(num-1)
            }
            
        },
        value::ValueType::Int(num) => {
            if let node::NodeType::IncrementNode { .. }=instruction{
                value::Value::set_as_int(num+1)
            }
            else{
                value::Value::set_as_int(num-1)
            }
            
        },
        value::ValueType::Float(num) =>{
            if let node::NodeType::IncrementNode { .. }=instruction{
                value::Value::set_as_float(num+1.0)
            }
            else{
                value::Value::set_as_float(num-1.0)
            }
            
        },
        _=>return Err(evaluator_error::ErrorType::InvalidType),
    };
    match ide{
        //Return the value at the corresponent place
        Some(identifier) =>{
            match identifier{
                value_source::Identifier::Variable(name) =>{
                    match symbols.set_variable_value(&name,value){
                        Ok(_) =>{},
                        Err(error) => return Err(error),
                    };
                }
                value_source::Identifier::Array { name, position } =>{
                    //Getting position in the array
                    let index:usize=match getters::get_position_array(symbols, &position){
                        Ok(num) => num,
                        Err(error) => return Err(error),
                    };
                    match symbols.set_array_position_value(&name, index,value){
                        Ok(_) =>{},
                        Err(error) => return Err(error),
                    };
                }
            }
        },
        //Push back the value
        None => symbols.push_stack(value),
    }
    Ok(true)
}