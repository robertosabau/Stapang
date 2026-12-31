use std::{collections::HashMap};
use crate::structures::{array,functions,node,parameter,value,value_source,variable};
use crate::evaluator::getters;
use crate::errors::evaluator_error;
//Struct for symbol table
pub struct SymbolTable{
    pub call_depth: usize,
    variables: HashMap<String, variable::Variable>,
    arrays: HashMap<String,array::Array>,
    functions: HashMap<String,functions::Function>,
    stack: Vec<value::Value>,
}
//Functions for the symbol table
impl SymbolTable{
    pub fn new()->Self{
        Self {
            variables: HashMap::new(),
            arrays: HashMap::new(),
            functions: HashMap::new(),
            stack: Vec::new(),
            call_depth:0,
            }
    }

    //Function to set symbols
    pub fn set_functions(&mut self, symbols:HashMap<String,functions::Function>){
        self.functions=symbols;
    }

    //Function to return the symbols
    pub fn get_functions(&self)->HashMap<String,functions::Function>{
        self.functions.clone()
    }

    //Function to pop a value from the stack
    pub fn pop_stack(&mut self)->Result<value::Value,bool>{
        match self.stack.pop(){
            Some(val) => return Ok(val),
            None => return Err(false),
        }
    }
    //Function to copy a value from the stack
    pub fn copy_stack(&mut self)->Result<value::Value,bool>{
        match self.stack.last(){
            Some(val) => return Ok(val.clone()),
            None => return Err(false),
        }
    }
    //Function to push a value from the stack
    pub fn push_stack(&mut self,value:value::Value){
        self.stack.push(value);
    }
    //Checks if the identifier is used for arrays or variable
    pub fn cointais_identifier(&self,ide:&str)->bool{
        return self.variables.contains_key(ide)||self.arrays.contains_key(ide)||self.functions.contains_key(ide);
    }
    //Checks if is a variable
    pub fn is_variable(&self,ide:&str)->bool{
        self.variables.contains_key(ide)
    }
    //Added variable in symbol table
    pub fn add_variable(&mut self,name:&str,kind:&variable::VariableType,constant:&bool)->Result<bool,evaluator_error::ErrorType>{
        if self.cointais_identifier(&name.to_string()){
            return Err(evaluator_error::ErrorType::SymbolRedefined { name:name.to_string() });
        }
        let variable=variable::Variable::new(kind.clone(),*constant);
        self.variables.insert(name.to_string(), variable);
        Ok(true)
    }
    //Added an existent variable
    pub fn add_existent_variable(&mut self,name:&str,var:variable::Variable)->Result<bool,evaluator_error::ErrorType>{
        if self.cointais_identifier(&name.to_string()){
            return Err(evaluator_error::ErrorType::SymbolRedefined { name:name.to_string() });
        }
        self.variables.insert(name.to_string(), var);
        Ok(true)
    }
    //Getting value from a variable
    pub fn get_variable_value(&mut self,name:&str)->Result<value::Value,evaluator_error::ErrorType>{
        let variable=match self.variables.get(&name.to_string()){
            Some(variable) => variable,
            None => return Err(evaluator_error::ErrorType::VariableNotDefined { name:name.to_string() }),
        };
        Ok(variable.get_value())
    }
    //Get the variable
    pub fn get_variable(&mut self,name:&str)->Result<variable::Variable,evaluator_error::ErrorType>{
        let variable=match self.variables.get(&name.to_string()){
            Some(variable) => variable,
            None => return Err(evaluator_error::ErrorType::VariableNotDefined { name:name.to_string() }),
        };
        Ok(variable.clone())
    }
    //Putting a value in a variable
    pub fn set_variable_value(&mut self,name:&str,val:value::Value)->Result<bool,evaluator_error::ErrorType>{
        let variable=match self.variables.get_mut(&name.to_string()){
            Some(var) => var,
            None => return Err(evaluator_error::ErrorType::VariableNotDefined { name:name.to_string() }),
        };
        match variable.set_value(val){
            Ok(_) => Ok(true),
            Err(err) => Err(err),
        }
    }

