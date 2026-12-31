use crate::structures::{tokens,node,value_source,variable};
use crate::errors::parser_error;
use crate::parser::{comprobations,getters};

//Function to detect a pop or a copy instruction
pub fn is_pop_or_copy(token:&mut tokens::Token,tokens: &[tokens::Token],index: &mut usize,file:String)->Result<node::Node, parser_error::ParserError>{
    let instruction=token.kind.clone();
    let line=token.line;
    let kind:value_source::Identifier;
    //match to get the identifier
    match getters::get_identifier(token, tokens, index,file.clone()){
        Ok(ide) => kind=ide,
        Err(error) => return Err(error),
    }
    //Checking if the sentence is closed with a semicolon, the end of the sentence
    if !comprobations::check_if_is_token(tokens::TokenType::EOL,token, tokens, index){
         let error=parser_error::ParserError{
            kind: parser_error::ErrorType::SemiColonExpected ,
            line: token.line,
            file,
        };
        return Err(error);
    }
    //Case is pop instruction
    let kind = if instruction == tokens::TokenType::Pop {
        node::NodeType::Popnode { ide: Box::new(kind) }
    } else {
        node::NodeType::Copynode { ide: Box::new(kind) }
    };
    Ok(node::Node {kind,line,})
    
}

//Function to detect a push instruction
pub fn is_push(token:&mut tokens::Token,tokens: &[tokens::Token],index: &mut usize,file:String)->Result<node::Node, parser_error::ParserError>{
    let line=token.line;
    let node: node::NodeType;
    let final_node:node::Node;
    //Checking if there is an value to push
    if !comprobations::there_is_a_value(token, tokens, index){
        let error=parser_error::ParserError{
            kind: parser_error::ErrorType::ValueExcepted,
            line:token.line,
            file,
        };
        return Err(error);
    }
    //Match to know which value we have
    match getters::get_value_source(token, tokens, index,file.clone()){
        Ok(source) =>node=node::NodeType::Pushnode { value: Box::new(source) },
        Err(err) => return Err(err),
    }
    //Checking if the sentence is closed with a semicolon, the end of the sentence
    if !comprobations::check_if_is_token(tokens::TokenType::EOL,token, tokens, index){
         let error=parser_error::ParserError{
            kind: parser_error::ErrorType::SemiColonExpected ,
            line: token.line,
            file,
        };
        return Err(error);
    }
    final_node=node::Node { kind:node, line };
    Ok(final_node)
}

//Function for the read instruction
pub fn is_read_or_parse(token:&mut tokens::Token,tokens:&[tokens::Token],index: &mut usize,file:String)->Result<node::Node,parser_error::ParserError>{
    let format=token.kind.clone();
    let line=token.line;
    let node: node::Node;
    let mut kind:variable::VariableType=variable::VariableType::Any;
    //Checking if there is an type for the array
    if !comprobations::there_is_a_type(&mut kind, token, tokens, index){
        let error=parser_error::ParserError{
            kind: parser_error::ErrorType::TypeExpected,
            line: token.line,
            file,
        };
        return Err(error);
    }
    //Checking if the sentence is closed with a semicolon, the end of the sentence
    if !comprobations::check_if_is_token(tokens::TokenType::EOL,token, tokens, index){
         let error=parser_error::ParserError{
            kind: parser_error::ErrorType::SemiColonExpected ,
            line: token.line,
            file,
        };
        return Err(error);
    }
    *token = tokens[*index].clone();
    if format==tokens::TokenType::Parse{
        node=node::Node{
            kind:node::NodeType::ParseNode { format: kind },
            line
        };
        return Ok(node)
    }
    node=node::Node{
        kind:node::NodeType::ReadNode { format: kind },
        line
    };
    Ok(node)
}

//Function to detect increment or decrement instruction
pub fn is_increment_or_decrement(token: &mut tokens::Token,tokens: &[tokens::Token],index: &mut usize,file:String)->Result<node::Node,parser_error::ParserError>{
    let line=token.line;
    let node: node::Node;
    let kind;
    let increment=token.kind==tokens::TokenType::Increment;
    //Checking if there is a token
    if !comprobations::there_is_a_token(token, tokens, index){
        let error=parser_error::ParserError{
            kind: parser_error::ErrorType::SemiColonExpected,
            line:token.line,
            file,
        };
        return Err(error);
    } 
    //match to get the identifier
    kind= if token.kind==tokens::TokenType::EOL{
        None
    }else{
        *index-=1;
        let ide=getters::get_identifier(token, tokens, index,file.clone())?;
        //Checking if the sentence is closed with a semicolon, the end of the sentence
        if !comprobations::check_if_is_token(tokens::TokenType::EOL,token, tokens, index){
            let error=parser_error::ParserError{
                kind: parser_error::ErrorType::SemiColonExpected ,
                line: token.line,
                file,
            };
            return Err(error);
        }
        Some(ide)
    };
    if increment{
        node=node::Node{kind:node::NodeType::IncrementNode { ide: Box::new(kind) },line};
        return Ok(node);
    }
    else{
        node=node::Node{kind:node::NodeType::DecrementNode { ide: Box::new(kind) },line};
        return Ok(node);
    }

}