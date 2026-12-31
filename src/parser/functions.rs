use crate::structures::{node,tokens,functions,parameter,variable,value,value_source};
use crate::errors::parser_error;
use crate::parser::{comprobations,getters};

//Function to detect function instruction
pub fn is_function(token: &mut tokens::Token,tokens: &[tokens::Token],index: &mut usize,file:&String)->Result<node::Node,parser_error::ParserError>{
    let mut node_tokens:Vec<tokens::Token>=Vec::new();
    let node: node::Node;
    let nodes:Vec<node::Node>;
    let name:String;
    let kind:functions::FunctionReturnType;
    let mut parameters:Vec<parameter::Parameter>=Vec::new();
    //Checking if there is a token
    if !comprobations::there_is_a_token(token, tokens, index, &mut node_tokens){
        let error=parser_error::ParserError{
            kind: parser_error::ErrorType::IdentifierExpected ,
            line: token.line,
            file:file.clone(),
        };
        return Err(error);
    }
    //Checking type
    match token.kind{
        tokens::TokenType::Ide { ref value }=>name=value.to_string(),
        _=>{
            let error=parser_error::ParserError{
                kind: parser_error::ErrorType::IdentifierExpected ,
                line: token.line,
                file:file.clone(),
            };
            return Err(error);
        }
    }
    //Checking if there is a open parenthesis
    if !comprobations::check_if_is_token(tokens::TokenType::OPA, token, tokens, index, &mut node_tokens){
        let error=parser_error::ParserError{
            kind: parser_error::ErrorType::OpenParenthesisExpected ,
            line: token.line,
            file:file.clone(),
        };
        return Err(error);
    }
    if !comprobations::there_is_a_token(token, tokens, index, &mut node_tokens){
        let error=parser_error::ParserError{
            kind: parser_error::ErrorType::CloseParenthesisExpected,
            line: token.line,
            file:file.clone(),
        };
        return Err(error);
    }
    while token.kind!=tokens::TokenType::CPA{
        match getters::get_parameter(token,tokens,index,&mut node_tokens){
          Ok(parameter)=>parameters.push(parameter),
          Err(err) =>return Err(parser_error::ParserError{kind:err,line:token.line,file:file.clone()}),
        }
        //Checking if there is a token
        if !comprobations::there_is_a_token(token, tokens, index, &mut node_tokens){
            let error=parser_error::ParserError{
                kind: parser_error::ErrorType::CloseParenthesisExpected,
                line: token.line,
                file:file.clone(),
            };
            return Err(error);
        }
        match token.kind{
            tokens::TokenType::COM=>{
                //Checking if there is another token
                if !comprobations::there_is_a_token(token, tokens, index, &mut node_tokens){
                let error=parser_error::ParserError{
                    kind: parser_error::ErrorType::CloseParenthesisExpected,
                    line: token.line,
                    file:file.clone(),
                };
                return Err(error);
                }
            }
            tokens::TokenType::CPA=>continue,
            _=>{
                let error=parser_error::ParserError{
                    kind: parser_error::ErrorType::CommaExpected,
                    line: token.line,
                    file:file.clone(),
                };
                return Err(error);
            },
        }
    }
    //Checking if there is a open parenthesis
    if token.kind!=tokens::TokenType::CPA{
        let error=parser_error::ParserError{
            kind: parser_error::ErrorType::CloseParenthesisExpected ,
            line: token.line,
            file:file.clone(),
        };
        return Err(error);
    }
    //Checking if there is not a token
    if !comprobations::there_is_a_token(token, tokens, index, &mut node_tokens){
        let error=parser_error::ParserError{
            kind: parser_error::ErrorType::OpenCurvyBrackedExpected,
            line: token.line,
            file:file.clone(),
        };
        return Err(error);
    }
    match token.kind{
        tokens::TokenType::OCB=>{
            //Returning value is none
            kind=functions::FunctionReturnType::None;
        },
        tokens::TokenType::COL=>{
            let mut type_kind=variable::VariableType::Any;
            if !comprobations::there_is_a_type(&mut type_kind, token, tokens, index, &mut node_tokens){
                let error=parser_error::ParserError{
                    kind: parser_error::ErrorType::TypeExpected,
                    line: token.line,
                    file:file.clone(),
                };
                return Err(error);
            }
            match type_kind{
                variable::VariableType::Text => kind=functions::FunctionReturnType::String,
                variable::VariableType::Float => kind=functions::FunctionReturnType::Float,
                variable::VariableType::Boolean => kind=functions::FunctionReturnType::Bool,
                variable::VariableType::Int => kind=functions::FunctionReturnType::Int,
                variable::VariableType::UInt => kind=functions::FunctionReturnType::Uint,
                variable::VariableType::Any => kind=functions::FunctionReturnType::Any,
            }
            //Checking if their is an open curvy bracked to start the secuence of sentences of the while
            if !comprobations::check_if_is_token(tokens::TokenType::OCB,token, tokens, index, &mut node_tokens){
            let error=parser_error::ParserError{
                kind: parser_error::ErrorType::OpenCurvyBrackedExpected ,
                line: token.line,
                file:file.clone(),
            };
            return Err(error);
            }
        }
        _=> return Err(parser_error::ParserError{
            kind: parser_error::ErrorType::OpenCurvyBrackedExpected,
            line: token.line,
            file:file.clone(),})
    }
    nodes=match getters::get_block_code(token, tokens, index, &mut node_tokens,file){
        Ok(list) => list,
        Err(err) => return Err(err),
    };
    node_tokens.push(tokens[*index].clone());
    node=node::Node {
        kind: node::NodeType::FunctionNode { name, parameters, return_value: kind,actions:nodes }, 
        tokens: node_tokens
    };
    Ok(node)
}

