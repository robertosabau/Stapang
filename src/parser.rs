use crate::parameter;
use crate::symbols;
use crate::tokens;
use crate::node;
use crate::parser_error;
use crate::value;
use crate::value_source;
use crate::variable;
//Funtion to start the parsing
pub fn parsing(tokens: Vec<tokens::Token>,file:String)->Result<Vec<node::Node>, parser_error::ParserError>{
    let mut node_list:Vec<node::Node>=Vec::new();
    let mut index=0;
    let mut token;
    while index<tokens.len(){
        token=tokens[index].clone();
        match generate_node(&mut token,&tokens,&mut index,file.clone()){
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
fn generate_node(mut token:&mut tokens::Token,tokens: &Vec<tokens::Token>,mut index: &mut usize,file:String)->Result<node::Node, parser_error::ParserError>{
    match token.kind{
            tokens::TokenType::Pop|tokens::TokenType::Copy=>{
                match is_pop_or_copy(&mut token,&tokens,&mut index,file.clone()){
                    Ok(node)=>{
                        *index+=1;
                        return Ok(node);
                    },
                    Err(error)=>{
                        return Err(error);
                    }
                }
            },
            tokens::TokenType::Push=>{
                match is_push(&mut token,&tokens,&mut index,file.clone()){
                    Ok(node)=>{
                        *index+=1;
                        return Ok(node);
                    },
                    Err(error)=>{
                        return Err(error);
                    }
                }
            },
            tokens::TokenType::Read|tokens::TokenType::Parse=>{
                match is_read_or_parse(token, tokens, &mut index,file.clone()){
                    Ok(node) =>{
                        *index+=1;
                        return Ok(node);},
                    Err(error) => return Err(error),
                }
            }
            tokens::TokenType::Print | tokens::TokenType::Add 
            | tokens::TokenType::Sub | tokens::TokenType::Mult | tokens::TokenType::Div
            | tokens::TokenType::Equ | tokens::TokenType::Greater | tokens::TokenType::Less
            | tokens::TokenType::GreaterEqu| tokens::TokenType::LessEqu | tokens::TokenType::Not
            | tokens::TokenType::And | tokens::TokenType::Or| tokens::TokenType::Mod|tokens::TokenType::Println=>{
                match generic_comprobation(&token.kind.clone(), &mut token, &tokens, &mut index,file.clone()){
                    Ok(node)=>{
                        *index+=1;
                        return Ok(node);
                    },
                    Err(error)=>{
                        return Err(error);
                    }
                }
            },
            tokens::TokenType::If=>{
                match is_if(&mut token,&tokens,&mut index,file.clone()){
                    Ok(node)=>{
                        *index+=1;
                        return Ok(node);
                    }
                    Err(error)=>{
                        return Err(error);
                    }
                }
            },
            tokens::TokenType::While=>{
                match is_while(&mut token,&tokens,&mut index,file.clone()){
                    Ok(node)=>{
                        *index+=1;
                        return Ok(node);
                    }
                    Err(error)=>{
                        return Err(error);
                    }
                }
            },
            tokens::TokenType::Var|tokens::TokenType::Arr=>{
                match is_declated_instruction(&mut token,&tokens,&mut index,file.clone()){
                    Ok(node)=>{
                        *index+=1;
                        return Ok(node);
                    },
                    Err(error)=>{
                        return Err(error);
                    }
                }
            },
            tokens::TokenType::Function=>{
                match is_function(token, tokens, index,file.clone()) {
                    Ok(node)=>{
                        *index+=1;
                        return Ok(node);
                    },
                    Err(error)=>{
                        return Err(error);
                    }
                }
            }
            tokens::TokenType::Return=>{
                match is_return(token, tokens, index,file.clone()){
                    Ok(node)=>{
                        *index+=1;
                        return Ok(node);
                    },
                    Err(error)=>{
                        return Err(error);
                    }
                }
            }
            tokens::TokenType::Do=>{
                match is_do(token, tokens, index,file.clone()){
                    Ok(node)=>{
                        *index+=1;
                        return Ok(node);
                    },
                    Err(error)=>{
                        return Err(error);
                    }
                }
            }
            tokens::TokenType::Increment|tokens::TokenType::Decrement=>{
                match is_increment_or_decrement(token, tokens, index,file.clone()){
                    Ok(node)=>{
                        *index+=1;
                        return Ok(node);
                    },
                    Err(error)=>{
                        return Err(error);
                    }
                }
            },
            tokens::TokenType::Include=>{
                match is_include(token, tokens, index,file.clone()){
                    Ok(node)=>{
                        *index+=1;
                        return Ok(node);
                    },
                    Err(error)=>{
                        return Err(error);
                    }
                }
            },
            _=>{
                let error=parser_error::ParserError{
                    kind: parser_error::ErrorType::KeyWorldExpected,
                    line: token.line,
                    file,
                };
                return Err(error);
            }
        };
}
//Function to detect an pop
fn is_pop_or_copy(token:&mut tokens::Token,tokens: &Vec<tokens::Token>,index: &mut usize,file:String)->Result<node::Node, parser_error::ParserError>{
    let instruction=token.kind.clone();
    let mut node_tokens:Vec<tokens::Token>=Vec::new();
    let node: node::Node;
    let kind:value_source::Identifier;
    //match to get the identifier
    match get_identifier(token, tokens, index, &mut node_tokens,file.clone()){
        Ok(ide) => kind=ide,
        Err(error) => return Err(error),
    }
    //Checking if the sentence is closed with a semicolon, the end of the sentence
    if !check_if_is_token(tokens::TokenType::EOL,token, tokens, index, &mut node_tokens){
         let error=parser_error::ParserError{
            kind: parser_error::ErrorType::SemiColonExpected ,
            line: token.line,
            file,
        };
        return Err(error);
    }
    //Case is pop instruction
    if instruction==tokens::TokenType::Pop{
        node_tokens.push(tokens[*index].clone());
        node=node::Node{
            kind: node::NodeType::Popnode{ide:kind},
            tokens: node_tokens,
        };
    return Ok(node);
    }
    node_tokens.push(tokens[*index].clone());
        node=node::Node{
            kind: node::NodeType::Copynode{ide:kind},
            tokens: node_tokens,
        };
    return Ok(node);
    
}
/*
pop name;
pop name[number];
*/
fn is_push(token:&mut tokens::Token,tokens: &Vec<tokens::Token>,index: &mut usize,file:String)->Result<node::Node, parser_error::ParserError>{
    let mut node_tokens:Vec<tokens::Token>=Vec::new();
    let node: node::NodeType;
    let final_node:node::Node;
    //Checking if there is an value to push
    if !there_is_a_value(token, tokens, index, &mut node_tokens){
        let error=parser_error::ParserError{
            kind: parser_error::ErrorType::ValueExcepted,
            line:token.line,
            file,
        };
        return Err(error);
    }
    //Match to know which value we have
    match get_value_source(token, tokens, index, &mut node_tokens,file.clone()){
        Ok(source) =>node=node::NodeType::Pushnode { value: source },
        Err(err) => return Err(err),
    }
    //Checking if the sentence is closed with a semicolon, the end of the sentence
    if !check_if_is_token(tokens::TokenType::EOL,token, tokens, index, &mut node_tokens){
         let error=parser_error::ParserError{
            kind: parser_error::ErrorType::SemiColonExpected ,
            line: token.line,
            file,
        };
        return Err(error);
    }
    final_node=node::Node { kind:node, tokens: node_tokens };
    Ok(final_node)
}
/*
push bool;
push name;
push name[number];
push number;
push String;
*/
//Function for all the instruction without parameters
fn generic_comprobation(kind: &tokens::TokenType,token: &mut tokens::Token,tokens: &Vec<tokens::Token>,index: &mut usize,file:String) -> Result<node::Node, parser_error::ParserError> {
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

    if !check_if_is_token(tokens::TokenType::EOL, token, tokens, index, &mut node_tokens) {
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
/*
keywold;
*/
fn is_while(token:&mut tokens::Token,tokens: &Vec<tokens::Token>,index: &mut usize,file:String)->Result<node::Node, parser_error::ParserError>{
    let mut node_tokens:Vec<tokens::Token>=Vec::new();
    let node: node::Node;
    let nodes:Vec<node::Node>;
    //Checking if there is an token
    if !there_is_a_token(token, tokens, index, &mut node_tokens){
        let error=parser_error::ParserError{
                kind: parser_error::ErrorType::OpenCurvyBrackedExpected,
                line: token.line,
                file,
            };
            return Err(error);
    }
    nodes=match get_block_code(token, tokens, index, &mut node_tokens,file.clone()){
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
/*
while{
    code
}
*/
fn is_if(token:&mut tokens::Token,tokens:&Vec<tokens::Token>,index: &mut usize,file:String)->Result<node::Node,parser_error::ParserError>{
    let mut node_tokens:Vec<tokens::Token>=Vec::new();
    let node: node::Node;
    let nodes:Vec<node::Node>;
    //Checking if there is an token
    if !there_is_a_token(token, tokens, index, &mut node_tokens){
        let error=parser_error::ParserError{
                kind: parser_error::ErrorType::OpenCurvyBrackedExpected,
                line: token.line,
                file,
            };
            return Err(error);
    }
    nodes=match get_block_code(token, tokens, index, &mut node_tokens,file.clone()){
        Ok(list) => list,
        Err(err) => return Err(err),
    };
    node_tokens.push(tokens[*index].clone());
    let mut alternative_node:Vec<node::Node>=Vec::new();
    //Checking if there is an Else for the alternative path
    if *index + 1 < tokens.len()&& tokens[*index + 1].kind == tokens::TokenType::Else{
        //Added 1 to index to fix an error
        *index+=1;
        alternative_node=match get_block_code(token, tokens, index, &mut node_tokens,file.clone()){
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
/*
if {
    code
}
[else {
    code
}]
*/

//Function to check if there is the token we want
fn check_if_is_token(kind:tokens::TokenType,token:&mut tokens::Token,tokens:&Vec<tokens::Token>,index: &mut usize,node_tokens:&mut Vec<tokens::Token>)->bool{
    return there_is_a_token(token, tokens, index, node_tokens)&&token.kind==kind;
}
//Function to check if there is another token after the actual
fn there_is_a_token(token:&mut tokens::Token,tokens:&Vec<tokens::Token>,index: &mut usize,node_tokens:&mut Vec<tokens::Token>)->bool{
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
fn there_is_a_type(kind:&mut variable::VariableType,token:&mut tokens::Token,tokens:&Vec<tokens::Token>,index: &mut usize,node_tokens:&mut Vec<tokens::Token>)->bool{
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
fn there_is_a_value(token:&mut tokens::Token,tokens:&Vec<tokens::Token>,index: &mut usize,node_tokens:&mut Vec<tokens::Token>)->bool{
    if !there_is_a_token(token, tokens, index,node_tokens){
        return false;
    }
    //Checking if the tokens is a value can you get
    match token.kind{
        tokens::TokenType::Num{..}|tokens::TokenType::Ide|tokens::TokenType::True|tokens::TokenType::False|tokens::TokenType::Str=>return true,
        _=>return false,
    }
}
//Function for the read instruction
fn is_read_or_parse(token:&mut tokens::Token,tokens:&Vec<tokens::Token>,index: &mut usize,file:String)->Result<node::Node,parser_error::ParserError>{
    let format=token.kind.clone();
    let mut node_tokens:Vec<tokens::Token>=Vec::new();
    let node: node::Node;
    let mut kind:variable::VariableType=variable::VariableType::Any;
    //Checking if there is an type for the array
    if !there_is_a_type(&mut kind, token, tokens, index, &mut node_tokens){
        let error=parser_error::ParserError{
            kind: parser_error::ErrorType::TypeExpected,
            line: token.line,
            file,
        };
        return Err(error);
    }
    //Checking if the sentence is closed with a semicolon, the end of the sentence
    if !check_if_is_token(tokens::TokenType::EOL,token, tokens, index, &mut node_tokens){
         let error=parser_error::ParserError{
            kind: parser_error::ErrorType::SemiColonExpected ,
            line: token.line,
            file,
        };
        return Err(error);
    }
    node_tokens.push(tokens[*index].clone());
    *token = tokens[*index].clone();
    if format==tokens::TokenType::Parse{
        node=node::Node{
            kind:node::NodeType::ParseNode { format: kind },
            tokens:node_tokens
        };
        return Ok(node)
    }
    node=node::Node{
        kind:node::NodeType::ReadNode { format: kind },
        tokens:node_tokens
    };
    Ok(node)
}
//Function to get a identifier
fn get_identifier(token:&mut tokens::Token,tokens: &Vec<tokens::Token>,index: &mut usize,mut node_tokens:&mut Vec<tokens::Token>,file:String)->Result<value_source::Identifier,parser_error::ParserError>{
    //Checking if is an identifier
    if !check_if_is_token(tokens::TokenType::Ide,token,tokens,index,&mut node_tokens){
        let error=parser_error::ParserError{
            kind: parser_error::ErrorType::IdentifierExpected,
            line: token.line,
            file,
        };
        return Err(error);
    }
    //Saving name for identifier
    let name=token.value.clone();
    //Checking if the 
    if check_if_is_token(tokens::TokenType::OBR,token, tokens, index, &mut node_tokens){
        let source;
        //Getting posiiton of array
        match get_position_array(token, tokens, index, &mut node_tokens,file.clone()){
            Ok(sour) =>source=sour,
            Err(error) => return Err(error),
        }
        //Checking if there is the closing bracked
        if !check_if_is_token(tokens::TokenType::CBR,token,tokens,index,&mut node_tokens){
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
fn get_position_array(token:&mut tokens::Token,tokens: &Vec<tokens::Token>,index: &mut usize,node_tokens:&mut Vec<tokens::Token>,file:String)->Result<Box<value_source::ValueSource>,parser_error::ParserError>{
    //Checking if there is a token
    if !there_is_a_token(token, tokens, index, node_tokens) {
        let error = parser_error::ParserError {
            kind: parser_error::ErrorType::NumberExpected,
            line: token.line,
            file,
        };
        return Err(error);
    }
    //Checking if is not a number
    if !matches!(token.kind,tokens::TokenType::Num {.. }){
        *index-=1;
        //Checking if is an identifiier
        match get_identifier(token, tokens, index, node_tokens,file.clone()){
            Ok(identifier) => return Ok(Box::new(value_source::ValueSource::Identifier(identifier))),
            Err(error) => return Err(error),
        }
    }
    //Checking if is a valid number 
    match token.value.parse::<usize>(){
        Ok(num) => return Ok(Box::new(value_source::ValueSource::Literal(value::Value::set_as_uint(num)))),
        Err(_) =>{
            let error=parser_error::ParserError{
                kind: parser_error::ErrorType::NumberExpected,
                line: token.line,
                file,
            };
            return Err(error);}
    }
}
fn is_function(token: &mut tokens::Token,tokens: &Vec<tokens::Token>,index: &mut usize,file:String)->Result<node::Node,parser_error::ParserError>{
    let mut node_tokens:Vec<tokens::Token>=Vec::new();
    let node: node::Node;
    let nodes:Vec<node::Node>;
    let name:String;
    let kind:symbols::FunctionReturnType;
    let mut parameters:Vec<parameter::Parameter>=Vec::new();
    //Checking if there is an identifier
    if !check_if_is_token(tokens::TokenType::Ide,token, tokens, index, &mut node_tokens){
        let error=parser_error::ParserError{
            kind: parser_error::ErrorType::IdentifierExpected ,
            line: token.line,
            file,
        };
        return Err(error);
    };
    name=token.value.clone();
    //Checking if there is a open parenthesis
    if !check_if_is_token(tokens::TokenType::OPA, token, tokens, index, &mut node_tokens){
        let error=parser_error::ParserError{
            kind: parser_error::ErrorType::OpenParenthesisExpected ,
            line: token.line,
            file,
        };
        return Err(error);
    }
    if !there_is_a_token(token, tokens, index, &mut node_tokens){
        let error=parser_error::ParserError{
            kind: parser_error::ErrorType::CloseParenthesisExpected,
            line: token.line,
            file,
        };
        return Err(error);
    }
    while token.kind!=tokens::TokenType::CPA{
        match get_parameter(token,tokens,index,&mut node_tokens){
          Ok(parameter)=>parameters.push(parameter),
          Err(err) =>return Err(parser_error::ParserError{kind:err,line:token.line,file}),
        }
        //Checking if there is a token
        if !there_is_a_token(token, tokens, index, &mut node_tokens){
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
                if !there_is_a_token(token, tokens, index, &mut node_tokens){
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
    //Checking if there is not a token
    if !there_is_a_token(token, tokens, index, &mut node_tokens){
        let error=parser_error::ParserError{
            kind: parser_error::ErrorType::OpenCurvyBrackedExpected,
            line: token.line,
            file,
        };
        return Err(error);
    }
    match token.kind{
        tokens::TokenType::OCB=>{
            //Returning value is none
            kind=symbols::FunctionReturnType::None;
        },
        tokens::TokenType::COL=>{
            let mut type_kind=variable::VariableType::Any;
            if !there_is_a_type(&mut type_kind, token, tokens, index, &mut node_tokens){
                let error=parser_error::ParserError{
                    kind: parser_error::ErrorType::TypeExpected,
                    line: token.line,
                    file,
                };
                return Err(error);
            }
            match type_kind{
                variable::VariableType::Text => kind=symbols::FunctionReturnType::String,
                variable::VariableType::Float => kind=symbols::FunctionReturnType::Float,
                variable::VariableType::Boolean => kind=symbols::FunctionReturnType::Bool,
                variable::VariableType::Int => kind=symbols::FunctionReturnType::Int,
                variable::VariableType::UInt => kind=symbols::FunctionReturnType::Uint,
                variable::VariableType::Any => kind=symbols::FunctionReturnType::Any,
            }
            //Checking if their is an open curvy bracked to start the secuence of sentences of the while
            if !check_if_is_token(tokens::TokenType::OCB,token, tokens, index, &mut node_tokens){
            let error=parser_error::ParserError{
                kind: parser_error::ErrorType::OpenCurvyBrackedExpected ,
                line: token.line,
                file,
            };
            return Err(error);
            }
        }
        _=> return Err(parser_error::ParserError{
            kind: parser_error::ErrorType::OpenCurvyBrackedExpected,
            line: token.line,
            file,})
    }
    nodes=match get_block_code(token, tokens, index, &mut node_tokens,file.clone()){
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
fn get_parameter(token: &mut tokens::Token,tokens: &Vec<tokens::Token>,index: &mut usize,mut node_tokens:&mut Vec<tokens::Token>)->Result<parameter::Parameter,parser_error::ErrorType>{
    let name:String;
    let mut kind=variable::VariableType::Any;
    //Checking which type of parameter is
    let style= match token.kind{
        tokens::TokenType::Var=>parameter::ParameterType::Variable,
        tokens::TokenType::Arr=>parameter::ParameterType::Array,
        _=> return Err(parser_error::ErrorType::StructureExpected),
    };
    //Checking if their is an identifier
    if !check_if_is_token(tokens::TokenType::Ide,token, tokens, index, &mut node_tokens){
        return Err(parser_error::ErrorType::IdentifierExpected);
    }
    name=token.value.clone();
    //Checking if there is an colon to enter the type of the variable
    if !check_if_is_token(tokens::TokenType::COL,token, tokens, index, &mut node_tokens){
        return Err(parser_error::ErrorType::ColonExpected);
    }
    //Checking if there is an type for the array
    if !there_is_a_type(&mut kind, token, tokens, index, &mut node_tokens){
        return Err(parser_error::ErrorType::TypeExpected);
    }
    Ok(parameter::Parameter::new(name,kind,style))
}
//Function to get a block of code, checking from 
fn get_block_code(token: &mut tokens::Token,tokens: &Vec<tokens::Token>,index: &mut usize,mut node_tokens:&mut Vec<tokens::Token>,file:String)->Result<Vec<node::Node>,parser_error::ParserError>{
    let mut nodes:Vec<node::Node>=Vec::new();
    //Checking if there is a open parenthesis
    if token.kind!=tokens::TokenType::OCB{
        let error=parser_error::ParserError{
            kind: parser_error::ErrorType::OpenCurvyBrackedExpected ,
            line: token.line,
            file,
        };
        return Err(error);
    }
    //Checking if there is not a token
    if !there_is_a_token(token, tokens, index, &mut node_tokens){
        let error=parser_error::ParserError{
            kind: parser_error::ErrorType::CloseBrakectExpected,
            line: token.line,
            file,
        };
        return Err(error);
    }
    //While for betting or the nodes inside the block of code
    while *index<tokens.len()&&token.kind!=tokens::TokenType::CCB{
        match generate_node(token, tokens, index,file.clone()){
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
        if !there_is_a_token(token, tokens, index, &mut node_tokens){
            let error=parser_error::ParserError{
                kind: parser_error::ErrorType::CloseCurvyBrackedExpected,
                line: token.line,
                file,
            };
            return Err(error);
        }
    }
    if token.kind!=tokens::TokenType::CCB{
        let error=parser_error::ParserError{
            kind: parser_error::ErrorType::CloseCurvyBrackedExpected,
            line: token.line,
            file,
        };
        return Err(error);
    }
    Ok(nodes)
}
//Function to get an instruction that is declarates something
fn is_declated_instruction(token: &mut tokens::Token,tokens: &Vec<tokens::Token>,index: &mut usize,file:String)->Result<node::Node, parser_error::ParserError>{
    let mut node_tokens:Vec<tokens::Token>=Vec::new();
    let node: node::Node;
    let mut potentional_error=None;
    let name:String;
    let mut num:Box<value_source::ValueSource>=Box::new(value_source::ValueSource::Literal(value::Value { kind: value::ValueType::UInt(0) }));
    let instruction=token.kind.clone();
    let mut kind=variable::VariableType::Any;
    //Checking if their is an identifier
    if !check_if_is_token(tokens::TokenType::Ide,token, tokens, index, &mut node_tokens){
        let error=parser_error::ParserError{
            kind: parser_error::ErrorType::IdentifierExpected ,
            line: token.line,
            file,
        };
        return Err(error);
    };
    name=token.value.clone();
    if instruction==tokens::TokenType::Arr{
        //Checking if their is an open bracket to set the number of position it will have the array
        if !check_if_is_token(tokens::TokenType::OBR,token, tokens, index, &mut node_tokens){
        let error=parser_error::ParserError{
            kind: parser_error::ErrorType::OpenBracketExpected ,
            line: token.line,
            file,
        };
        return Err(error);
        };
        //Checking if there is the number of the positions of the array
        potentional_error=match get_position_array(token, tokens, index, &mut node_tokens,file.clone()){
            Ok(pos) =>{
                num=pos;
                None
            },
            Err(error) =>{ 
                *index-=1;
                Some(error)
            },
        };
        //Checking if there is the closing bracked
        if !check_if_is_token(tokens::TokenType::CBR,token,tokens,index,&mut node_tokens){
            let error=parser_error::ParserError{
                kind: parser_error::ErrorType::CloseBrakectExpected,
                line: token.line,
                file,
            };
            return Err(error);
        }
    }
    //Checking if there is an colon to enter the type of the variable
    if !check_if_is_token(tokens::TokenType::COL,token, tokens, index, &mut node_tokens){
        let error=parser_error::ParserError{
            kind: parser_error::ErrorType::ColonExpected ,
            line: token.line,
            file,
        };
        return Err(error);
    }
    //Checking if there is an type for the array
    if !there_is_a_type(&mut kind, token, tokens, index, &mut node_tokens){
        let error=parser_error::ParserError{
            kind: parser_error::ErrorType::TypeExpected,
            line: token.line,
            file,
        };
        return Err(error);
    }
    //Checking if there is another token
    if !there_is_a_token(token, tokens, index, &mut node_tokens){
        let error=parser_error::ParserError{
            kind: parser_error::ErrorType::SemiColonExpected ,
            line: token.line,
            file,
        };
        return Err(error);
    }
    //Checking which token is
    match token.kind{
        //Case is end of line
        tokens::TokenType::EOL=>{
            match potentional_error{
                Some(error)=>return Err(error),
                None=>{},
            }
        },
        //Case is an equal
        tokens::TokenType::Asign=>{
            match instruction{
                tokens::TokenType::Var=>{
                    //Checking if there is an value to push
                    if !there_is_a_value(token, tokens, index, &mut node_tokens){
                        let error=parser_error::ParserError{
                            kind: parser_error::ErrorType::ValueExcepted,
                            line:token.line,
                            file,
                        };
                        return Err(error);
                    }
                    //Match to know which value we have
                    let source=match get_value_source(token, tokens, index, &mut node_tokens,file.clone()){
                        Ok(source) =>source,
                        Err(err) => return Err(err),
                    };
                    //Checking if the sentence is closed with a semicolon, the end of the sentence
                    if !check_if_is_token(tokens::TokenType::EOL,token, tokens, index, &mut node_tokens){
                        let error=parser_error::ParserError{
                            kind: parser_error::ErrorType::SemiColonExpected ,
                            line: token.line,
                            file,
                        };
                        return Err(error);
                    }
                    return Ok(node::Node{kind:node::NodeType::VarNode { name:name,kind:kind,asing_value:Some(source) },tokens:node_tokens});
                },
                tokens::TokenType::Arr=>{
                    let mut values=Vec::new();
                    //Checking if there is another token and this token is an open curvy bracket
                    if !check_if_is_token(tokens::TokenType::OCB, token, tokens, index, &mut node_tokens){
                        let error=parser_error::ParserError{
                            kind: parser_error::ErrorType::OpenCurvyBrackedExpected,
                            line: token.line,
                            file,
                        };
                        return Err(error);
                    }
                    //Checking if there is another token
                    if !there_is_a_token(token, tokens, index, &mut node_tokens){
                        let error=parser_error::ParserError{
                            kind: parser_error::ErrorType::CloseCurvyBrackedExpected,
                            line: token.line,
                            file,
                        };
                        return Err(error);
                    }
                    while token.kind!=tokens::TokenType::CCB{
                        match get_value_source(token,tokens,index,&mut node_tokens,file.clone()){
                            Ok(value)=>values.push(value),
                            Err(err) =>return Err(err),
                        }
                        //Checking if there is a token
                        if !there_is_a_token(token, tokens, index, &mut node_tokens){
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
                                if !there_is_a_token(token, tokens, index, &mut node_tokens){
                                let error=parser_error::ParserError{
                                    kind: parser_error::ErrorType::CloseCurvyBrackedExpected,
                                    line: token.line,
                                    file,
                                };
                                return Err(error);
                                }
                            }
                            tokens::TokenType::CCB=>continue,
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
                    //Checking if there is a close curvy bracket
                    if token.kind!=tokens::TokenType::CCB{
                        let error=parser_error::ParserError{
                            kind: parser_error::ErrorType::CloseCurvyBrackedExpected ,
                            line: token.line,
                            file,
                        };
                        return Err(error);
                    }
                    //Checking if the sentence is closed with a semicolon, the end of the sentence
                    if !check_if_is_token(tokens::TokenType::EOL,token, tokens, index, &mut node_tokens){
                        let error=parser_error::ParserError{
                            kind: parser_error::ErrorType::SemiColonExpected ,
                            line: token.line,
                            file,
                        };
                        return Err(error);
                    }
                    if let None=potentional_error{
                        return Ok(node::Node{kind:node::NodeType::ArrNode { name, positions: PositionsPair { declared_position: Some(num), asigned_position: Some(values.len()) }, kind, asign_value: Some(values) },tokens:node_tokens});
                    }
                    return Ok(node::Node{kind:node::NodeType::ArrNode { name, positions: PositionsPair { declared_position: None, asigned_position: Some(values.len()) }, kind, asign_value: Some(values) },tokens:node_tokens});
                },
                _=>{
                    let error=parser_error::ParserError{
                        kind: parser_error::ErrorType::KeyWorldExpected ,
                        line: token.line,
                        file,
                    };
                    return Err(error);
                }
            }

        }
        //Other token
        _=>return Err(parser_error::ParserError{
            kind: parser_error::ErrorType::SemiColonExpected ,
            line: token.line,
            file,
        }),
    }
    node_tokens.push(tokens[*index].clone());
    *token = tokens[*index].clone();
    node=match instruction{
        tokens::TokenType::Arr=>{
            node::Node{
            kind:node::NodeType::ArrNode { name:name, positions:PositionsPair { declared_position: Some(num), asigned_position: None },kind:kind,asign_value:None },
            tokens:node_tokens
        }
        },
        tokens::TokenType::Var=>{
        node::Node{
        kind:node::NodeType::VarNode { name:name,kind:kind,asing_value:None },
        tokens:node_tokens
            }
        },
        _=>{
            let error=parser_error::ParserError{
            kind: parser_error::ErrorType::KeyWorldExpected ,
            line: token.line,
            file,
            };
            return Err(error);
        }
    };
    Ok(node)
}
fn is_return(token: &mut tokens::Token,tokens: &Vec<tokens::Token>,index: &mut usize,file:String)->Result<node::Node, parser_error::ParserError>{
    let mut node_tokens: Vec<tokens::Token> = Vec::new();
    let node: node::Node;
    //Checking if there is not a token
    if !there_is_a_token(token, tokens, index, &mut node_tokens){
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
                tokens::NumberType::Uint =>{ 
                    node=node::Node{kind:node::NodeType::ReturnNode { value: value::ReturnValue::Value{value: value_source::ValueSource::Literal(value::Value::set_as_uint(token.value.clone().parse::<usize>().unwrap()))}},tokens:node_tokens.clone()}
                }
                tokens::NumberType::Int =>{
                    node=node::Node{kind:node::NodeType::ReturnNode { value: value::ReturnValue::Value{value: value_source::ValueSource::Literal(value::Value::set_as_int(token.value.clone().parse::<i64>().unwrap()))}},tokens:node_tokens.clone()}
                }
                tokens::NumberType::Float =>{
                    node=node::Node{kind:node::NodeType::ReturnNode { value: value::ReturnValue::Value{value: value_source::ValueSource::Literal(value::Value::set_as_float(token.value.clone().parse::<f64>().unwrap()))}},tokens:node_tokens.clone()}
                }
            }
        }
        tokens::TokenType::Str=>{
            node=node::Node{kind:node::NodeType::ReturnNode { value: value::ReturnValue::Value{value: value_source::ValueSource::Literal(value::Value::set_as_text(token.value.clone()))}},tokens:node_tokens.clone()}
        }
        tokens::TokenType::Ide=>{
            *index-=1;
            //match to get the identifier
            match get_identifier(token, tokens, index, &mut node_tokens,file.clone()){
                Ok(ide) =>node=node::Node{kind:node::NodeType::ReturnNode { value: value::ReturnValue::Value{value: value_source::ValueSource::Identifier(ide)}},tokens:node_tokens.clone()},

                Err(error) => return Err(error),
            }
        }
        _=> return Err(parser_error::ParserError{kind: parser_error::ErrorType::SemiColonExpected,line: token.line,file,}),
    }
    //Checking if there is the end of line
    if !check_if_is_token(tokens::TokenType::EOL,token, tokens, index, &mut node_tokens){
        return Err(parser_error::ParserError{kind: parser_error::ErrorType::SemiColonExpected,line: token.line,file,});
    }
    Ok(node)
}
//Function to detect do instruction
fn is_do(token: &mut tokens::Token,tokens:&Vec<tokens::Token>,index: &mut usize,file:String)->Result<node::Node, parser_error::ParserError>{
    let mut node_tokens: Vec<tokens::Token> = Vec::new();
    let node: node::Node;
    let mut parameters:Vec<value_source::ValueSource>=Vec::new();
    //Checking if there is an identifier
    if !check_if_is_token(tokens::TokenType::Ide,token, tokens, index, &mut node_tokens){
        let error=parser_error::ParserError{
            kind: parser_error::ErrorType::IdentifierExpected ,
            line: token.line,
            file,
        };
        return Err(error);
    };
    let name=token.value.clone();
    //Checking if there is a open parenthesis
    if !check_if_is_token(tokens::TokenType::OPA, token, tokens, index, &mut node_tokens){
        let error=parser_error::ParserError{
            kind: parser_error::ErrorType::OpenParenthesisExpected ,
            line: token.line,
            file,
        };
        return Err(error);
    }
    if !there_is_a_token(token, tokens, index, &mut node_tokens){
        let error=parser_error::ParserError{
            kind: parser_error::ErrorType::CloseParenthesisExpected,
            line: token.line,
            file,
        };
        return Err(error);
    }
    while token.kind!=tokens::TokenType::CPA{
        match get_value_source(token,tokens,index,&mut node_tokens,file.clone()){
          Ok(parameter)=>parameters.push(parameter),
          Err(err) =>return Err(err),
        }
        //Checking if there is a token
        if !there_is_a_token(token, tokens, index, &mut node_tokens){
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
                if !there_is_a_token(token, tokens, index, &mut node_tokens){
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
    if !check_if_is_token(tokens::TokenType::EOL,token, tokens, index, &mut node_tokens){
         let error=parser_error::ParserError{
            kind: parser_error::ErrorType::SemiColonExpected ,
            line: token.line,
            file,
        };
        return Err(error);
    }
    node=node::Node{kind: node::NodeType::DoNode { name, arguments: parameters },tokens:node_tokens};
    Ok(node)
}
//Function to get the value source
fn get_value_source(token: &mut tokens::Token,tokens: &Vec<tokens::Token>,index: &mut usize,mut node_tokens:&mut Vec<tokens::Token>,file:String)->Result<value_source::ValueSource,parser_error::ParserError>{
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
                tokens::NumberType::Uint => return Ok(value_source::ValueSource::Literal(value::Value::set_as_uint(token.value.clone().parse::<usize>().unwrap()))),
                tokens::NumberType::Int => return Ok(value_source::ValueSource::Literal(value::Value::set_as_int(token.value.clone().parse::<i64>().unwrap()))),
                tokens::NumberType::Float => return Ok(value_source::ValueSource::Literal(value::Value::set_as_float(token.value.clone().parse::<f64>().unwrap()))),
            }
        }
        tokens::TokenType::Str=>{
            return Ok(value_source::ValueSource::Literal(value::Value::set_as_text(token.value.clone())))
        }
        tokens::TokenType::Ide=>{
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

fn is_increment_or_decrement(token: &mut tokens::Token,tokens: &Vec<tokens::Token>,index: &mut usize,file:String)->Result<node::Node,parser_error::ParserError>{
    let instruction=token.kind.clone();
    let mut node_tokens:Vec<tokens::Token>=Vec::new();
    let node: node::Node;
    let kind:value_source::Identifier;
    //Checking if there is a token
    if !there_is_a_token(token, tokens, index, &mut node_tokens){
        let error=parser_error::ParserError{
            kind: parser_error::ErrorType::SemiColonExpected,
            line:token.line,
            file,
        };
        return Err(error);
    }
    if token.kind==tokens::TokenType::EOL{
        if instruction==tokens::TokenType::Increment{
            node=node::Node{kind:node::NodeType::IncrementNode { ide: None },tokens:node_tokens};
            return Ok(node);
        }
        else{
            node=node::Node{kind:node::NodeType::DecrementNode { ide: None },tokens:node_tokens};
            return Ok(node);
        }
    }
    //Reduce index to adjust
    *index-=1;
    //match to get the identifier
    match get_identifier(token, tokens, index, &mut node_tokens,file.clone()){
        Ok(ide) => kind=ide,
        Err(error) => return Err(error),
    }
    //Checking if the sentence is closed with a semicolon, the end of the sentence
    if !check_if_is_token(tokens::TokenType::EOL,token, tokens, index, &mut node_tokens){
         let error=parser_error::ParserError{
            kind: parser_error::ErrorType::SemiColonExpected ,
            line: token.line,
            file,
        };
        return Err(error);
    }
    if instruction==tokens::TokenType::Increment{
        node=node::Node{kind:node::NodeType::IncrementNode { ide: Some(kind) },tokens:node_tokens};
        return Ok(node);
    }
    else{
        node=node::Node{kind:node::NodeType::DecrementNode { ide: Some(kind) },tokens:node_tokens};
        return Ok(node);
    }

}

fn is_include(token: &mut tokens::Token,tokens: &Vec<tokens::Token>,index: &mut usize,actual_file:String)->Result<node::Node,parser_error::ParserError>{
    let mut node_tokens:Vec<tokens::Token>=Vec::new();
    let node: node::Node;
    let file;
    //Checking if the next is not a str
    if !check_if_is_token(tokens::TokenType::Str, token, tokens, index, &mut node_tokens){
        let error=parser_error::ParserError{
            kind: parser_error::ErrorType::StringExpected ,
            line: token.line,
            file:actual_file,
        };
        return Err(error);
    }
    file=token.value.clone();
    //Checking if the next token is a semicolon
    if !check_if_is_token(tokens::TokenType::EOL, token, tokens, index, &mut node_tokens){
        let error=parser_error::ParserError{
            kind: parser_error::ErrorType::SemiColonExpected ,
            line: token.line,
            file:actual_file,
        };
        return Err(error);
    }
    node=node::Node{kind:node::NodeType::IncludeNode { file },tokens:node_tokens};
    Ok(node)
}
#[derive(PartialEq,Clone,Debug)]
pub struct PositionsPair{
    pub declared_position:Option<Box<value_source::ValueSource>>,
    pub asigned_position:Option<usize>,
}