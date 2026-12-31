use crate::structures::{tokens,variable};


//Function to check if there is the token we want
pub fn check_if_is_token(kind:tokens::TokenType,token:&mut tokens::Token,tokens:&[tokens::Token],index: &mut usize,node_tokens:&mut Vec<tokens::Token>)->bool{
    return there_is_a_token(token, tokens, index, node_tokens)&&token.kind==kind;
}
//Function to check if there is another token after the actual
pub fn there_is_a_token(token:&mut tokens::Token,tokens:&[tokens::Token],index: &mut usize,node_tokens:&mut Vec<tokens::Token>)->bool{
    if *index+1<tokens.len(){
        *index+=1;
        node_tokens.push(tokens[*index].clone());
        *token = tokens[*index].clone();
        return true;
    }else{
        return false;
    }
}
//Function to check if there is a type of data
pub fn there_is_a_type(kind:&mut variable::VariableType,token:&mut tokens::Token,tokens:&[tokens::Token],index: &mut usize,node_tokens:&mut Vec<tokens::Token>)->bool{
    if !there_is_a_token(token, tokens, index,node_tokens){
        return false;
    }
    //Checking if the tokens is a type of data
    match token.kind{
        tokens::TokenType::FloatType=>*kind=variable::VariableType::Float,
        tokens::TokenType::StrType=>*kind=variable::VariableType::Text,
        tokens::TokenType::BoolType=>*kind=variable::VariableType::Boolean,
        tokens::TokenType::AnyType=>*kind=variable::VariableType::Any,
        tokens::TokenType::IntType=>*kind=variable::VariableType::Int,
        tokens::TokenType::UIntType=>*kind=variable::VariableType::UInt,
        _=>{
            return false;
        }
    }
    true
}

//Function to check if there is an value to push
pub fn there_is_a_value(token:&mut tokens::Token,tokens:&[tokens::Token],index: &mut usize,node_tokens:&mut Vec<tokens::Token>)->bool{
    if !there_is_a_token(token, tokens, index,node_tokens){
        return false;
    }
    //Checking if the tokens is a value can you get
    match token.kind{
        tokens::TokenType::Num{..}|tokens::TokenType::Ide{..}|tokens::TokenType::True|tokens::TokenType::False|tokens::TokenType::Str{..}=>return true,
        _=>return false,
    }
}