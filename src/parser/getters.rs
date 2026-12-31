use crate::structures::{tokens,value_source,value,parameter,variable,node};
use crate::errors::parser_error;
use crate::parser::{comprobations,entry};

//Function to get a identifier
pub fn get_identifier(token:&mut tokens::Token,tokens: &[tokens::Token],index: &mut usize,mut node_tokens:&mut Vec<tokens::Token>,file:String)->Result<value_source::Identifier,parser_error::ParserError>{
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
    //Checking if the 
    if comprobations::check_if_is_token(tokens::TokenType::OBR,token, tokens, index, &mut node_tokens){
        let source;
        //Getting posiiton of array
        match get_position_array(token, tokens, index, &mut node_tokens,file.clone()){
            Ok(sour) =>source=sour,
            Err(error) => return Err(error),
        }
        //Checking if there is the closing bracked
        if !comprobations::check_if_is_token(tokens::TokenType::CBR,token,tokens,index,&mut node_tokens){
            let error=parser_error::ParserError{
                kind: parser_error::ErrorType::CloseBrakectExpected,
                line: token.line,
                file,
            };
            return Err(error);
        }
        //Return identifier
        return Ok(value_source::Identifier::Array { name, position:source });
    }
    else {
        *index -= 1;
        return Ok(value_source::Identifier::Variable(name));
    }

}

//Function to get position in a array
pub fn get_position_array(token:&mut tokens::Token,tokens: &[tokens::Token],index: &mut usize,node_tokens:&mut Vec<tokens::Token>,file:String)->Result<Box<value_source::ValueSource>,parser_error::ParserError>{
    //Checking if there is a token
    if !comprobations::there_is_a_token(token, tokens, index, node_tokens) {
        let error = parser_error::ParserError {
            kind: parser_error::ErrorType::NumberExpected,
            line: token.line,
            file,
        };
        return Err(error);
    }
    //Checking if is a number
    if let tokens::TokenType::Num { num_kind } = token.kind{
        match num_kind{
            tokens::NumberType::Uint(number)=>return Ok(Box::new(value_source::ValueSource::Literal(value::Value::set_as_uint(number)))),
            tokens::NumberType::Int(number)=>{
                match usize::try_from(number){
                    Ok(num) => return Ok(Box::new(value_source::ValueSource::Literal(value::Value::set_as_uint(num)))),
                    Err(_) =>{
                        let error=parser_error::ParserError{
                        kind: parser_error::ErrorType::NumberExpected,
                        line: token.line,
                        file,
                    };
                    return Err(error);}
                }
            },
            tokens::NumberType::Float(_) => {
                let error=parser_error::ParserError{
                    kind: parser_error::ErrorType::NumberExpected,
                    line: token.line,
                    file,
                };
                return Err(error);
            },
        }
    } //The case is not a number
    else{
        *index-=1;
        //Checking if is an identifiier
        match get_identifier(token, tokens, index, node_tokens,file.clone()){
            Ok(identifier) => return Ok(Box::new(value_source::ValueSource::Identifier(identifier))),
            Err(error) => return Err(error),
        }
    }
}

//Function to get a parameter
pub fn get_parameter(token: &mut tokens::Token,tokens: &[tokens::Token],index: &mut usize,mut node_tokens:&mut Vec<tokens::Token>)->Result<parameter::Parameter,parser_error::ErrorType>{
    let name:String;
    let mut constant=false;
    let mut kind=variable::VariableType::Any;
    //Checking which type of parameter is
    let style= match token.kind{
        tokens::TokenType::Var=>parameter::ParameterType::Variable,
        tokens::TokenType::Arr=>parameter::ParameterType::Array,
        _=> return Err(parser_error::ErrorType::StructureExpected),
    };

    //Checking if there is an token
    if !comprobations::check_if_is_token(tokens::TokenType::OBR,token, tokens, index, &mut node_tokens){
        return Err(parser_error::ErrorType::IdentifierExpected);

    };
    //Looking token kind
    match token.kind{
        tokens::TokenType::Ide{ref value}=>name=value.to_string(),
        tokens::TokenType::Const=>{
            constant=true;
            //Checking if there is a token
            if !comprobations::there_is_a_token(token, tokens, index, &mut node_tokens){
                return Err(parser_error::ErrorType::IdentifierExpected);
            }
    //Checking type
    match token.kind{
        tokens::TokenType::Ide { ref value }=>name=value.to_string(),
        _=>return Err(parser_error::ErrorType::IdentifierExpected),
    }
        },
        _=>{
            return Err(parser_error::ErrorType::IdentifierExpected);

        }
    }
    //Checking if there is an colon to enter the type of the variable
    if !comprobations::check_if_is_token(tokens::TokenType::COL,token, tokens, index, &mut node_tokens){
        return Err(parser_error::ErrorType::ColonExpected);
    }
    //Checking if there is an type for the array
    if !comprobations::there_is_a_type(&mut kind, token, tokens, index, &mut node_tokens){
        return Err(parser_error::ErrorType::TypeExpected);
    }
    Ok(parameter::Parameter::new(name,kind,style,constant))
}

