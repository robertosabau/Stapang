use crate::{calculator, error, errors::evaluator_error, structures::functions, internal_declarations::internal_functions, node, structures::parameter, symbol_table::SymbolTable, structures::tokens, structures::value::{self}, structures::value_source::{self, ValueSource}, structures::variable};
use std::io;
use std::collections::HashSet;
use std::path::PathBuf;

//Function to start the evaluation
pub fn evaluation(nodes:Vec<node::Node>,file:String,given_symbols:Option<&mut SymbolTable>,included_files: &mut HashSet<PathBuf>)->Result<bool,error::Error>{
    //Struct for symbols and stack
    let mut symbols=match given_symbols
    {
        Some(sim)=>sim,
        None=>&mut SymbolTable::new(),
    };
    //Loop for get all the symbols declared in the code
    for node in &nodes{
        match node.kind{
            node::NodeType::FunctionNode { ref name, ref parameters, ref return_value,ref actions }=>{
                match symbols.add_function(name.to_string(), parameters.to_vec(),actions.to_vec(), return_value.clone()){
                    Ok(_) => continue,
                    Err(err) => return Err(error::Error::Evaluator { error:evaluator_error::EvaluatorError{kind:err,line:node.tokens[0].line,file}}),
                }
            }
            node::NodeType::IncludeNode { ref file }=>{
                match crate::execute_file(file,Some(symbols),included_files){
                    Ok(_) =>{},
                    Err(error) => return Err(error),
                }
            },
            _=>continue,
        }
    }
    match evaluate_nodes(nodes,&mut symbols,file.clone()){
        Ok(_)=>{
            return Ok(true);
        }
        Err(err)=>{
            return Err(error::Error::Evaluator { error: err });
        }
    }
}
//Function to send the node where it has to go
fn evaluate_nodes(nodes:Vec<node::Node>,mut symbols:&mut SymbolTable,file:String)->Result<Option<value::Value>, evaluator_error::EvaluatorError>{
    //For to pass around every node
    for node in nodes{
        match node.kind.clone(){
            node::NodeType::AddNode|node::NodeType::AndNode|node::NodeType::GreaterEquNode|node::NodeType::GreaterNode|node::NodeType::DivNode
            |node::NodeType::EquNode|node::NodeType::LessEquNode|node::NodeType::SubNode|node::NodeType::MultNode|node::NodeType::ModNode
            |node::NodeType::LessNode|node::NodeType::OrNode|node::NodeType::NotNode =>{
                match operation_treatment(&mut symbols, &node.kind){
                    Ok(_) => continue,
                    Err(error) =>{
                        let error=evaluator_error::EvaluatorError{
                            kind:error,
                            line:node.tokens[0].line,
                            file,
                        };
                        return Err(error);
                    }
                }

            }
            node::NodeType::ArrNode {name,positions,kind,asign_value ,constant}=>{
                let path=match (positions.declared_position,positions.asigned_position){
                    (None, None) => return Err(evaluator_error::EvaluatorError{kind: evaluator_error::ErrorType::InternarError, line:node.tokens[0].line,file, }),
                    (None, Some(number)) => Box::new(value_source::ValueSource::Literal(value::Value::set_as_uint(number))),
                    (Some(pos), None) => pos,
                    (Some(pos), Some(num)) =>{
                        let value=match get_position_array(symbols,&pos){
                            Ok(val)=>val,
                            Err(error) =>return Err(evaluator_error::EvaluatorError{kind: error, line:node.tokens[0].line,file, }),
                        };
                        if value==num{
                            pos
                        }
                        else
                        {
                            return Err(evaluator_error::EvaluatorError{kind: evaluator_error::ErrorType::InitializedArrayWithLenghtExpected { number: value }, line:node.tokens[0].line,file, });
                        }
                    },
                };
                //Adding array if all good
                match symbols.add_array(name.clone(), kind, path,constant){
                    Ok(_) => {},
                    Err(error) =>return Err(evaluator_error::EvaluatorError{kind: error, line:node.tokens[0].line,file, }),
                }
                //Checking if there is an asign_value
                match asign_value {
                    Some(values) =>{ 
                        let mut value_list=Vec::new();
                        for value_source in values{
                            match get_value_from_value_source(symbols, value_source){
                                Ok(value) => value_list.push(value),
                                Err(err) =>return Err(evaluator_error::EvaluatorError{kind: err, line:node.tokens[0].line,file, }),
                            }
                        }
                        match symbols.set_array(name, value_list){
                            Ok(_)=>continue,
                            Err(err)=>return Err(evaluator_error::EvaluatorError{kind: err, line:node.tokens[0].line,file, }),
                        }
                    }
                    None => continue,
                }
            }
            node::NodeType::VoidNode=>{
                return Ok(None);
            }
            node::NodeType::Popnode { ide } =>{
                match pop_traitment(symbols,ide){
                    Ok(_) =>{}
                    Err(error) =>return Err(evaluator_error::EvaluatorError{kind:error,line:node.tokens[0].line,file,}),
                }
            }
            node::NodeType::Pushnode { .. } =>{
                match push_traitment( &node.kind,&mut symbols){
                    Ok(_) => continue,
                    Err(error) => {
                        let err=evaluator_error::EvaluatorError{
                            kind:error,
                            line:node.tokens[0].line,
                            file,
                        };
                        return Err(err);
                    }
                }
            }
            node::NodeType::PrintNode{ln,newline} =>{
                match print_traitment(&mut symbols,&ln,&newline){
                    Ok(_) => {},
                    Err(err) =>{ 
                        let error=evaluator_error::EvaluatorError{
                            kind:err,
                            line:node.tokens[0].line,
                            file,
                        };
                        return Err(error);
                    },
                }
            },
            node::NodeType::IfNode { instructions,else_instructions } =>{
                //Getting the value in the stack
                let value=match symbols.pop_stack(){
                    Ok(value) => value,
                    Err(_) =>{
                            return Err(evaluator_error::EvaluatorError {
                                kind: evaluator_error::ErrorType::StackEmpty{expected:1,found:0},
                                line: node.tokens[0].line,
                                file,
                            });
                    } 
                };
                //Checking if the value is not a boolean
                if !(value.is_a_true()||value.is_a_false()){
                    return Err(evaluator_error::EvaluatorError{
                        kind: evaluator_error::ErrorType::BooleanExpected,
                        line: node.tokens[0].line,
                        file,
                    })
                }
                //Executing instruction in case of true
                if value.is_a_true(){
                    match evaluate_nodes(instructions, symbols,file.clone()){
                        Ok(Some(value)) => return Ok(Some(value)),
                        Ok(None) => continue,
                        Err(error) => return Err(error),
                    }
                }
                //Executing instruction in case of false
                else{
                    match evaluate_nodes(else_instructions, symbols,file.clone()){
                        Ok(Some(value)) => return Ok(Some(value)),
                        Ok(None) => continue,
                        Err(error) => return Err(error),
                    }
                }
            }
            node::NodeType::WhileNode { instructions } => {
                //Getting the value in the stack
                let mut value=match symbols.pop_stack(){
                    Ok(value) => value,
                    Err(_) =>{
                            return Err(evaluator_error::EvaluatorError {
                                kind: evaluator_error::ErrorType::StackEmpty{expected:1,found:0},
                                line: node.tokens[0].line,
                                file,
                            });
                        
                    } 
                };
                //Checking if the value is not a boolean
                if !(value.is_a_true()||value.is_a_false()){
                    return Err(evaluator_error::EvaluatorError{
                        kind: evaluator_error::ErrorType::BooleanExpected,
                        line: node.tokens[0].line,
                        file,
                    })
                }
                //Entering a while if the value was a boolean true
                while value.is_a_true(){
                    match evaluate_nodes(instructions.clone(), symbols,file.clone()){
                        Ok(Some(value)) => return Ok(Some(value)),
                        Ok(None) =>{},
                        Err(error) => return Err(error),
                    }
                    //Getting the value in the stack
                    value=match symbols.pop_stack(){
                        Ok(value) => value,
                        Err(_) =>{
                            return Err(evaluator_error::EvaluatorError {
                                kind: evaluator_error::ErrorType::StackEmpty{expected:1,found:0},
                                line: node.tokens[0].line,
                                file,
                            });
                        } 
                    };
                }
            }
            //Treatment variable creation
            node::NodeType::VarNode { name,kind ,asing_value,constant} => {
                //Adding variable
                match symbols.add_variable(name.clone(), kind,constant){
                    Ok(_) => {},
                    Err(error) => return Err(evaluator_error::EvaluatorError{kind: error, line:node.tokens[0].line,file, }),
                }
                match asing_value{
                    Some(value_source) =>{
                        //Getting value
                        let value=match get_value_from_value_source(symbols, value_source){
                            Ok(val) => val,
                            Err(error) => return Err(evaluator_error::EvaluatorError{kind: error, line:node.tokens[0].line,file, }),
                        };
                        match symbols.set_variable_value(&name, value){
                            Ok(_) => continue,
                            Err(error) => return Err(evaluator_error::EvaluatorError{kind: error, line:node.tokens[0].line,file, }),
                        }
                    },
                    None => continue,
                }
            }
            node::NodeType::ReadNode {format} => {
                match treatment_read(symbols, &format){
                    Ok(_) =>{}
                    Err(error) => {
                        let err=evaluator_error::EvaluatorError{
                            kind:error,
                            line:node.tokens[0].line,
                            file,
                        };
                        return Err(err);
                    }
                }
            }
            node::NodeType::Copynode { ide } =>{
                match copy_traitment( ide, symbols){
                    Ok(_) =>{},
                    Err(err) =>{
                        let err=evaluator_error::EvaluatorError{
                            kind:err,
                            line:node.tokens[0].line,
                            file,
                        };
                        return Err(err);
                    },
                }
            }
            node::NodeType::ParseNode { format } =>{
                match parse_traitment(symbols, &format){
                    Ok(_) => {},
                    Err(err) =>{
                        let err=evaluator_error::EvaluatorError{
                            kind:err,
                            line:node.tokens[0].line,
                            file,
                        };
                        return Err(err);
                    },
                }
            }
            node::NodeType::FunctionNode { .. } => continue,
            node::NodeType::ReturnNode {value  } => {
                match value{
                    value::ReturnValue::None => return Ok(Some(value::Value::set_as_null())),
                    value::ReturnValue::Value { value } =>{
                        match get_value_from_value_source(symbols, value){
                            Ok(value) => return Ok(Some(value)),
                            Err(err) => return Err(evaluator_error::EvaluatorError{kind:err,line:node.tokens[0].line,file,}),
                        }
                    },
                }
            },
            node::NodeType::DoNode { name,sublevels, arguments } =>{
                match do_traitment(symbols, &name, arguments,node.tokens[0].line,file.clone(),&sublevels){
                    Ok(_) => {},
                    Err(err) => return Err(err),
                }
            },
            node::NodeType::IncrementNode { ide }|node::NodeType::DecrementNode { ide }=>{
                match increment_decrement_tractment(symbols, ide, node.kind){
                    Ok(_) => {},
                    Err(err) =>{
                        let err=evaluator_error::EvaluatorError{
                            kind:err,
                            line:node.tokens[0].line,
                            file,
                        };
                        return Err(err);
                    },
                }
            }
            node::NodeType::IncludeNode { .. } => continue,
            node::NodeType::LenNode { ide } =>{
                match len_tractement(symbols, &ide){
                    Ok(_) => {},
                    Err(err) => {
                        let err=evaluator_error::EvaluatorError{
                            kind:err,
                            line:node.tokens[0].line,
                            file,
                        };
                        return Err(err);
                    },
                }
            },
        }
    }
    Ok(None)
}
//Function to make the traitment of the print instruction
fn print_traitment(symbols:&mut SymbolTable,jump:&bool,nl:&bool)->Result<bool,evaluator_error::ErrorType>{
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
        value::ValueType::Float(num) =>num.to_string(),
        value::ValueType::Int(num) =>num.to_string(),
        value::ValueType::UInt(num) =>num.to_string(),
        value::ValueType::Boolean(bool) =>bool.to_string(),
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
//Function to make the traitment of the copy instruction
fn copy_traitment(ide:value_source::Identifier,symbols:&mut SymbolTable)->Result<bool,evaluator_error::ErrorType>{
    let value= match symbols.copy_stack(){
        Ok(val) => val,
        Err(_) => return Err(evaluator_error::ErrorType::StackEmpty{expected:1,found:0}),
    };
    match ide{
        value_source::Identifier::Variable(name) =>{
            match symbols.set_variable_value(&name, value){
                Ok(_) => return Ok(true),
                Err(error) => return Err(error),
            }
        }
        value_source::Identifier::Array { name, position } =>{
                //Getting position in the array
                let index:usize=match get_position_array(symbols, &position){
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
fn push_traitment(node:&node::NodeType,symbols:&mut SymbolTable)->Result<bool,evaluator_error::ErrorType>{
    //Checking if we have entered with the correct node to get the atributes
    if let node::NodeType::Pushnode {value} = node {
        match get_value_from_value_source(symbols, value.clone()){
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
//Function to treat an operation
fn operation_treatment(symbols:&mut SymbolTable,node:&node::NodeType)->Result<bool,evaluator_error::ErrorType>{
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
fn treatment_read(symbols:&mut SymbolTable,format:&variable::VariableType)->Result<bool,evaluator_error::ErrorType>{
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
fn pop_traitment(symbols:&mut SymbolTable,ide:value_source::Identifier)->Result<bool, evaluator_error::ErrorType>{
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
                let index:usize=match get_position_array(symbols, &position){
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
//Function to get position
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
                        return Err(evaluator_error::ErrorType::ArrayNotDefined { name:name.clone() });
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
fn parse_traitment(symbols:&mut SymbolTable,format:&variable::VariableType)->Result<bool,evaluator_error::ErrorType>{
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
                Err(_) => return Err(evaluator_error::ErrorType::ConversionError { value: text.clone(), format: String::from("float")}),
            }
        },
        //Original is a text and we want a boolean
        (value::ValueType::Text(text), variable::VariableType::Boolean) => value::Value::set_as_bool(text!=""),
        //Original is a text and we want an int
        (value::ValueType::Text(text), variable::VariableType::Int) =>{
            match text.parse::<i64>(){
                Ok(num) => value::Value::set_as_int(num),
                Err(_) => return Err(evaluator_error::ErrorType::ConversionError { value: text.clone(), format: String::from("int")}),
            }
        },
        //Original is a text and we want an uint
        (value::ValueType::Text(text), variable::VariableType::UInt) => {
            match text.parse::<usize>(){
                Ok(num) => value::Value::set_as_uint(num),
                Err(_) => return Err(evaluator_error::ErrorType::ConversionError { value: text.clone(), format: String::from("uint")}),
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

//Function to get the objective value
fn get_value_from_value_source(symbols:&mut SymbolTable,value:value_source::ValueSource)->Result<value::Value,evaluator_error::ErrorType>{
    //Checking if a literal value
        if let value_source::ValueSource::Literal(value_to_use)=value{
            //Code for ok status
            return Ok(value_to_use);
        }
        //Checking if is an identifier to get the identifier
        if let value_source::ValueSource::Identifier(ide)=value{
            match ide{
                //Case is a variable
                value_source::Identifier::Variable(name) =>{
                    match symbols.get_variable_value(&name){
                        Ok(value) =>{
                            if value.is_a_null(){
                                    return Err(evaluator_error::ErrorType::VariableNotInicializated { name:name.clone() });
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
                                return Err(evaluator_error::ErrorType::ArrayNotInicializated { name:name.clone(),position:index});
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

fn do_traitment(symbols:&mut SymbolTable,name:&String,arguments:Vec<value_source::ValueSource>,line:usize,file:String,sublevels:&Vec<String>)->Result<bool,evaluator_error::EvaluatorError>{
    let mut local_symbols=SymbolTable::new();
    let actions_to_do;
    let parameters_expected;
    let type_return;
    //Checking if the identifier exists
    if !symbols.cointais_identifier(name){
        return Err(evaluator_error::EvaluatorError{kind:evaluator_error::ErrorType::SymbolNotDefined { name: name.clone() },line,file});
    }
    //Getting the function to execute
    let function=resolve_function(symbols, name, sublevels, line, file.clone())?;

    //Checking if the name is a variable
    if symbols.is_variable(name){
        let _=local_symbols.add_existent_variable(name.clone(), match symbols.get_variable(name){
            Ok(var) => var,
            Err(err) =>return Err(evaluator_error::EvaluatorError{kind:err,line,file}),
        });
    }
    //Checking if the name is a array
    if symbols.contains_array(name){
        let _=local_symbols.add_existent_array(name.clone(), match symbols.get_array(name){
            Ok(arr) => arr,
            Err(err) =>return Err(evaluator_error::EvaluatorError{kind:err,line,file}),
        });
    }

    //Set values
    actions_to_do=function.actions;
    parameters_expected=function.parameters;
    type_return=function.return_value;
    
    //checking if parameters are not okey
    if !is_correct_parameter(&mut local_symbols, symbols, &arguments, &parameters_expected){
        return Err(evaluator_error::EvaluatorError{kind:evaluator_error::ErrorType::InvalidArgument,line,file});
    }
    local_symbols.set_functions(symbols.get_functions());
    //Execute all the actions of the function
    let value=match evaluate_nodes(actions_to_do, &mut local_symbols,file.clone()){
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
        _=>return Err(evaluator_error::EvaluatorError{kind:evaluator_error::ErrorType::InvalidReturnValue,line,file}),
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
                        match local_symbols.add_variable(parameters[index].name.clone(), parameters[index].kind.clone(),parameters[index].constant){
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
                                        match local_symbols.add_variable(parameters[index].name.clone(), parameters[index].kind.clone(),parameters[index].constant){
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
                                    let _=local_symbols.add_array(parameters[index].name.clone(), parameters[index].kind.clone(),Box::new(value_source::ValueSource::Literal(value::Value::set_as_uint(var.positions))),parameters[index].constant);
                                    let _ =local_symbols.set_array(parameters[index].name.clone(), var.values.clone());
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

fn increment_decrement_tractment(symbols:&mut SymbolTable,ide:Option<value_source::Identifier>,instruction:node::NodeType)->Result<bool,evaluator_error::ErrorType>{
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
                    let index:usize=match get_position_array(symbols, &position){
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
                    let index:usize=match get_position_array(symbols, &position){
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
fn len_tractement(symbols:&mut SymbolTable,name:&String)->Result<bool,evaluator_error::ErrorType>{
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