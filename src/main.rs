use std::collections::HashSet;
use std::env;
use std::fs;
use std::time::{Duration, Instant};
use std::path::{Path, PathBuf};
use crate::errors::lexer_error;
use crate::errors::parser_error;
use crate::errors::evaluator_error;
use crate::errors::error;
use crate::structures::node;
use crate::structures::symbol_table;
mod lexer;
mod errors;
mod parser;
mod evaluator;
mod structures;
mod internal_declarations;
fn main() {
    //Obtaining args
    let args: Vec<String> = env::args().collect();

    //Checking len of the args
    if args.len() < 2 {
        eprintln!("Usage: {} <file> [-t | --time]", env!("CARGO_PKG_NAME").to_lowercase());
        std::process::exit(1);
    }

    //Checking if is a search of version of the interpreter
    if args.len() == 2 && (args[1] == "-v" || args[1] == "--version"||args[1]=="-V"){
        println!("{} v{}", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
        return;
    }
    //Getting the file
    let file_route = &args[1];

    //Checking if there is is wanted to show the time of execution
    let measure_time = args.get(2).map(|arg| arg == "-t" || arg == "--time").unwrap_or(false);
    //starting timer, if is solicitated
    let start_time = if measure_time {
        Some(Instant::now())
    } else {
        None
    };
    //List of included files
    let mut included_files: HashSet<PathBuf> = HashSet::new();

    match execute_file(file_route,None,&mut included_files){
        Ok(_) => {},
        Err(err) => {
            match err{
                error::Error::Lexer { error } => show_lexer_error(error),
                error::Error::Parser { error } => show_parser_error(error),
                error::Error::Evaluator { error } => show_evaluator_error(error),
            } 
            std::process::exit(1);
        }
    }
    if let Some(start)=start_time{
        let duration=start.elapsed();
        eprintln!("\nExecution time: {}",format_duration(duration));
    }
}

fn show_lexer_error(error:lexer_error::LexerError){
    eprint!("\x1b[31m\n");
    match error.kind{
        lexer_error::ErrorType::UnclosedString=>{
            eprintln!("Syntax Error: Unterminated string in line {} in file {}",error.line,error.file);
        },
        lexer_error::ErrorType::InvalidCharacter{car}=>{
            eprintln!("Syntax Error: Invalid character '{}' found in line {} in file {}",car,error.line,error.file);
        }
        lexer_error::ErrorType::InvalidIndentifier{ide}=>{
            eprintln!("Syntax Error: Invalid identifier \"{}\" found in line {} in file {}",ide,error.line,error.file);
        }
        lexer_error::ErrorType::InvalidNumber{num} =>{
            eprintln!("Syntax Error: Invalid number \"{}\" found in line {} in file {}",num,error.line,error.file);
        }
    }
    eprint!("\x1b[0m");
}
fn show_parser_error(error:parser_error::ParserError){
    eprint!("\x1b[31m\n");
    match error.kind{
        parser_error::ErrorType::KeyWorldExpected=>{
            eprintln!("Syntax Error: Keyword expected in line {} in file {}",error.line,error.file);
        }
        parser_error::ErrorType::ValueExcepted=>{
            eprintln!("Syntax Error: Value expected in line {} in file {}",error.line,error.file);
        }
        parser_error::ErrorType::SemiColonExpected=>{
            eprintln!("Syntax Error: ';' expected in line {} in file {}",error.line,error.file);
        }
        parser_error::ErrorType::OpenBracketExpected=>{
            eprintln!("Syntax Error: '[' expected in line {} in file {}",error.line,error.file);
        }
        parser_error::ErrorType::CloseBrakectExpected=>{
            eprintln!("Syntax Error: ']' expected in line {} in file {}",error.line,error.file);
        }
        parser_error::ErrorType::NumberExpected=>{
            eprintln!("Syntax Error: An unsigned number expected in line {} in file {}",error.line,error.file);
        }
        parser_error::ErrorType::OpenCurvyBrackedExpected=>{
            eprintln!("Syntax Error: '{{' expected in line {} in file {}",error.line,error.file);
        }
        parser_error::ErrorType::CloseCurvyBrackedExpected=>{
            eprintln!("Syntax Error: '}}' expected in line {} in file {}",error.line,error.file);
        }
        parser_error::ErrorType::ColonExpected=>{
            eprintln!("Syntax Error: ':' expected in line {} in file {}",error.line,error.file);
        }
        parser_error::ErrorType::TypeExpected=>{
            eprintln!("Syntax Error: Type expected in line {} in file {}",error.line,error.file);
        }
        parser_error::ErrorType::IdentifierExpected =>{
            eprintln!("Syntax Error: Identifier expected in line {} in file {}",error.line,error.file);
        }
        parser_error::ErrorType::OpenParenthesisExpected => {
            eprintln!("Syntax Error: '(' expected in line {} in file {}",error.line,error.file);
        }
        parser_error::ErrorType::CloseParenthesisExpected => {
            eprintln!("Syntax Error: ')' expected in line {} in file {}",error.line,error.file);
        }
        parser_error::ErrorType::CommaExpected => {
            eprintln!("Syntax Error: ',' expected in line {} in file {}",error.line,error.file);
        }
        parser_error::ErrorType::StructureExpected => {
            eprintln!("Syntax Error: data structure expected in line {} in file {}",error.line,error.file);
        }
        parser_error::ErrorType::StringExpected => {
            eprintln!("Syntax Error: string expected in line {} in file {}",error.line,error.file);
        }
        parser_error::ErrorType::AsignedValueExpected =>{
            eprintln!("Syntax Error: asign value for a constant expected in line {} in file {}",error.line,error.file);
        }
    }
    eprint!("\x1b[0m");
}
fn show_evaluator_error(error:evaluator_error::EvaluatorError){
    eprint!("\x1b[31m\n");
    match error.kind {
        evaluator_error::ErrorType::BooleanExpected=>{
            eprintln!("Runtime Error: Boolean value expected at the top of the stack in line {} in file {}",error.line,error.file);
        }
        evaluator_error::ErrorType::StackEmpty{expected,found} =>{
            if expected==1{
                eprintln!("Runtime Error: Expected {} value in the stack but found only {} in line {} in file {}",expected,found,error.line,error.file)
            }
            else{
                eprintln!("Runtime Error: Expected {} values in the stack but found only {} in line {} in file {}",expected,found,error.line,error.file)
            }
        }
        evaluator_error::ErrorType::VariableNotDefined { name } =>{
            eprintln!("Runtime Error: Variable '{}' is not defined in line {} in file {}",name,error.line,error.file)
        }
        evaluator_error::ErrorType::ArrayNotDefined { name } =>{ 
            eprintln!("Runtime Error: Array '{}' is not defined in line {} in file {}",name,error.line,error.file)
        }
        evaluator_error::ErrorType::InternarError =>{
            eprintln!("Internal Error: An unexpected error occurred inside the interpreter.")
        }
        evaluator_error::ErrorType::OutOfBound =>{
            eprintln!("Runtime Error: Attempted to access an array position out of bounds in line {} in file {}",error.line,error.file)
        }
        evaluator_error::ErrorType::InvalidType =>{
            eprintln!("Runtime Error: Invalid type used in line {} in file {}",error.line,error.file)
        }
        evaluator_error::ErrorType::DivisionByZero => {
            eprintln!("Runtime Error: Division by zero in line {} in file {}",error.line,error.file)
        }
        evaluator_error::ErrorType::ReadError => {
            eprintln!("Runtime Error: Unable to read from standard input in line {} in file {}",error.line,error.file)
        }
        evaluator_error::ErrorType::ConversionError{value,format} => {
            eprintln!("Runtime Error: Failed to convert \"{}\" into {} in line {} in file {}",value,format,error.line,error.file)
        }
        evaluator_error::ErrorType::InvalidValue => {
            eprintln!("Runtime Error: Attempted to assign an incompatible value to a variable or array position in line {} in file {}",error.line,error.file)
        }
        evaluator_error::ErrorType::VariableNotInicializated { name } =>{
            eprintln!("Runtime Error: Variable '{}' is not initialized in line {} in file {}",name,error.line,error.file)
        }
        evaluator_error::ErrorType::ArrayNotInicializated { name,position } =>{
            eprintln!("Runtime Error: Position {} in array '{}' is not initialized in line {} in file {}",position,name,error.line,error.file)
        }
        evaluator_error::ErrorType::SymbolRedefined { name } =>{
            eprintln!("Runtime Error: Tried to redefine symbol {} in line {} in file {}",name,error.line,error.file)
        }
        evaluator_error::ErrorType::AritmeticOverflow { operator, num1, num2 } => {
            eprintln!("Runtime Error: Arithmetic overflow while evaluating {} {} {} in line {} in file {}",num1,operator,num2,error.line,error.file)
        }
        evaluator_error::ErrorType::MemoryAllocationFailed { byte } =>{
            eprintln!("Runtime Error: Failed to allocate {} bytes in line {} in file {}",byte,error.line,error.file)
        }
        evaluator_error::ErrorType::SymbolNotDefined{name } => {
            eprintln!("Runtime Error: {} not defined in line {} in file {}",name,error.line,error.file)
        }
        evaluator_error::ErrorType::InvalidArgument => {
            eprintln!("Runtime Error: Invalid Argument in line {} in file {}",error.line,error.file)
        }
        evaluator_error::ErrorType::InvalidReturnValue => {
            eprintln!("Runtime Error: Invalid return value in line {} in file {}",error.line,error.file)
        }
        evaluator_error::ErrorType::InitializedArrayWithLenghtExpected { number } =>{
            eprintln!("Runtime Error: An array initializer of lenght {} was expected in line {} in file {}",number,error.line,error.file)
        }
        evaluator_error::ErrorType::FunctionExpected => {
            eprintln!("Runtime Error: Function expected in line {} in file {}",error.line,error.file)
        }
        evaluator_error::ErrorType::DoesNotImplement { origin, function } =>{
            eprintln!("Runtime Error: {} does not implement {} in line {} in file {}",origin,function,error.line,error.file)
        }
        evaluator_error::ErrorType::IntentChangingConstValue =>{
            eprintln!("Runtime Error: Tried to modify a constant in line {} in file {}",error.line,error.file)
        },
        evaluator_error::ErrorType::MaxRecursionDepthExceeded =>{
            eprintln!("Runtime Error: Recursion depth limit exceeded in line {} in file {}",error.line,error.file)
        },
    }
    eprint!("\x1b[0m");
}
fn format_duration(duration:Duration)->String{
    let nanos=duration.as_nanos();
    if nanos < 1_000 {
        format!("{} ns", nanos)
    } else if nanos < 1_000_000 {
        format!("{:.2} µs", nanos as f64 / 1_000.0)
    } else if nanos < 1_000_000_000 {
        format!("{:.2} ms", nanos as f64 / 1_000_000.0)
    } else {
        let total_secs = duration.as_secs_f64();
        if total_secs < 60.0 {
            format!("{:.2} s", total_secs)
        } else {
            let mins = (total_secs / 60.0).floor();
            let secs = total_secs % 60.0;
            format!("{} min {:.2} s", mins, secs)
        }
    }
}

//Function to analize and reproduce all the code
pub fn execute_file(file: &String,given_symbol:Option<&mut symbol_table::SymbolTable>,included_files: &mut HashSet<PathBuf>)->Result<bool,error::Error>{
    //Normalice the pathh
    let canonical_path = match fs::canonicalize(file) {
        Ok(path) => path,
        Err(error) => {
            eprintln!("\x1b[31m\nError reading file '{}': {}\x1b[0m", file, error);
            std::process::exit(1);
        }
    };

    //Checking if we have included before this file
    if !included_files.insert(canonical_path) {
        eprintln!("\x1b[33mWarning: File '{}' has already been included, will not be included again.\x1b[0m",file);
        return Ok(true);
    }
    
    //Getting the code 
    let code=match fs::read_to_string(file){
        Ok(text)=>text,
        Err(error) => {
            eprintln!("\x1b[31m\nError reading file: {}\x1b[0m", error);
        std::process::exit(1);
        }
    };
    //Turning the code into tokens
    let tokens=match lexer::tokenize(code,Path::new(file).file_name().unwrap().to_string_lossy().to_string()){
        Ok(list) => list,
        Err(err) => return Err(error::Error::Lexer { error: err }),
    };
    //Turning tokens into nodes
    let nodes=match parser::entry::parsing(tokens,Path::new(file).file_name().unwrap().to_string_lossy().to_string()){
        Ok(list) => list,
        Err(err) =>return Err(error::Error::Parser { error: err }),
    };
    //Executing the nodes
    match evaluator::entry::evaluation(nodes,Path::new(file).file_name().unwrap().to_string_lossy().to_string(),given_symbol,included_files){
        Ok(_) =>{}
        Err(problem) =>{
            match problem{
                error::Error::Lexer { error } => return Err(error::Error::Lexer { error: error }),
                error::Error::Parser { error } => return Err(error::Error::Parser { error: error }),
                error::Error::Evaluator { error } => return Err(error::Error::Evaluator { error: error }),
            } 
        }
    }
    Ok(true)
}