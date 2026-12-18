use std::env;
use std::fs;
use std::time::Duration;
use std::time::Instant;
use crate::lexer_error::LexerError;
use crate::parser_error::ParserError;
mod tokens;
mod lexer;
mod lexer_error;
mod node;
mod parser;
mod parser_error;
mod value;
mod variable;
mod evaluator;
mod evaluator_error;
mod array;
mod calculator;
mod value_source;
mod symbols;
mod parameter;
mod symbol_table;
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

    match fs::read_to_string(file_route) {
        Ok(code) => {
            let _tokens: Vec<tokens::Token>;
            match lexer::tokenize(code){
            Ok(tokens)=>{
                match parser::parsing(tokens){
                    Ok(_nodes)=>{
                        match evaluator::evaluation(_nodes){
                            Ok(_) =>{}
                            Err(problem) =>{ 
                                show_evaluator_error(problem);
                                std::process::exit(1);}
                            }
                    },
                    Err(problem)=>{
                        show_parser_error(problem);
                        std::process::exit(1);
                    }
                }
            },
            Err(problem)=>{
                show_lexer_error(problem);
                std::process::exit(1);
            }
        };}
        Err(error) => {
            eprintln!("\x1b[31m\nError reading file: {}\x1b[0m", error);
        std::process::exit(1);
        }
    }
    if let Some(start)=start_time{
        let duration=start.elapsed();
        eprintln!("\nExecution time: {}",format_duration(duration));
    }
}

