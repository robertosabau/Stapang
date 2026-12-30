use crate::structures::{node,tokens};
use crate::errors::parser_error;
use crate::parser::{comprobations,getters};


//Function to detect a while instruction
pub fn is_while(token:&mut tokens::Token,tokens: &[tokens::Token],index: &mut usize,file:&String)->Result<node::Node, parser_error::ParserError>{
    let mut node_tokens:Vec<tokens::Token>=Vec::new();
    let node: node::Node;
    let nodes:Vec<node::Node>;
    //Checking if there is an token
    if !comprobations::there_is_a_token(token, tokens, index, &mut node_tokens){
        let error=parser_error::ParserError{
                kind: parser_error::ErrorType::OpenCurvyBrackedExpected,
                line: token.line,
                file:file.clone(),
            };
            return Err(error);
    }
    nodes=match getters::get_block_code(token, tokens, index, &mut node_tokens,file){
        Ok(list) => list,
        Err(err) => return Err(err),
    };
    node_tokens.push(tokens[*index].clone());
    node_tokens.push(tokens[*index].clone());
    node=node::Node {
        kind: node::NodeType::WhileNode { instructions: nodes }, 
        tokens: node_tokens
    };
    Ok(node)
}

//Function to detect a if instruction
pub fn is_if(token:&mut tokens::Token,tokens:&[tokens::Token],index: &mut usize,file:&String)->Result<node::Node,parser_error::ParserError>{
    let mut node_tokens:Vec<tokens::Token>=Vec::new();
    let node: node::Node;
    let nodes:Vec<node::Node>;
    //Checking if there is an token
    if !comprobations::there_is_a_token(token, tokens, index, &mut node_tokens){
        let error=parser_error::ParserError{
                kind: parser_error::ErrorType::OpenCurvyBrackedExpected,
                line: token.line,
                file:file.clone(),
            };
            return Err(error);
    }
    nodes=match getters::get_block_code(token, tokens, index, &mut node_tokens,file){
        Ok(list) => list,
        Err(err) => return Err(err),
    };
    node_tokens.push(tokens[*index].clone());
    let mut alternative_node:Vec<node::Node>=Vec::new();
    //Checking if there is an Else for the alternative path
    if *index + 1 < tokens.len()&& tokens[*index + 1].kind == tokens::TokenType::Else{
        //Added 1 to index to fix an error
        *index+=1;
        //Checking if there is a token
        if !comprobations::there_is_a_token(token, tokens, index, &mut node_tokens){
        let error=parser_error::ParserError{
                kind: parser_error::ErrorType::OpenCurvyBrackedExpected,
                line: token.line,
                file:file.clone(),
            };
            return Err(error);
        }
        alternative_node=match getters::get_block_code(token, tokens, index, &mut node_tokens,file){
            Ok(list) => list,
            Err(err) => return Err(err),
        };
    }
    else{
        alternative_node.push(node::Node{kind:node::NodeType::VoidNode,tokens:node_tokens.clone()})
    }
    node=node::Node {
        kind: node::NodeType::IfNode { instructions: nodes, else_instructions: alternative_node }, 
        tokens: node_tokens
    };
    Ok(node)
}