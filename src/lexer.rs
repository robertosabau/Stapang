use crate::structures::tokens;
use crate::errors::lexer_error;

pub fn tokenize(code: String,file:&String) -> Result<Vec<tokens::Token>, lexer_error::LexerError> {
    let mut token_list = Vec::new();
    let chars: Vec<char> = code.chars().collect();
    let mut index = 0;
    let mut line = 1;

    while index < chars.len() {
        let c = chars[index];
        if c == '\n' { line += 1; index += 1; continue; }
        if c == ' ' || c == '\r' || c == '\t' { index += 1; continue; }
        if is_invalid_caracter(c) {
            return Err(lexer_error::LexerError {
                kind: lexer_error::ErrorType::InvalidCharacter{car:c}, line ,file:file.clone()});
        }
        if is_special_caracter(c, &mut token_list, line) { index += 1; continue; }
        if is_comentery(c) {
            while index < chars.len() && chars[index] != '\n' { index += 1; }
            continue;
        }
        if c == '"' {
            let start_line = line;
            index += 1;
            let mut name = String::new();
            while index < chars.len() && chars[index] != '"' {
                if chars[index] == '\\' {
                    index += 1;

                    if index >= chars.len() {
                        return Err(lexer_error::LexerError {
                            kind: lexer_error::ErrorType::UnclosedString,
                            line: start_line,
                            file:file.clone(),
                        });
                    }

                    match chars[index] {
                        'n' => name.push('\n'),
                        't' => name.push('\t'),
                        '"' => name.push('"'),
                        '\\' => name.push('\\'),
                        other => {
                            name.push('\\');
                            name.push(other);
                        }
                    }
                    index+=1;
                }
                else{
                    if chars[index] == '\n' { line += 1; }
                    name.push(chars[index]);
                    index += 1;
                }
            }
            if index >= chars.len() {
                return Err(lexer_error::LexerError {
                    kind: lexer_error::ErrorType::UnclosedString, line: start_line,file:file.clone() });
            }
            index += 1; // cerrar comilla
            token_list.push(tokens::Token {
                kind: tokens::TokenType::Str, line: start_line, value: name });
            continue;
        }
        let mut name = String::new();
        while index < chars.len() && !is_delimiter(chars[index]) {
            name.push(chars[index]);
            index += 1;
        }
        match is_number(&mut token_list, &name, line) {
            Ok(ok) => if ok{continue;},
            Err(err) => return Err(lexer_error::LexerError{kind: err,line:line,file:file.clone()}),
        }
        if is_keyword(&mut token_list, &name, line) { continue; }
        if contains_invalid_caracter(&name) {
            return Err(lexer_error::LexerError {
                kind: lexer_error::ErrorType::InvalidIndentifier{ide: name}, line ,file:file.clone()});
        }
        token_list.push(tokens::Token {
            kind: tokens::TokenType::Ide, line, value: name });
    }
    Ok(token_list)
}
fn is_special_caracter(caracter: char,list: &mut Vec<tokens::Token>,_line: usize)->bool{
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
        value: String::from(""),
    };
    list.push(token);
    return true;
}
fn is_comentery(car: char)->bool{
    return car=='#';
}
fn is_number(list: &mut Vec<tokens::Token>,text: &String,_line: usize)->Result<bool,lexer_error::ErrorType>{
    //Checking if not starts with a number
    if !text.chars().next().is_some_and(|c| c.is_ascii_digit()|| c == '-'){
        return Ok(false);
    }
    //Chechink if can be an usize
    if text.ends_with('u'){
        let number = &text[..text.len()-1];
        match number.parse::<usize>(){
            Ok(_)=>{
                let token=tokens::Token{
                    kind:tokens::TokenType::Num { num_kind: tokens::NumberType::Uint },
                    line:_line,
                    value:number.to_string()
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
            Ok(_)=>{
                let token=tokens::Token{
                    kind:tokens::TokenType::Num { num_kind: tokens::NumberType::Float },
                    line:_line,
                    value:text.clone()
                };
                list.push(token);
                return Ok(true);
            }
            Err(_) => return Err(lexer_error::ErrorType::InvalidNumber{num:text.to_string()}),
        }
    }
    match text.parse::<i64>(){
        Ok(_)=>{
            let token=tokens::Token{
                kind:tokens::TokenType::Num { num_kind: tokens::NumberType::Int },
                line:_line,
                value:text.clone()
            };
            list.push(token);
            return Ok(true);
        }
        Err(_) => return Err(lexer_error::ErrorType::InvalidNumber{num:text.to_string()}),
    }
}
fn is_keyword(list: &mut Vec<tokens::Token>,text: &String,_line: usize)->bool{
    let token_kind:tokens::TokenType;
    match text.as_str(){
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
        value: text.clone(),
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
fn contains_invalid_caracter(ide: &String)->bool{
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