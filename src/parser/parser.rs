fn is_increment_or_decrement(token: &mut tokens::Token,tokens: &[tokens::Token],index: &mut usize,file:String)->Result<node::Node,parser_error::ParserError>{
    let mut node_tokens:Vec<tokens::Token>=Vec::new();
    let node: node::Node;
    let kind;
    let increment=token.kind==tokens::TokenType::Increment;
    //Checking if there is a token
    if !there_is_a_token(token, tokens, index, &mut node_tokens){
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
        let ide=get_identifier(token, tokens, index, &mut node_tokens,file.clone())?;
        //Checking if the sentence is closed with a semicolon, the end of the sentence
        if !check_if_is_token(tokens::TokenType::EOL,token, tokens, index, &mut node_tokens){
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
        node=node::Node{kind:node::NodeType::IncrementNode { ide: kind },tokens:node_tokens};
        return Ok(node);
    }
    else{
        node=node::Node{kind:node::NodeType::DecrementNode { ide: kind },tokens:node_tokens};
        return Ok(node);
    }

}