//Function to detect a return instruction
pub fn is_return(token: &mut tokens::Token,tokens: &[tokens::Token],index: &mut usize,file:String)->Result<node::Node, parser_error::ParserError>{
    let mut node_tokens: Vec<tokens::Token> = Vec::new();
    let node: node::Node;
    //Checking if there is not a token
    if !comprobations::there_is_a_token(token, tokens, index, &mut node_tokens){
        let error=parser_error::ParserError{
            kind: parser_error::ErrorType::CloseBrakectExpected,
            line: token.line,
            file,
        };
        return Err(error);
    }
    match token.kind{
        tokens::TokenType::EOL=>{
            node=node::Node{kind:node::NodeType::ReturnNode { value: value::ReturnValue::None },tokens:node_tokens};
            return Ok(node);
        }
        tokens::TokenType::True =>{
            node=node::Node{kind:node::NodeType::ReturnNode { value: value::ReturnValue::Value { value: value_source::ValueSource::Literal(value::Value::set_as_true()) } },tokens:node_tokens.clone()}
        }
        tokens::TokenType::False =>{
            node=node::Node{kind:node::NodeType::ReturnNode { value: value::ReturnValue::Value { value: value_source::ValueSource::Literal(value::Value::set_as_false()) } },tokens:node_tokens.clone()}
        },
        tokens::TokenType::Num{ref num_kind}=>{
            match num_kind{
                tokens::NumberType::Uint(value) =>{ 
                    node=node::Node{kind:node::NodeType::ReturnNode { value: value::ReturnValue::Value{value: value_source::ValueSource::Literal(value::Value::set_as_uint(*value))}},tokens:node_tokens.clone()}
                }
                tokens::NumberType::Int(value) =>{
                    node=node::Node{kind:node::NodeType::ReturnNode { value: value::ReturnValue::Value{value: value_source::ValueSource::Literal(value::Value::set_as_int(*value))}},tokens:node_tokens.clone()}
                }
                tokens::NumberType::Float(value) =>{
                    node=node::Node{kind:node::NodeType::ReturnNode { value: value::ReturnValue::Value{value: value_source::ValueSource::Literal(value::Value::set_as_float(*value))}},tokens:node_tokens.clone()}
                }
            }
        }
        tokens::TokenType::Str{ref value}=>{
            node=node::Node{kind:node::NodeType::ReturnNode { value: value::ReturnValue::Value{value: value_source::ValueSource::Literal(value::Value::set_as_text(value.to_string().clone()))}},tokens:node_tokens.clone()}
        }
        tokens::TokenType::Ide{..}=>{
            *index-=1;
            //match to get the identifier
            match getters::get_identifier(token, tokens, index, &mut node_tokens,file.clone()){
                Ok(ide) =>node=node::Node{kind:node::NodeType::ReturnNode { value: value::ReturnValue::Value{value: value_source::ValueSource::Identifier(ide)}},tokens:node_tokens.clone()},

                Err(error) => return Err(error),
            }
        }
        _=> return Err(parser_error::ParserError{kind: parser_error::ErrorType::SemiColonExpected,line: token.line,file,}),
    }
    //Checking if there is the end of line
    if !comprobations::check_if_is_token(tokens::TokenType::EOL,token, tokens, index, &mut node_tokens){
        return Err(parser_error::ParserError{kind: parser_error::ErrorType::SemiColonExpected,line: token.line,file,});
    }
    Ok(node)
}

