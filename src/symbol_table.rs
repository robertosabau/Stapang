use crate::{array, evaluator, evaluator_error, functions, node, parameter, value, value_source, variable};
use std::{collections::HashMap};
//Struct for symbol table
pub struct SymbolTable{
    variables: HashMap<String, variable::Variable>,
    variable_functions:HashMap<String,functions::Function>,
    arrays: HashMap<String,array::Array>,
    array_functions:HashMap<String,functions::Function>,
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
            }
    }

    //Function to set symbols
    pub fn set_functions(&mut self, symbols:HashMap<String,functions::Function>){
        self.functions=symbols;
    }

    //Function to return the symbols
    pub fn get_functions(&self,)->HashMap<String,functions::Function>{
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
    pub fn cointais_identifier(&self,ide:&String)->bool{
        return self.variables.contains_key(ide)||self.arrays.contains_key(ide)||self.functions.contains_key(ide);
    }
    //Checks if is a variable
    pub fn is_variable(&self,ide:&String)->bool{
        self.variables.contains_key(ide)
    }
    //Added variable in symbol table
    pub fn add_variable(&mut self,name:String,kind:variable::VariableType)->Result<bool,evaluator_error::ErrorType>{
        if self.cointais_identifier(&name){
            return Err(evaluator_error::ErrorType::SymbolRedefined { name });
        }
        let variable=variable::Variable::new(kind);
        self.variables.insert(name, variable);
        Ok(true)
    }
    //Added an existent variable
    pub fn add_existent_variable(&mut self,name:String,var:variable::Variable)->Result<bool,evaluator_error::ErrorType>{
        if self.cointais_identifier(&name){
            return Err(evaluator_error::ErrorType::SymbolRedefined { name });
        }
        self.variables.insert(name, var);
        Ok(true)
    }
    //Getting value from a variable
    pub fn get_variable_value(&mut self,name:&String)->Result<value::Value,evaluator_error::ErrorType>{
        let variable=match self.variables.get(name){
            Some(variable) => variable,
            None => return Err(evaluator_error::ErrorType::VariableNotDefined { name:name.clone() }),
        };
        Ok(variable.get_value())
    }
    //Get the variable
    pub fn get_variable(&mut self,name:&String)->Result<variable::Variable,evaluator_error::ErrorType>{
        let variable=match self.variables.get(name){
            Some(variable) => variable,
            None => return Err(evaluator_error::ErrorType::VariableNotDefined { name:name.clone() }),
        };
        Ok(variable.clone())
    }
    //Putting a value in a variable
    pub fn set_variable_value(&mut self,name:&String,val:value::Value)->Result<bool,evaluator_error::ErrorType>{
        let variable=match self.variables.get_mut(name){
            Some(var) => var,
            None => return Err(evaluator_error::ErrorType::VariableNotDefined { name:name.clone() }),
        };
        if !variable.set_value(val){
            return Err(evaluator_error::ErrorType::InvalidValue)
        }
        Ok(true)
    }
    //Function to get function to variable if it exits
    pub fn get_variable_function(&mut self,function:&String)->Option<functions::Function>{
        let funtion=self.variable_functions.get(function);
        return funtion.cloned();
    }

    //Checking if the array exists
    pub fn contains_array(&self,arr:&String)->bool{
        return self.arrays.contains_key(arr);
    }
    //Added array in symbol table
    pub fn add_array(&mut self,name:String,kind:variable::VariableType,positions:Box<value_source::ValueSource>)->Result<bool,evaluator_error::ErrorType>{
        if self.cointais_identifier(&name){
            return Err(evaluator_error::ErrorType::SymbolRedefined { name });
        }
        let array=match evaluator::get_position_array(&mut *self, &positions){
            Ok(pos) => {
                match array::Array::new(kind,pos){
                    Ok(ar) => ar,
                    Err(err) => return Err(err),
                }},
            Err(error) => return Err(error),
        };
        self.arrays.insert(name, array);
        Ok(true)
    }
    //Set an array all his values
    pub fn set_array(&mut self, name:String,values:Vec<value::Value>)->Result<bool,evaluator_error::ErrorType>{
        let array=match self.arrays.get_mut(&name){
            Some(array) => array,
            None => return Err(evaluator_error::ErrorType::VariableNotDefined { name:name.clone() }),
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
    pub fn add_existent_array(&mut self,name:String,arr:array::Array)->Result<bool,evaluator_error::ErrorType>{
        if self.cointais_identifier(&name){
            return Err(evaluator_error::ErrorType::SymbolRedefined { name });
        }
        self.arrays.insert(name, arr);
        Ok(true)
    }
    //Get the variable
    pub fn get_array(&mut self,name:&String)->Result<array::Array,evaluator_error::ErrorType>{
        let array=match self.arrays.get(name){
            Some(array) => array,
            None => return Err(evaluator_error::ErrorType::VariableNotDefined { name:name.clone() }),
        };
        Ok(array.clone())
    }
    //Getting value from a array position
    pub fn get_array_position_value(&self,name:&String,position: usize)->Result<value::Value,evaluator_error::ErrorType>{
        let array =match self.arrays.get(name){
            Some(array) => array,
            None => return Err(evaluator_error::ErrorType::ArrayNotDefined { name:name.clone() }),
        };
        let value=match array.get_value(position.clone()){
            Ok(val) => val,
            Err(error) => return Err(error),
        };
        Ok(value)
    }
    //Putting a value in a position in an array
    pub fn set_array_position_value(&mut self,name:&String,position: usize,val:value::Value)->Result<bool,evaluator_error::ErrorType>{
        let array=match self.arrays.get_mut(name){
            Some(arr) => arr,
            None => return Err(evaluator_error::ErrorType::ArrayNotDefined { name:name.clone() }),
        };
        match array.set_value(val,position){
            Ok(_) => Ok(true),
            Err(err) => return Err(err),
        }
    }
    //Function to get function to array if it exits
    pub fn get_array_function(&mut self,function:&String)->Option<functions::Function>{
        let funtion=self.array_functions.get(function);
        return funtion.cloned();
    }

    //Add a function
    pub fn add_function(&mut self,name:String,parameters:Vec<parameter::Parameter>,actions:Vec<node::Node>,return_value:functions::FunctionReturnType)->Result<bool,evaluator_error::ErrorType>{
        if self.functions.contains_key(&name){
            return Err(evaluator_error::ErrorType::SymbolRedefined { name });
        }
        self.functions.insert(name,functions::Function {parameters, return_value,actions });
        Ok(true)
    }
    //Check if is a function
    pub fn is_function(&self,ide:&String)->bool{
        if self.functions.contains_key(ide){
            let symbol=self.functions.get(ide).unwrap();
            return matches!(*symbol, functions::Function { .. });
        }
        false
    }
    //Get a function
    pub fn get_function(&self,ide:&String)->Option<functions::Function>{
        if !self.is_function(ide){
            return None;
        }
        let function=self.functions.get(ide).unwrap();
        return Some(function.clone());
    }

    
}