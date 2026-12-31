use crate::parser::comprobations::there_is_a_token;
use crate::structures::{tokens,node};
use crate::errors::parser_error;
use crate::parser::{stack_management,comprobations,control_flow,functions,declarations};

//Function to start the parser
pub fn parsing(tokens: Vec<tokens::Token>,file:&String)->Result<Vec<node::Node>, parser_error::ParserError>{
    let mut node_list:Vec<node::Node>=Vec::new();
    let mut index=0;
    let mut token;
    while index<tokens.len(){
        token=tokens[index].clone();
        match generate_node(&mut token,&tokens,&mut index,file){
            Ok(node)=>{
                node_list.push(node);
            }
            Err(error)=>{
                return Err(error);
            }
        }
    }
    Ok(node_list)
}
//Function to generate a node for instructions
pub fn generate_node(mut token:&mut tokens::Token,tokens: &[tokens::Token],mut index: &mut usize,file:&String)->Result<node::Node, parser_error::ParserError>{
    let node=match token.kind{
            tokens::TokenType::Pop|tokens::TokenType::Copy=>stack_management::is_pop_or_copy(&mut token, &tokens, &mut index, file.clone())?,
            tokens::TokenType::Push=>stack_management::is_push(&mut token, &tokens, &mut index, file.clone())?,
            tokens::TokenType::Read|tokens::TokenType::Parse=>stack_management::is_read_or_parse(&mut token, &tokens, &mut index, file.clone())?,
            tokens::TokenType::Print | tokens::TokenType::Add | tokens::TokenType::Sub 
            | tokens::TokenType::Mult | tokens::TokenType::Div | tokens::TokenType::Equ 
            | tokens::TokenType::Greater | tokens::TokenType::Less | tokens::TokenType::GreaterEqu
            | tokens::TokenType::LessEqu | tokens::TokenType::Not | tokens::TokenType::And 
            | tokens::TokenType::Or| tokens::TokenType::Mod|tokens::TokenType::Println=>generic_comprobation(&token.kind.clone(), &mut token, &tokens, &mut index,file.clone())?,
            tokens::TokenType::If=>control_flow::is_if(&mut token,&tokens,&mut index,file)?,
            tokens::TokenType::While=>control_flow::is_while(&mut token,&tokens,&mut index,file)?,
            tokens::TokenType::Var|tokens::TokenType::Arr=>declarations::is_declated_instruction(&mut token,&tokens,&mut index,file.clone())?,
            tokens::TokenType::Function=>functions::is_function(&mut token,&tokens,&mut index,file)?,
            tokens::TokenType::Return=>functions::is_return(&mut token,&tokens,&mut index,file.clone())?,
            tokens::TokenType::Do=>functions::is_do(&mut token,&tokens,&mut index,file.clone())?,
            tokens::TokenType::Increment|tokens::TokenType::Decrement=>stack_management::is_increment_or_decrement(&mut token,&tokens,&mut index,file.clone())?,
            tokens::TokenType::Include=>is_include(&mut token,&tokens,&mut index,file.clone())?,
            _=>{
                let error=parser_error::ParserError{
                    kind: parser_error::ErrorType::KeyWorldExpected,
                    line: token.line,
                    file:file.clone(),
                };
                return Err(error);
            }
        };
    *index+=1;
    return Ok(node);
}

//Function for all the instruction without parameters
fn generic_comprobation(kind: &tokens::TokenType,token: &mut tokens::Token,tokens: &[tokens::Token],index: &mut usize,file:String) -> Result<node::Node, parser_error::ParserError> {
    let mut node_tokens: Vec<tokens::Token> = Vec::new();
    let node: node::Node;
    let node_kind;

    match *kind {
        tokens::TokenType::Print => {
            node_kind = node::NodeType::PrintNode { ln: false, newline: false };
        }
        tokens::TokenType::Println => {
            let mut nl = false;

            if *index + 1 < tokens.len() && tokens[*index + 1].kind == tokens::TokenType::NEL {
                *index += 1;
                node_tokens.push(tokens[*index].clone());
                nl = true;
            }

            node_kind = node::NodeType::PrintNode { ln: true, newline: nl };
        }
        tokens::TokenType::Add => node_kind = node::NodeType::AddNode,
        tokens::TokenType::Sub => node_kind = node::NodeType::SubNode,
        tokens::TokenType::Mult => node_kind = node::NodeType::MultNode,
        tokens::TokenType::Mod => node_kind = node::NodeType::ModNode,
        tokens::TokenType::Div => node_kind = node::NodeType::DivNode,
        tokens::TokenType::Equ => node_kind = node::NodeType::EquNode,
        tokens::TokenType::Greater => node_kind = node::NodeType::GreaterNode,
        tokens::TokenType::Less => node_kind = node::NodeType::LessNode,
        tokens::TokenType::GreaterEqu => node_kind = node::NodeType::GreaterEquNode,
        tokens::TokenType::LessEqu => node_kind = node::NodeType::LessEquNode,
        tokens::TokenType::Not => node_kind = node::NodeType::NotNode,
        tokens::TokenType::And => node_kind = node::NodeType::AndNode,
        tokens::TokenType::Or => node_kind = node::NodeType::OrNode,
        _ => {
            return Err(parser_error::ParserError {
                kind: parser_error::ErrorType::KeyWorldExpected,
                line: token.line,
                file,
            });
        }
    }

    if !comprobations::check_if_is_token(tokens::TokenType::EOL, token, tokens, index, &mut node_tokens) {
        return Err(parser_error::ParserError {
            kind: parser_error::ErrorType::SemiColonExpected,
            line: token.line,
            file,
        });
    }

    node_tokens.push(tokens[*index].clone());

    node = node::Node {
        kind: node_kind,
        tokens: node_tokens,
    };

    Ok(node)
}

//Function to detected include instruction
fn is_include(token: &mut tokens::Token,tokens: &[tokens::Token],index: &mut usize,actual_file:String)->Result<node::Node,parser_error::ParserError>{
    let mut node_tokens:Vec<tokens::Token>=Vec::new();
    let node: node::Node;
    let file;
    //Checking if there is a token
    if !there_is_a_token(token, tokens, index, &mut node_tokens){
        let error=parser_error::ParserError{
            kind: parser_error::ErrorType::StringExpected ,
            line: token.line,
            file:actual_file,
        };
        return Err(error);
    }
    match token.kind{
        tokens::TokenType::Str { ref value }=> file=value.to_string(),
        _=>{
            let error=parser_error::ParserError{
                kind: parser_error::ErrorType::StringExpected ,
                line: token.line,
                file:actual_file,
            };
            return Err(error);}
    }
    //Checking if the next token is a semicolon
    if !comprobations::check_if_is_token(tokens::TokenType::EOL, token, tokens, index, &mut node_tokens){
        let error=parser_error::ParserError{
            kind: parser_error::ErrorType::SemiColonExpected ,
            line: token.line,
            file:actual_file,
        };
        return Err(error);
    }
    node=node::Node{kind:node::NodeType::IncludeNode { file:file.to_string()},tokens:node_tokens};
    Ok(node)
}