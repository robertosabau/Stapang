use crate::{structures::functions, node, structures::value, structures::value_source, structures::variable,structures::node_data};

//Function len
pub fn fuction_len(ide:&String)->functions::Function{
    let mut actions:Vec<node::Node>=Vec::new();
    //Declaration variable
    actions.push(node::Node{kind:node::NodeType::VarNode { data: Box::new(node_data::VarData{name: String::from("pos"), kind: variable::VariableType::UInt, asing_value: None,constant:false })},line:1});
    actions.push(node::Node{kind:node::NodeType::LenNode { ide:ide.clone() },line:2});
    //Pop value at the variable
    actions.push(node::Node{kind:node::NodeType::Popnode { ide: value_source::Identifier::Variable(String::from("pos").into_boxed_str()) },line:3});
    //Return the variable
    actions.push(node::Node{kind:node::NodeType::ReturnNode { value: Box::new(value::ReturnValue::Value { value: value_source::ValueSource::Identifier(value_source::Identifier::Variable(String::from("pos").into_boxed_str())) }) },line:4});
    //Return len
    functions::Function{ parameters: Vec::new(), actions: actions, return_value: functions::FunctionReturnType::Uint }
}

