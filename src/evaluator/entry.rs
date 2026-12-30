use std::collections::HashSet;
use std::path::PathBuf;
use crate::evaluator::{input_output,stack,arithmetic,getters,functions,internal_actions};
use crate::errors::{error,evaluator_error};
use crate::structures::{symbol_table::SymbolTable,node,value,value_source,};

//Function to start the evaluation
pub fn evaluation(nodes:Vec<node::Node>,file:&String,given_symbols:Option<&mut SymbolTable>,included_files: &mut HashSet<PathBuf>)->Result<bool,error::Error>{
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
                    Err(err) => return Err(error::Error::Evaluator { error:evaluator_error::EvaluatorError{kind:err,line:node.tokens[0].line,file:file.clone()}}),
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
    match evaluate_nodes(&nodes,&mut symbols,&file){
        Ok(_)=>{
            return Ok(true);
        }
        Err(err)=>{
            return Err(error::Error::Evaluator { error: err });
        }
    }
}

//Function to send the node where it has to go
pub fn evaluate_nodes(nodes:&Vec<node::Node>,mut symbols:&mut SymbolTable,file:&String)->Result<Option<value::Value>, evaluator_error::EvaluatorError>{
    //For to pass around every node
    for node in nodes{
        match &node.kind{
            node::NodeType::AddNode|node::NodeType::AndNode|node::NodeType::GreaterEquNode|node::NodeType::GreaterNode|node::NodeType::DivNode
            |node::NodeType::EquNode|node::NodeType::LessEquNode|node::NodeType::SubNode|node::NodeType::MultNode|node::NodeType::ModNode
            |node::NodeType::LessNode|node::NodeType::OrNode|node::NodeType::NotNode =>{
                match arithmetic::operation_treatment(&mut symbols, &node.kind){
                    Ok(_) => continue,
                    Err(error) =>{
                        let error=evaluator_error::EvaluatorError{
                            kind:error,
                            line:node.tokens[0].line,
                            file:file.clone(),
                        };
                        return Err(error);
                    }
                }

            }
            node::NodeType::ArrNode {name,positions,kind,asign_value ,constant}=>{
                let path=match (positions.declared_position.clone(),positions.asigned_position){
                    (None, None) => return Err(evaluator_error::EvaluatorError{kind: evaluator_error::ErrorType::InternarError, line:node.tokens[0].line,file:file.clone(), }),
                    (None, Some(number)) => Box::new(value_source::ValueSource::Literal(value::Value::set_as_uint(number))),
                    (Some(pos), None) => pos,
                    (Some(pos), Some(num)) =>{
                        let value=match getters::get_position_array(symbols,&pos){
                            Ok(val)=>val,
                            Err(error) =>return Err(evaluator_error::EvaluatorError{kind: error, line:node.tokens[0].line,file:file.clone(), }),
                        };
                        if value==num{
                            pos
                        }
                        else
                        {
                            return Err(evaluator_error::EvaluatorError{kind: evaluator_error::ErrorType::InitializedArrayWithLenghtExpected { number: value }, line:node.tokens[0].line,file:file.clone(), });
                        }
                    },
                };
                //Adding array if all good
                match symbols.add_array(name.clone(), kind, &path,constant){
                    Ok(_) => {},
                    Err(error) =>return Err(evaluator_error::EvaluatorError{kind: error, line:node.tokens[0].line,file:file.clone(), }),
                }
                //Checking if there is an asign_value
                match asign_value {
                    Some(values) =>{ 
                        let mut value_list=Vec::new();
                        for value_source in values{
                            match getters::get_value_from_value_source(symbols, value_source){
                                Ok(value) => value_list.push(value),
                                Err(err) =>return Err(evaluator_error::EvaluatorError{kind: err, line:node.tokens[0].line,file:file.clone(), }),
                            }
                        }
                        match symbols.set_array(name, &value_list){
                            Ok(_)=>continue,
                            Err(err)=>return Err(evaluator_error::EvaluatorError{kind: err, line:node.tokens[0].line,file:file.clone(), }),
                        }
                    }
                    None => continue,
                }
            }
            node::NodeType::VoidNode=>{
                return Ok(None);
            }
            node::NodeType::Popnode { ide } =>{
                match stack::pop_traitment(symbols,ide){
                    Ok(_) =>{}
                    Err(error) =>return Err(evaluator_error::EvaluatorError{kind:error,line:node.tokens[0].line,file:file.clone(),}),
                }
            }
            node::NodeType::Pushnode { .. } =>{
                match stack::push_traitment( &node.kind,&mut symbols){
                    Ok(_) => continue,
                    Err(error) => {
                        let err=evaluator_error::EvaluatorError{
                            kind:error,
                            line:node.tokens[0].line,
                            file:file.clone(),
                        };
                        return Err(err);
                    }
                }
            }
            node::NodeType::PrintNode{ln,newline} =>{
                match input_output::print_traitment(&mut symbols,&ln,&newline){
                    Ok(_) => {},
                    Err(err) =>{ 
                        let error=evaluator_error::EvaluatorError{
                            kind:err,
                            line:node.tokens[0].line,
                            file:file.clone(),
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
                                file:file.clone(),
                            });
                    } 
                };
                //Checking if the value is not a boolean
                if !(value.is_a_true()||value.is_a_false()){
                    return Err(evaluator_error::EvaluatorError{
                        kind: evaluator_error::ErrorType::BooleanExpected,
                        line: node.tokens[0].line,
                        file:file.clone(),
                    })
                }
                //Executing instruction in case of true
                if value.is_a_true(){
                    match evaluate_nodes(&instructions, symbols,file){
                        Ok(Some(value)) => return Ok(Some(value)),
                        Ok(None) => continue,
                        Err(error) => return Err(error),
                    }
                }
                //Executing instruction in case of false
                else{
                    match evaluate_nodes(&else_instructions, symbols,file){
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
                                file:file.clone(),
                            });
                        
                    } 
                };
                //Checking if the value is not a boolean
                if !(value.is_a_true()||value.is_a_false()){
                    return Err(evaluator_error::EvaluatorError{
                        kind: evaluator_error::ErrorType::BooleanExpected,
                        line: node.tokens[0].line,
                        file:file.clone(),
                    })
                }
                //Entering a while if the value was a boolean true
                while value.is_a_true(){
                    match evaluate_nodes(&instructions, symbols,file){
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
                                file:file.clone(),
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
                    Err(error) => return Err(evaluator_error::EvaluatorError{kind: error, line:node.tokens[0].line,file:file.clone(), }),
                }
                match asing_value{
                    Some(value_source) =>{
                        //Getting value
                        let value=match getters::get_value_from_value_source(symbols, value_source){
                            Ok(val) => val,
                            Err(error) => return Err(evaluator_error::EvaluatorError{kind: error, line:node.tokens[0].line,file:file.clone(), }),
                        };
                        match symbols.set_variable_value(&name, value){
                            Ok(_) => continue,
                            Err(error) => return Err(evaluator_error::EvaluatorError{kind: error, line:node.tokens[0].line,file:file.clone(), }),
                        }
                    },
                    None => continue,
                }
            }
            node::NodeType::ReadNode {format} => {
                match input_output::treatment_read(symbols, &format){
                    Ok(_) =>{}
                    Err(error) => {
                        let err=evaluator_error::EvaluatorError{
                            kind:error,
                            line:node.tokens[0].line,
                            file:file.clone(),
                        };
                        return Err(err);
                    }
                }
            }
            node::NodeType::Copynode { ide } =>{
                match stack::copy_traitment( ide, symbols){
                    Ok(_) =>{},
                    Err(err) =>{
                        let err=evaluator_error::EvaluatorError{
                            kind:err,
                            line:node.tokens[0].line,
                            file:file.clone(),
                        };
                        return Err(err);
                    },
                }
            }
            node::NodeType::ParseNode { format } =>{
                match stack::parse_traitment(symbols, &format){
                    Ok(_) => {},
                    Err(err) =>{
                        let err=evaluator_error::EvaluatorError{
                            kind:err,
                            line:node.tokens[0].line,
                            file:file.clone(),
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
                        match getters::get_value_from_value_source(symbols, value){
                            Ok(value) => return Ok(Some(value)),
                            Err(err) => return Err(evaluator_error::EvaluatorError{kind:err,line:node.tokens[0].line,file:file.clone(),}),
                        }
                    },
                }
            },
            node::NodeType::DoNode { name,sublevels, arguments } =>{
                match functions::do_traitment(symbols, &name, &arguments,node.tokens[0].line,file,&sublevels){
                    Ok(_) => {},
                    Err(err) => return Err(err),
                }
            },
            node::NodeType::IncrementNode { ide }|node::NodeType::DecrementNode { ide }=>{
                match arithmetic::increment_decrement_tractment(symbols, ide, node.kind.clone()){
                    Ok(_) => {},
                    Err(err) =>{
                        let err=evaluator_error::EvaluatorError{
                            kind:err,
                            line:node.tokens[0].line,
                            file:file.clone(),
                        };
                        return Err(err);
                    },
                }
            }
            node::NodeType::IncludeNode { .. } => continue,
            node::NodeType::LenNode { ide } =>{
                match internal_actions::len_tractement(symbols, &ide){
                    Ok(_) => {},
                    Err(err) => {
                        let err=evaluator_error::EvaluatorError{
                            kind:err,
                            line:node.tokens[0].line,
                            file:file.clone(),
                        };
                        return Err(err);
                    },
                }
            },
        }
    }
    Ok(None)
}