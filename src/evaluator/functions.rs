use crate::evaluator::{entry};
use crate::errors::{evaluator_error};
use crate::structures::{symbol_table::SymbolTable,value,value_source::{self,ValueSource},functions,parameter,variable,tokens};
use crate::internal_declarations::internal_functions;

const MAX_CALL_DEPTH:usize=1000;

//Function to do the traitment of the do instruction
pub fn do_traitment(symbols:&mut SymbolTable,name:&String,arguments:&Vec<value_source::ValueSource>,line:usize,file:&String,sublevels:&Vec<String>)->Result<bool,evaluator_error::EvaluatorError>{
    if symbols.call_depth >= MAX_CALL_DEPTH {
        return Err(evaluator_error::EvaluatorError {
            kind: evaluator_error::ErrorType::MaxRecursionDepthExceeded,
            line,
            file:file.clone(),
        });
    }
    let mut local_symbols=SymbolTable::new();
    local_symbols.call_depth=symbols.call_depth+1;
    let actions_to_do;
    let parameters_expected;
    let type_return;
    //Checking if the identifier exists
    if !symbols.cointais_identifier(name){
        return Err(evaluator_error::EvaluatorError{kind:evaluator_error::ErrorType::SymbolNotDefined { name: name.clone() },line,file:file.clone()});
    }
    //Getting the function to execute
    let function=resolve_function(symbols, name, sublevels, line, file.clone())?;

    //Checking if the name is a variable
    if symbols.is_variable(name){
        let _=local_symbols.add_existent_variable(name.clone(), match symbols.get_variable(name){
            Ok(var) => var,
            Err(err) =>return Err(evaluator_error::EvaluatorError{kind:err,line,file:file.clone()}),
        });
    }
    //Checking if the name is a array
    if symbols.contains_array(name){
        let _=local_symbols.add_existent_array(name.clone(), match symbols.get_array(name){
            Ok(arr) => arr,
            Err(err) =>return Err(evaluator_error::EvaluatorError{kind:err,line,file:file.clone()}),
        });
    }

    //Set values
    actions_to_do=function.actions;
    parameters_expected=function.parameters;
    type_return=function.return_value;
    
    //checking if parameters are not okey
    if !is_correct_parameter(&mut local_symbols, symbols, &arguments, &parameters_expected){
        return Err(evaluator_error::EvaluatorError{kind:evaluator_error::ErrorType::InvalidArgument,line,file:file.clone()});
    }
    local_symbols.set_functions(symbols.get_functions());
    //Execute all the actions of the function
    let value=match entry::evaluate_nodes(&actions_to_do, &mut local_symbols,file){
        Ok(Some(val)) => val,
        Ok(None)=>value::Value::set_as_null(),
        Err(err) => return Err(err),
    };

    //Checking if the return value is okey
    match (&value.kind,type_return){
        (value::ValueType::Text(_), functions::FunctionReturnType::String)|
        (value::ValueType::Text(_), functions::FunctionReturnType::Any) |
        (value::ValueType::UInt(_), functions::FunctionReturnType::Uint) |
        (value::ValueType::UInt(_), functions::FunctionReturnType::Any) |
        (value::ValueType::Int(_), functions::FunctionReturnType::Int)|
        (value::ValueType::Int(_), functions::FunctionReturnType::Any)|
        (value::ValueType::Float(_), functions::FunctionReturnType::Float)|
        (value::ValueType::Float(_), functions::FunctionReturnType::Any)|
        (value::ValueType::Boolean(_), functions::FunctionReturnType::Bool)|
        (value::ValueType::Boolean(_), functions::FunctionReturnType::Any) => symbols.push_stack(value),
        (value::ValueType::Null, functions::FunctionReturnType::None) => {},
        _=>return Err(evaluator_error::EvaluatorError{kind:evaluator_error::ErrorType::InvalidReturnValue,line,file:file.clone()}),
    }
    Ok(true)
}