//Function to detect do instruction
pub fn is_do(token: &mut tokens::Token,tokens:&[tokens::Token],index: &mut usize,file:String)->Result<node::Node, parser_error::ParserError>{
    let mut node_tokens: Vec<tokens::Token> = Vec::new();
    let node: node::Node;
    let mut parameters:Vec<value_source::ValueSource>=Vec::new();
    let name;
    //Checking if there is a token
    if !comprobations::there_is_a_token(token, tokens, index, &mut node_tokens){
        let error=parser_error::ParserError{
            kind: parser_error::ErrorType::IdentifierExpected ,
            line: token.line,
            file:file.clone(),
        };
        return Err(error);
    }
    //Checking type
    match token.kind{
        tokens::TokenType::Ide { ref value }=>name=value.to_string(),
        _=>{
            let error=parser_error::ParserError{
                kind: parser_error::ErrorType::IdentifierExpected ,
                line: token.line,
                file:file.clone(),
            };
            return Err(error);
        }
    }
    let mut sublevels: Vec<String> = Vec::new();
    while comprobations::there_is_a_token(token, tokens, index, &mut node_tokens)&& token.kind == tokens::TokenType::DOT{
    if !comprobations::there_is_a_token(token, tokens, index, &mut node_tokens) {
        return Err(parser_error::ParserError {
            kind: parser_error::ErrorType::IdentifierExpected,
            line: token.line,
            file,
        });
    }
    //Checking type
    match token.kind{
        tokens::TokenType::Ide { ref value }=>sublevels.push(value.to_string()),
        _=>{
            let error=parser_error::ParserError{
                kind: parser_error::ErrorType::IdentifierExpected ,
                line: token.line,
                file:file.clone(),
            };
            return Err(error);
        }
    }
    }
    //Checking if there is a open parenthesis
    if token.kind != tokens::TokenType::OPA {
        let error=parser_error::ParserError{
            kind: parser_error::ErrorType::OpenParenthesisExpected ,
            line: token.line,
            file,
        };
        return Err(error);
    }
    if !comprobations::there_is_a_token(token, tokens, index, &mut node_tokens){
        let error=parser_error::ParserError{
            kind: parser_error::ErrorType::CloseParenthesisExpected,
            line: token.line,
            file,
        };
        return Err(error);
    }
    while token.kind!=tokens::TokenType::CPA{
        match getters::get_value_source(token,tokens,index,&mut node_tokens,file.clone()){
          Ok(parameter)=>parameters.push(parameter),
          Err(err) =>return Err(err),
        }
        //Checking if there is a token
        if !comprobations::there_is_a_token(token, tokens, index, &mut node_tokens){
            let error=parser_error::ParserError{
                kind: parser_error::ErrorType::CloseParenthesisExpected,
                line: token.line,
                file,
            };
            return Err(error);
        }
        match token.kind{
            tokens::TokenType::COM=>{
                //Checking if there is another token
                if !comprobations::there_is_a_token(token, tokens, index, &mut node_tokens){
                let error=parser_error::ParserError{
                    kind: parser_error::ErrorType::CloseParenthesisExpected,
                    line: token.line,
                    file,
                };
                return Err(error);
                }
            }
            tokens::TokenType::CPA=>continue,
            _=>{
                let error=parser_error::ParserError{
                    kind: parser_error::ErrorType::CommaExpected,
                    line: token.line,
                    file,
                };
                return Err(error);
            },
        }
    }
    //Checking if there is a open parenthesis
    if token.kind!=tokens::TokenType::CPA{
        let error=parser_error::ParserError{
            kind: parser_error::ErrorType::CloseParenthesisExpected ,
            line: token.line,
            file,
        };
        return Err(error);
    }
    //Checking if the sentence is closed with a semicolon, the end of the sentence
    if !comprobations::check_if_is_token(tokens::TokenType::EOL,token, tokens, index, &mut node_tokens){
         let error=parser_error::ParserError{
            kind: parser_error::ErrorType::SemiColonExpected ,
            line: token.line,
            file,
        };
        return Err(error);
    }
    node=node::Node{kind: node::NodeType::DoNode { name,sublevels, arguments: parameters },tokens:node_tokens};
    Ok(node)
}