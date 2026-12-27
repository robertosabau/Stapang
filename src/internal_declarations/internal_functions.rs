use crate::{structures::functions, node, structures::tokens, structures::value, structures::value_source, structures::variable};

//Function len
pub fn fuction_len(ide:&String,line:Vec<tokens::Token>)->functions::Function{
    let mut actions:Vec<node::Node>=Vec::new();
    //Declaration variable
    actions.push(node::Node{kind:node::NodeType::VarNode { name: String::from("pos"), kind: variable::VariableType::UInt, asing_value: None,constant:false },tokens:line.clone()});
    actions.push(node::Node{kind:node::NodeType::LenNode { ide:ide.clone() },tokens:line.clone()});
    //Pop value at the variable
    actions.push(node::Node{kind:node::NodeType::Popnode { ide: value_source::Identifier::Variable(String::from("pos")) },tokens:line.clone()});
    //Return the variable
    actions.push(node::Node{kind:node::NodeType::ReturnNode { value: value::ReturnValue::Value { value: value_source::ValueSource::Identifier(value_source::Identifier::Variable(String::from("pos"))) } },tokens:line.clone()});
    //Return len
    functions::Function{ parameters: Vec::new(), actions: actions, return_value: functions::FunctionReturnType::Uint }
}