    //Checking if the array exists
    pub fn contains_array(&self,arr:&str)->bool{
        return self.arrays.contains_key(arr);
    }
    //Added array in symbol table
    pub fn add_array(&mut self,name:&str,kind:&variable::VariableType,positions:&Box<value_source::ValueSource>,constant:&bool)->Result<bool,evaluator_error::ErrorType>{
        if self.cointais_identifier(&name.to_string()){
            return Err(evaluator_error::ErrorType::SymbolRedefined { name:name.to_string() });
        }
        let array=match getters::get_position_array(&mut *self, &positions){
            Ok(pos) => {
                match array::Array::new(kind.clone(),pos,*constant){
                    Ok(ar) => ar,
                    Err(err) => return Err(err),
                }},
            Err(error) => return Err(error),
        };
        self.arrays.insert(name.to_string(), array);
        Ok(true)
    }
    //Set an array all his values
    pub fn set_array(&mut self, name:&str,values:&[value::Value])->Result<bool,evaluator_error::ErrorType>{
        let array=match self.arrays.get_mut(&name.to_string()){
            Some(array) => array,
            None => return Err(evaluator_error::ErrorType::VariableNotDefined { name:name.to_string() }),
        };
        for i in 0..values.len(){
            match array.set_value(values[i].clone(),i){
                Ok(_) => continue,
                Err(err) => return Err(err),
            }
        }
        Ok(true)
    }
    //Added array in symbol table
    pub fn add_existent_array(&mut self,name:&str,arr:array::Array)->Result<bool,evaluator_error::ErrorType>{
        if self.cointais_identifier(name){
            return Err(evaluator_error::ErrorType::SymbolRedefined { name:name.to_string() });
        }
        self.arrays.insert(name.to_string(), arr);
        Ok(true)
    }
    //Get the variable
    pub fn get_array(&mut self,name:&str)->Result<array::Array,evaluator_error::ErrorType>{
        let array=match self.arrays.get(&name.to_string()){
            Some(array) => array,
            None => return Err(evaluator_error::ErrorType::VariableNotDefined { name:name.to_string() }),
        };
        Ok(array.clone())
    }
    //Getting value from a array position
    pub fn get_array_position_value(&self,name:&str,position: usize)->Result<value::Value,evaluator_error::ErrorType>{
        let array =match self.arrays.get(&name.to_string()){
            Some(array) => array,
            None => return Err(evaluator_error::ErrorType::ArrayNotDefined { name:name.to_string() }),
        };
        let value=match array.get_value(position.clone()){
            Ok(val) => val,
            Err(error) => return Err(error),
        };
        Ok(value)
    }
    //Putting a value in a position in an array
    pub fn set_array_position_value(&mut self,name:&str,position: usize,val:value::Value)->Result<bool,evaluator_error::ErrorType>{
        let array=match self.arrays.get_mut(&name.to_string()){
            Some(arr) => arr,
            None => return Err(evaluator_error::ErrorType::ArrayNotDefined { name:name.to_string() }),
        };
        match array.set_value(val,position){
            Ok(_) => Ok(true),
            Err(err) => return Err(err),
        }
    }

    //Add a function
    pub fn add_function(&mut self,name:&str,parameters:Vec<parameter::Parameter>,actions:Vec<node::Node>,return_value:functions::FunctionReturnType)->Result<bool,evaluator_error::ErrorType>{
        if self.functions.contains_key(&name.to_string()){
            return Err(evaluator_error::ErrorType::SymbolRedefined { name:name.to_string() });
        }
        self.functions.insert(name.to_string(),functions::Function {parameters:parameters.into_boxed_slice(), return_value:return_value,actions:actions.into_boxed_slice() });
        Ok(true)
    }
    //Check if is a function
    pub fn is_function(&self,ide:&str)->bool{
        if self.functions.contains_key(ide){
            let symbol=self.functions.get(ide).unwrap();
            return matches!(*symbol, functions::Function { .. });
        }
        false
    }
    //Get a function
    pub fn get_function(&self,ide:&str)->Option<functions::Function>{
        if !self.is_function(ide){
            return None;
        }
        let function=self.functions.get(ide).unwrap();
        return Some(function.clone());
    }

    
}