//Function to get a block of code, checking from 
pub fn get_block_code(token: &mut tokens::Token,tokens: &[tokens::Token],index: &mut usize,mut node_tokens:&mut Vec<tokens::Token>,file:&String)->Result<Vec<node::Node>,parser_error::ParserError>{
    let mut nodes:Vec<node::Node>=Vec::new();
    //Checking if there is a open parenthesis
    if token.kind!=tokens::TokenType::OCB{
        let error=parser_error::ParserError{
            kind: parser_error::ErrorType::OpenCurvyBrackedExpected ,
            line: token.line,
            file:file.clone(),
        };
        return Err(error);
    }
    //Checking if there is not a token
    if !comprobations::there_is_a_token(token, tokens, index, &mut node_tokens){
        let error=parser_error::ParserError{
            kind: parser_error::ErrorType::CloseBrakectExpected,
            line: token.line,
            file:file.clone(),
        };
        return Err(error);
    }
    //While for betting or the nodes inside the block of code
    while *index<tokens.len()&&token.kind!=tokens::TokenType::CCB{
        match entry::generate_node(token, tokens, index,file){
            Ok(list)=>{
                nodes.push(list);
            }
            Err(error)=>{
                return Err(error);
            }
        }
        //Reduce index to adjust the index
        *index-=1;
        //Checking if there is a token
        if !comprobations::there_is_a_token(token, tokens, index, &mut node_tokens){
            let error=parser_error::ParserError{
                kind: parser_error::ErrorType::CloseCurvyBrackedExpected,
                line: token.line,
                file:file.clone(),
            };
            return Err(error);
        }
    }
    if token.kind!=tokens::TokenType::CCB{
        let error=parser_error::ParserError{
            kind: parser_error::ErrorType::CloseCurvyBrackedExpected,
            line: token.line,
            file:file.clone(),
        };
        return Err(error);
    }
    Ok(nodes)
}


//Function to get the value source
pub fn get_value_source(token: &mut tokens::Token,tokens: &[tokens::Token],index: &mut usize,mut node_tokens:&mut Vec<tokens::Token>,file:String)->Result<value_source::ValueSource,parser_error::ParserError>{
    //Match to know which value we have
    match token.kind{
        tokens::TokenType::True =>{
            return Ok(value_source::ValueSource::Literal(value::Value::set_as_true()));
        }
        tokens::TokenType::False =>{
            return Ok(value_source::ValueSource::Literal(value::Value::set_as_false()));
        },
        tokens::TokenType::Num{ref num_kind}=>{
            match num_kind{
                tokens::NumberType::Uint(value) => return Ok(value_source::ValueSource::Literal(value::Value::set_as_uint(*value))),
                tokens::NumberType::Int(value) => return Ok(value_source::ValueSource::Literal(value::Value::set_as_int(*value))),
                tokens::NumberType::Float(value) => return Ok(value_source::ValueSource::Literal(value::Value::set_as_float(*value))),
            }
        }
        tokens::TokenType::Str{ref value}=>{
            return Ok(value_source::ValueSource::Literal(value::Value::set_as_text(value.to_string())))
        }
        tokens::TokenType::Ide{..}=>{
            *index-=1;
            //match to get the identifier
            match get_identifier(token, tokens, index, &mut node_tokens,file.clone()){
                Ok(ide) => return Ok(value_source::ValueSource::Identifier(ide)),
                Err(error) => return Err(error),
            }
        }
        _=>{
            let error=parser_error::ParserError{
            kind: parser_error::ErrorType::ValueExcepted,
            line:token.line,
            file,
        };
            return Err(error);
        }
    }
}