use crate::structures::{tokens,node,value_source,variable,position_pairs,value,node_data};
use crate::errors::parser_error;
use crate::parser::{comprobations,getters};

//Function to get an instruction that is declarates something
pub fn is_declated_instruction(token: &mut tokens::Token,tokens: &[tokens::Token],index: &mut usize,file:String)->Result<node::Node, parser_error::ParserError>{
    let line=token.line;
    let node: node::Node;
    let mut potentional_error=None;
    let name:String;
    let mut num:Box<value_source::ValueSource>=Box::new(value_source::ValueSource::Literal(value::Value { kind: value::ValueType::UInt(0) }));
    let instruction=token.kind.clone();
    let mut kind=variable::VariableType::Any;
    let mut constant=false;
    //Checking if there is an token
    if !comprobations::there_is_a_token(token, tokens, index){
        let error=parser_error::ParserError{
            kind: parser_error::ErrorType::SemiColonExpected ,
            line: token.line,
            file,
        };
        return Err(error);
    }
    //Looking token kind
    match token.kind{
        tokens::TokenType::Ide{ref value}=>name=value.to_string(),
        tokens::TokenType::Const=>{
            constant=true;
            //Checking if there is a token
            if !comprobations::there_is_a_token(token, tokens, index){
                let error=parser_error::ParserError{
                    kind: parser_error::ErrorType::IdentifierExpected ,
                    line: token.line,
                    file,
                };
                return Err(error);
            }
            match token.kind{
                tokens::TokenType::Ide { ref value }=>name=value.to_string(),
                _=>{
                    let error=parser_error::ParserError{
                        kind: parser_error::ErrorType::IdentifierExpected ,
                        line: token.line,
                        file,
                    };
                    return Err(error);
                }
            }
        },
        _=>{
            let error=parser_error::ParserError{
                kind: parser_error::ErrorType::IdentifierExpected ,
                line: token.line,
                file,
            };
            return Err(error);
        }
    }
    if instruction==tokens::TokenType::Arr{
        //Checking if their is an open bracket to set the number of position it will have the array
        if !comprobations::check_if_is_token(tokens::TokenType::OBR,token, tokens, index){
        let error=parser_error::ParserError{
            kind: parser_error::ErrorType::OpenBracketExpected ,
            line: token.line,
            file,
        };
        return Err(error);
        };
        //Checking if there is the number of the positions of the array
        potentional_error=match getters::get_position_array(token, tokens, index,file.clone()){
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
        if !comprobations::check_if_is_token(tokens::TokenType::CBR,token,tokens,index){
            let error=parser_error::ParserError{
                kind: parser_error::ErrorType::CloseBrakectExpected,
                line: token.line,
                file,
            };
            return Err(error);
        }
    }
    //Checking if there is an colon to enter the type of the variable
    if !comprobations::check_if_is_token(tokens::TokenType::COL,token, tokens, index){
        let error=parser_error::ParserError{
            kind: parser_error::ErrorType::ColonExpected ,
            line: token.line,
            file,
        };
        return Err(error);
    }
    //Checking if there is an type for the array
    if !comprobations::there_is_a_type(&mut kind, token, tokens, index){
        let error=parser_error::ParserError{
            kind: parser_error::ErrorType::TypeExpected,
            line: token.line,
            file,
        };
        return Err(error);
    }
    //Checking if there is another token
    if !comprobations::there_is_a_token(token, tokens, index){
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
                None=>{
                    if constant{
                        return Err(parser_error::ParserError{
                            kind: parser_error::ErrorType::AsignedValueExpected,
                            line:token.line,
                            file})
                    }
                },
            }
        },
        //Case is an equal
        tokens::TokenType::Asign=>{
            match instruction{
                tokens::TokenType::Var=>{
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
                    let source=match getters::get_value_source(token, tokens, index,file.clone()){
                        Ok(source) =>source,
                        Err(err) => return Err(err),
                    };
                    //Checking if the sentence is closed with a semicolon, the end of the sentence
                    if !comprobations::check_if_is_token(tokens::TokenType::EOL,token, tokens, index){
                        let error=parser_error::ParserError{
                            kind: parser_error::ErrorType::SemiColonExpected ,
                            line: token.line,
                            file,
                        };
                        return Err(error);
                    }
                    return Ok(node::Node{kind:node::NodeType::VarNode { data:Box::new(node_data::VarData{ name:name,kind:kind,asing_value:Some(source),constant })},line});
                },
                tokens::TokenType::Arr=>{
                    let mut values=Vec::new();
                    //Checking if there is another token and this token is an open curvy bracket
                    if !comprobations::check_if_is_token(tokens::TokenType::OCB, token, tokens, index){
                        let error=parser_error::ParserError{
                            kind: parser_error::ErrorType::OpenCurvyBrackedExpected,
                            line: token.line,
                            file,
                        };
                        return Err(error);
                    }
                    //Checking if there is another token
                    if !comprobations::there_is_a_token(token, tokens, index){
                        let error=parser_error::ParserError{
                            kind: parser_error::ErrorType::CloseCurvyBrackedExpected,
                            line: token.line,
                            file,
                        };
                        return Err(error);
                    }
                    while token.kind!=tokens::TokenType::CCB{
                        match getters::get_value_source(token,tokens,index,file.clone()){
                            Ok(value)=>values.push(value),
                            Err(err) =>return Err(err),
                        }
                        //Checking if there is a token
                        if !comprobations::there_is_a_token(token, tokens, index){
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
                                if !comprobations::there_is_a_token(token, tokens, index){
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
                    if !comprobations::check_if_is_token(tokens::TokenType::EOL,token, tokens, index){
                        let error=parser_error::ParserError{
                            kind: parser_error::ErrorType::SemiColonExpected ,
                            line: token.line,
                            file,
                        };
                        return Err(error);
                    }
                    if let None=potentional_error{
                        return Ok(node::Node{kind:node::NodeType::ArrNode {data:Box::new(node_data::ArrData{name,positions:position_pairs::PositionsPair{declared_position:Some(num),asigned_position:Some(values.len())},kind,asign_value:Some(values),constant})},line});
                    }
                    return Ok(node::Node{kind:node::NodeType::ArrNode {data:Box::new(node_data::ArrData{name,positions:position_pairs::PositionsPair{declared_position:None,asigned_position:Some(values.len())},kind,asign_value:Some(values),constant})},line});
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
    *token = tokens[*index].clone();
    node=match instruction{
        tokens::TokenType::Arr=>{
            node::Node{kind:node::NodeType::ArrNode {data:Box::new(node_data::ArrData{name,positions:position_pairs::PositionsPair{declared_position:Some(num),asigned_position:None},kind,asign_value:None,constant})},line}
        },
        tokens::TokenType::Var=>{
            node::Node{
                kind:node::NodeType::VarNode {data:Box::new(node_data::VarData{ name:name,kind:kind,asing_value:None,constant })},
                line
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