fn show_lexer_error(error:LexerError){
    eprint!("\x1b[31m\n");
    match error.kind{
        lexer_error::ErrorType::UnclosedString=>{
            eprintln!("Syntax Error: Unterminated string in line {}",error.line);
        },
        lexer_error::ErrorType::InvalidCharacter{car}=>{
            eprintln!("Syntax Error: Invalid character '{}' found in line {}",car,error.line);
        }
        lexer_error::ErrorType::InvalidIndentifier{ide}=>{
            eprintln!("Syntax Error: Invalid identifier \"{}\" found in line {}",ide,error.line);
        }
        lexer_error::ErrorType::InvalidNumber{num} =>{
            eprintln!("Syntax Error: Invalid number \"{}\" found in line {}",num,error.line);
        }
    }
    eprint!("\x1b[0m");
}
fn show_parser_error(error:ParserError){
    eprint!("\x1b[31m\n");
    match error.kind{
        parser_error::ErrorType::KeyWorldExpected=>{
            eprintln!("Syntax Error: Keyword expected in line {}",error.line);
        }
        parser_error::ErrorType::ValueExcepted=>{
            eprintln!("Syntax Error: Value expected in line {}",error.line);
        }
        parser_error::ErrorType::SemiColonExpected=>{
            eprintln!("Syntax Error: ';' expected in line {}",error.line);
        }
        parser_error::ErrorType::OpenBracketExpected=>{
            eprintln!("Syntax Error: '[' expected in line {}",error.line);
        }
        parser_error::ErrorType::CloseBrakectExpected=>{
            eprintln!("Syntax Error: ']' expected in line {}",error.line);
        }
        parser_error::ErrorType::NumberExpected=>{
            eprintln!("Syntax Error: An unsigned number expected in line {}",error.line);
        }
        parser_error::ErrorType::OpenCurvyBrackedExpected=>{
            eprintln!("Syntax Error: '{{' expected in line {}",error.line);
        }
        parser_error::ErrorType::CloseCurvyBrackedExpected=>{
            eprintln!("Syntax Error: '}}' expected in line {}",error.line);
        }
        parser_error::ErrorType::ColonExpected=>{
            eprintln!("Syntax Error: ':' expected in line {}",error.line);
        }
        parser_error::ErrorType::TypeExpected=>{
            eprintln!("Syntax Error: Type expected in line {}",error.line);
        }
        parser_error::ErrorType::IdentifierExpected =>{
            eprintln!("Syntax Error: Identifier expected in line {}",error.line);
        }
        parser_error::ErrorType::OpenParenthesisExpected => {
            eprintln!("Syntax Error: '(' expected in line {}",error.line);
        }
        parser_error::ErrorType::CloseParenthesisExpected => {
            eprintln!("Syntax Error: ')' expected in line {}",error.line);
        }
        parser_error::ErrorType::CommaExpected => {
            eprintln!("Syntax Error: ',' expected in line {}",error.line);
        }
        parser_error::ErrorType::StructureExpected => {
            eprintln!("Syntax Error: data structure expected in line {}",error.line);
        }
        parser_error::ErrorType::StringExpected => {
            eprintln!("Syntax Error: string expected in line {}",error.line);
        }
    }
    eprint!("\x1b[0m");
}
fn show_evaluator_error(error:evaluator_error::EvaluatorError){
    eprint!("\x1b[31m\n");
    match error.kind {
        evaluator_error::ErrorType::BooleanExpected=>{
            eprintln!("Runtime Error: Boolean value expected at the top of the stack in line {}",error.line);
        }
        evaluator_error::ErrorType::StackEmpty{expected,found} =>{
            if expected==1{
                eprintln!("Runtime Error: Expected {} value in the stack but found only {} in line {}",expected,found,error.line)
            }
            else{
                eprintln!("Runtime Error: Expected {} values in the stack but found only {} in line {}",expected,found,error.line)
            }
        }
        evaluator_error::ErrorType::VariableNotDefined { name } =>{
            eprintln!("Runtime Error: Variable '{}' is not defined in line {}",name,error.line)
        }
        evaluator_error::ErrorType::ArrayNotDefined { name } =>{ 
            eprintln!("Runtime Error: Array '{}' is not defined in line {}",name,error.line)
        }
        evaluator_error::ErrorType::InternarError =>{
            eprintln!("Internal Error: An unexpected error occurred inside the interpreter.")
        }
        evaluator_error::ErrorType::OutOfBound =>{
            eprintln!("Runtime Error: Attempted to access an array position out of bounds in line {}",error.line)
        }
        evaluator_error::ErrorType::InvalidType =>{
            eprintln!("Runtime Error: Invalid type used in line {}",error.line)
        }
        evaluator_error::ErrorType::DivisionByZero => {
            eprintln!("Runtime Error: Division by zero in line {}",error.line)
        }
        evaluator_error::ErrorType::ReadError => {
            eprintln!("Runtime Error: Unable to read from standard input in line {}",error.line)
        }
        evaluator_error::ErrorType::ConversionError{value,format} => {
            eprintln!("Runtime Error: Failed to convert \"{}\" into {} in line {}",value,format,error.line)
        }
        evaluator_error::ErrorType::InvalidValue => {
            eprintln!("Runtime Error: Attempted to assign an incompatible value to a variable or array position in line {}",error.line)
        }
        evaluator_error::ErrorType::VariableNotInicializated { name } =>{
            eprintln!("Runtime Error: Variable '{}' is not initialized in line {}",name,error.line)
        }
        evaluator_error::ErrorType::ArrayNotInicializated { name,position } =>{
            eprintln!("Runtime Error: Position {} in array '{}' is not initialized in line {}",position,name,error.line)
        }
        evaluator_error::ErrorType::SymbolRedefined { name } =>{
            eprintln!("Runtime Error: Tried to redefine symbol {} in line {}",name,error.line)
        }
        evaluator_error::ErrorType::AritmeticOverflow { operator, num1, num2 } => {
            eprintln!("Runtime Error: Arithmetic overflow in line {} while evaluating {} {} {}",error.line,num1,operator,num2)
        }
        evaluator_error::ErrorType::MemoryAllocationFailed { byte } =>{
            eprintln!("Runtime Error: Failed to allocate {} bytes in line {}",byte,error.line)
        }
        evaluator_error::ErrorType::SymbolNotDefined{name } => {
            eprintln!("Runtime Error: {} not defined in line {}",name,error.line)
        }
        evaluator_error::ErrorType::InvalidArgument => {
            eprintln!("Runtime Error: Invalid Argument in line {}",error.line)
        }
        evaluator_error::ErrorType::InvalidReturnValue => {
            eprintln!("Runtime Error: Invalid return value in line {}",error.line)
        }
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