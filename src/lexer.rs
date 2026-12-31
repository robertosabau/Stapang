use crate::structures::tokens;
use crate::errors::lexer_error;

pub fn tokenize(code: String,file:&str) -> Result<Vec<tokens::Token>, lexer_error::LexerError> {
    let mut token_list = Vec::new();
    let mut chars = code.chars().peekable();
    let mut line:u32 = 1;

    while let Some(&c) = chars.peek() {
        if c == '\n' {
            line += 1;
            chars.next();
            continue;
        }
        if c == ' ' || c == '\r' || c == '\t' {
            chars.next();
            continue;
        }
        if is_invalid_caracter(c) {
            return Err(lexer_error::LexerError {
                kind: lexer_error::ErrorType::InvalidCharacter { car: c },
                line,
                file: file.to_string(),
            });
        }
        if is_special_caracter(c, &mut token_list, line) {
            chars.next();
            continue;
        }
        if is_comentery(c) {
            while let Some(&ch) = chars.peek() {
                if ch == '\n' { break; }
                chars.next();
            }
            continue;
        }
        if c == '"' {
            let start_line = line;
            chars.next(); // consumir comilla de apertura
            let mut name = String::new();
            
            while let Some(&ch) = chars.peek() {
                if ch == '"' { break; }
                
                if ch == '\\' {
                    chars.next(); // consumir '\'
                    match chars.next() {
                        Some('n') => name.push('\n'),
                        Some('t') => name.push('\t'),
                        Some('"') => name.push('"'),
                        Some('\\') => name.push('\\'),
                        Some(other) => {
                            name.push('\\');
                            name.push(other);
                        }
                        None => {
                            return Err(lexer_error::LexerError {
                                kind: lexer_error::ErrorType::UnclosedString,
                                line: start_line,
                                file: file.to_string(),
                            });
                        }
                    }
                } else {
                    if ch == '\n' { line += 1; }
                    name.push(ch);
                    chars.next();
                }
            }
            
            // Verificar y consumir la comilla de cierre
            if chars.next() != Some('"') {
                return Err(lexer_error::LexerError {
                    kind: lexer_error::ErrorType::UnclosedString,
                    line: start_line,
                    file: file.to_string(),
                });
            }
            
            token_list.push(tokens::Token {
                kind: tokens::TokenType::Str { value: name.into_boxed_str() },
                line: start_line,
            });
            continue;
        }
        let mut name = String::new();
        while let Some(&ch) = chars.peek() {
            if is_delimiter(ch) { break; }
            name.push(ch);
            chars.next();
        }
        match is_number(&mut token_list, &name, line) {
            Ok(ok) => if ok { continue; },
            Err(err) => return Err(lexer_error::LexerError { kind: err, line, file: file.to_string() }),
        }
        if is_keyword(&mut token_list, &name, line) { continue; }
        if contains_invalid_caracter(&name) {
        return Err(lexer_error::LexerError {
            kind: lexer_error::ErrorType::InvalidIndentifier { ide: name },
            line,
            file: file.to_string(),
        });
        }
        token_list.push(tokens::Token {
            kind: tokens::TokenType::Ide { value: name.into_boxed_str() },
            line,
        });
    }
    Ok(token_list)
}
fn is_special_caracter(caracter: char,list: &mut Vec<tokens::Token>,_line: u32)->bool{
    let token_kind=match caracter{
        '('=>tokens::TokenType::OPA,
        ')'=>tokens::TokenType::CPA,
        '{'=>tokens::TokenType::OCB,
        '}'=>tokens::TokenType::CCB,
        '['=>tokens::TokenType::OBR,
        ']'=>tokens::TokenType::CBR,
        ';'=>tokens::TokenType::EOL,
        ':'=>tokens::TokenType::COL,
        ','=>tokens::TokenType::COM,
        '.'=>tokens::TokenType::DOT,
        '\u{037E}'=>tokens::TokenType::EOL, //Greek Question Mark
        '='=>tokens::TokenType::Asign,
        _=>return false,
    };
    let token = tokens::Token {
        kind: token_kind,
        line: _line,            
    };
    list.push(token);
    return true;
}
fn is_comentery(car: char)->bool{
    return car=='#';
}
fn is_number(list: &mut Vec<tokens::Token>,text: &str,_line: u32)->Result<bool,lexer_error::ErrorType>{
    //Checking if not starts with a number
    if !text.chars().next().is_some_and(|c| c.is_ascii_digit()|| c == '-'){
        return Ok(false);
    }
    //Chechink if can be an usize
    if text.ends_with('u'){
        let number = &text[..text.len()-1];
        match number.parse::<usize>(){
            Ok(num)=>{
                let token=tokens::Token{
                    kind:tokens::TokenType::Num { num_kind: tokens::NumberType::Uint(num) },
                    line:_line,
                };
                list.push(token);
                return Ok(true);
            }
            Err(_) => return Err(lexer_error::ErrorType::InvalidNumber{num:text.to_string()}),
        }
    }
    //Checking if can be a float
    if text.contains('.'){
        match text.parse::<f64>(){
            Ok(number)=>{
                let token=tokens::Token{
                    kind:tokens::TokenType::Num { num_kind: tokens::NumberType::Float(number) },
                    line:_line,
                };
                list.push(token);
                return Ok(true);
            }
            Err(_) => return Err(lexer_error::ErrorType::InvalidNumber{num:text.to_string()}),
        }
    }
    match text.parse::<i64>(){
        Ok(number)=>{
            let token=tokens::Token{
                kind:tokens::TokenType::Num { num_kind: tokens::NumberType::Int(number) },
                line:_line,
            };
            list.push(token);
            return Ok(true);
        }
        Err(_) => return Err(lexer_error::ErrorType::InvalidNumber{num:text.to_string()}),
    }
}
fn is_keyword(list: &mut Vec<tokens::Token>,text: &str,_line: u32)->bool{
    let token_kind:tokens::TokenType;
    match text{
        "pop"=>token_kind=tokens::TokenType::Pop,
        "push"=>token_kind=tokens::TokenType::Push,
        "print"=>token_kind=tokens::TokenType::Print,
        "println"=>token_kind=tokens::TokenType::Println,
        "if"=>token_kind=tokens::TokenType::If,
        "else"=>token_kind=tokens::TokenType::Else,
        "while"=>token_kind=tokens::TokenType::While,
        "var"=>token_kind=tokens::TokenType::Var,
        "arr"=>token_kind=tokens::TokenType::Arr,
        "read"=>token_kind=tokens::TokenType::Read,
        "add"=>token_kind=tokens::TokenType::Add,
        "sub"=>token_kind=tokens::TokenType::Sub,
        "mult"=>token_kind=tokens::TokenType::Mult,
        "div"=>token_kind=tokens::TokenType::Div,
        "mod"=>token_kind=tokens::TokenType::Mod,
        "equal"=>token_kind=tokens::TokenType::Equ,
        "greater"=>token_kind=tokens::TokenType::Greater,
        "less"=>token_kind=tokens::TokenType::Less,
        "greaterEqual"=>token_kind=tokens::TokenType::GreaterEqu,
        "lessEqual"=>token_kind=tokens::TokenType::LessEqu,
        "and"=>token_kind=tokens::TokenType::And,
        "or"=>token_kind=tokens::TokenType::Or,
        "not"=>token_kind=tokens::TokenType::Not,
        "true"=>token_kind=tokens::TokenType::True,
        "false"=>token_kind=tokens::TokenType::False,
        "uint"=>token_kind=tokens::TokenType::UIntType,
        "int"=>token_kind=tokens::TokenType::IntType,
        "float"=>token_kind=tokens::TokenType::FloatType,
        "bool"=>token_kind=tokens::TokenType::BoolType,
        "str"=>token_kind=tokens::TokenType::StrType,
        "any"=>token_kind=tokens::TokenType::AnyType,
        "newline"=>token_kind=tokens::TokenType::NEL,
        "parse"=>token_kind=tokens::TokenType::Parse,
        "copy"=>token_kind=tokens::TokenType::Copy,
        "function"=>token_kind=tokens::TokenType::Function,
        "return"=>token_kind=tokens::TokenType::Return,
        "do"=>token_kind=tokens::TokenType::Do,
        "increment"=>token_kind=tokens::TokenType::Increment,
        "decrement"=>token_kind=tokens::TokenType::Decrement,
        "include"=>token_kind=tokens::TokenType::Include,
        "const"=>token_kind=tokens::TokenType::Const,
        _=> return false,
    }
    let token=tokens::Token{
        kind: token_kind,
        line: _line,
    };
    list.push(token);
    return true;
}
fn is_invalid_caracter(caracter: char)->bool{
    match caracter{
        c if c.is_alphanumeric()||is_comentery(c)||is_usefull_special_caracter(c)||c=='-'||c=='_'||c==';'||c=='=' => false,
        _=>true,
    }
}
fn is_usefull_special_caracter(caracter: char)->bool{
    return caracter=='('||caracter==')'||caracter=='{'
    ||caracter=='}'||caracter=='['||caracter==']'||caracter==';'
    ||caracter==' '||caracter=='\n'||caracter=='\r'
    ||caracter=='\t'||caracter=='\"'||caracter==':'||caracter==','||caracter=='.'
}
fn contains_invalid_caracter(ide: &str)->bool{
    for c in ide.chars(){
        if is_invalid_caracter(c){
            return true;
        }
    }
    false
}
fn is_delimiter(c: char) -> bool {
    c.is_whitespace()
        || matches!(c, '(' | ')' | '{' | '}' | '[' | ']' | ';' | ':' | '"' | '#'|','|';'|'='|'.')
}