use std::collections::HashSet;
use std::env;
use std::fs;
use std::time::{Duration, Instant};
use std::path::{Path, PathBuf}; 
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
    //Skipping the first argument, which is the name
    let mut args = env::args().skip(1);
    //Getting the first argument
    let first_argument = match args.next() {
        Some(arg) => arg,
        None => {
            eprintln!("Usage: {} <file> [-t | --time]", env!("CARGO_PKG_NAME").to_lowercase());
            return;
        }
    };
    //Getting second argument, if it exits
    let second_argument=args.next();

    //Checking if is a search of version of the interpreter
    if second_argument.is_none()&&(first_argument == "-v" || first_argument == "--version" || first_argument == "-V"){
        println!("{} v{}", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
        return;
    }
    //Checking if there is is wanted to show the time of execution
    let measure_time = second_argument.map(|arg| arg == "-t" || arg == "--time").unwrap_or(false);
    //starting timer, if is solicitated
    let start_time = if measure_time {
        Some(Instant::now())
    } else {
        None
    };
    //List of included files
    let mut included_files: HashSet<PathBuf> = HashSet::new();

    match execute_file(&first_argument,None,&mut included_files){
        Ok(_) => {},
        Err(err) => {
            eprintln!("\x1b[31m\n{}\x1b[0m", err);
            std::process::exit(1);
        }
    }
    if let Some(start)=start_time{
        let duration=start.elapsed();
        eprintln!("\nExecution time: {}",format_duration(duration));
    }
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
pub fn execute_file(file: &str,given_symbol:Option<&mut symbol_table::SymbolTable>,included_files: &mut HashSet<PathBuf>)->Result<bool,error::Error>{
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
    
    let file_name = Path::new(file).file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| file.to_string());

    //Getting the code 
    let code=match fs::read_to_string(file){
        Ok(text)=>text,
        Err(error) => {
            eprintln!("\x1b[31m\nError reading file: {}\x1b[0m", error);
        std::process::exit(1);
        }
    };
    //Turning the code into tokens
    let tokens=match lexer::tokenize(code,&file_name){
        Ok(list) => list,
        Err(err) => return Err(error::Error::Lexer { error: err }),
    };
    //Turning tokens into nodes
    let nodes=match parser::entry::parsing(tokens,&file_name){
        Ok(list) => list,
        Err(err) =>return Err(error::Error::Parser { error: err }),
    };
    //Executing the nodes
    evaluator::entry::evaluation(nodes,&file_name,given_symbol,included_files)?;
    Ok(true)
}