//Function to check if all the parameters are okey, and if they are okay are saved in symbols
fn is_correct_parameter(local_symbols:&mut SymbolTable,symbols:&mut SymbolTable,arguments:&Vec<value_source::ValueSource>,parameters:&Vec<parameter::Parameter>)->bool{
    //Checking if len of arguments given and expected are not the same
    if arguments.len()!=parameters.len(){
        return false;
    } 
    //For to check every case
    for index in 0..arguments.len(){
        match (arguments[index].clone(),parameters[index].style.clone()){
            //Literal as given argument and variable as expected argument
            (ValueSource::Literal(value), parameter::ParameterType::Variable) =>{
                match (&value.kind,parameters[index].kind.clone()){
                    (value::ValueType::Text(_), variable::VariableType::Text)|
                    (value::ValueType::Text(_), variable::VariableType::Any)|
                    (value::ValueType::UInt(_), variable::VariableType::UInt)|
                    (value::ValueType::UInt(_), variable::VariableType::Any)|
                    (value::ValueType::Int(_), variable::VariableType::Int)|
                    (value::ValueType::Int(_), variable::VariableType::Any)|
                    (value::ValueType::Float(_), variable::VariableType::Float)|
                    (value::ValueType::Float(_), variable::VariableType::Any)|
                    (value::ValueType::Boolean(_), variable::VariableType::Boolean)|
                    (value::ValueType::Boolean(_), variable::VariableType::Any) =>{
                        match local_symbols.add_variable(parameters[index].name.clone(), &parameters[index].kind,&parameters[index].constant){
                            Ok(_)=>{},
                            Err(_)=>return false,
                        }
                        match local_symbols.set_variable_value(&parameters[index].name, value){
                            Ok(_) => {},
                            Err(_) => return false,
                        }
                    },
                    _=>return false,
                }
            },
            //Literal as given argument and array as expected argument
            (ValueSource::Literal(_), parameter::ParameterType::Array) => return false,
            //Identifier as given argument and variable as expected argument
            (ValueSource::Identifier(identifier), parameter::ParameterType::Variable) =>{
                match identifier{
                    value_source::Identifier::Variable(name) =>{
                        //Getting the variable
                        match symbols.get_variable_value(&name){
                            Ok(var) => {
                                match (&var.kind,parameters[index].kind.clone()){
                                    (value::ValueType::Text(_), variable::VariableType::Text)|
                                    (value::ValueType::Text(_), variable::VariableType::Any)|
                                    (value::ValueType::UInt(_), variable::VariableType::UInt)|
                                    (value::ValueType::UInt(_), variable::VariableType::Any)|
                                    (value::ValueType::Int(_), variable::VariableType::Int)|
                                    (value::ValueType::Int(_), variable::VariableType::Any)|
                                    (value::ValueType::Float(_), variable::VariableType::Float)|
                                    (value::ValueType::Float(_), variable::VariableType::Any)|
                                    (value::ValueType::Boolean(_), variable::VariableType::Boolean)|
                                    (value::ValueType::Boolean(_), variable::VariableType::Any) =>{
                                        match local_symbols.add_variable(parameters[index].name.clone(), &parameters[index].kind,&parameters[index].constant){
                                            Ok(_)=>{},
                                            Err(_)=>return false,
                                        }
                                        match local_symbols.set_variable_value(&parameters[index].name, var){
                                            Ok(_) => {},
                                            Err(_) => return false,
                                        }
                                    },
                                    _=>return false,
                                }
                            },
                            Err(_) => return false,
                        }
                    },
                    value_source::Identifier::Array { .. } =>return false,
                }
            },
            //Identifier as given argument and array as expected argument
            (ValueSource::Identifier(identifier), parameter::ParameterType::Array) => {
                match identifier{
                    value_source::Identifier::Variable(..) =>return false,
                    value_source::Identifier::Array { name,.. } =>{
                        //Getting the variable
                        match symbols.get_array(&name){
                            Ok(var) => {
                                if var.kind==parameters[index].kind{
                                    let _=local_symbols.add_array(parameters[index].name.clone(), &parameters[index].kind,&Box::new(value_source::ValueSource::Literal(value::Value::set_as_uint(var.positions))),&parameters[index].constant);
                                    let _ =local_symbols.set_array(&parameters[index].name, &var.values);
                                }
                            },
                            Err(_) => return false,
                        }
                    },
                }
            },
            
        }
    }
    true
}
//Function to get the function to execute
fn resolve_function(symbols:&mut SymbolTable,name:&String,sublevels:&Vec<String>,line:usize,file:String)->Result<functions::Function, evaluator_error::EvaluatorError>{
    let mut token:Vec<tokens::Token>=Vec::new();
    token.push(tokens::Token{kind:tokens::TokenType::Var,line:line,value:String::from("")});
    //Checking if contains the symbol
    if !symbols.cointais_identifier(name){
        return Err(evaluator_error::EvaluatorError{kind:evaluator_error::ErrorType::SymbolNotDefined { name: name.clone() },line,file});
    }
    //Check if is an variable
    if symbols.is_variable(name){
        //Check if it does not have a sublevel
        if sublevels.is_empty(){
            return Err(evaluator_error::EvaluatorError{kind:evaluator_error::ErrorType::FunctionExpected,line,file});
        }
        let func=match sublevels[0].as_str(){
            "len"=>internal_functions::fuction_len(name,token),
            _=>return Err(evaluator_error::EvaluatorError{kind:evaluator_error::ErrorType::DoesNotImplement { origin: name.clone(), function: sublevels[0].clone() },line,file}),
        };
        if sublevels.len()==1{
            return Ok(func);
        }
        else{
            return Err(evaluator_error::EvaluatorError{kind:evaluator_error::ErrorType::DoesNotImplement { origin: sublevels[0].clone(), function: sublevels[1].clone() },line,file})
        }
    }
    //Check if is a array
    if symbols.contains_array(name){
        //Check if it does not have a sublevel
        if sublevels.is_empty(){
            return Err(evaluator_error::EvaluatorError{kind:evaluator_error::ErrorType::FunctionExpected,line,file});
        }
        let func=match sublevels[0].as_str(){
            "len"=>internal_functions::fuction_len(name,token),
            _=>return Err(evaluator_error::EvaluatorError{kind:evaluator_error::ErrorType::DoesNotImplement { origin: name.clone(), function: sublevels[0].clone() },line,file}),
        };
        if sublevels.len()==1{
            return Ok(func);
        }
        else{
            return Err(evaluator_error::EvaluatorError{kind:evaluator_error::ErrorType::DoesNotImplement { origin: sublevels[0].clone(), function: sublevels[1].clone() },line,file})
        }
    }
    //Check if is a function
    if symbols.is_function(name){
        //Check if it have a sublevel
        if !sublevels.is_empty(){
            return Err(evaluator_error::EvaluatorError{kind:evaluator_error::ErrorType::DoesNotImplement { origin: name.clone(), function: sublevels[0].clone() },line,file});
        }
        //Getting the function
        return Ok(symbols.get_function(name).unwrap());
    }
    return Err(evaluator_error::EvaluatorError{kind:evaluator_error::ErrorType::FunctionExpected,line,file});
}