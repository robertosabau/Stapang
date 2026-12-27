use crate::structures::functions;
use crate::parser;
use crate::structures::tokens;
use crate::structures::value;
use crate::structures::value_source;
use crate::structures::variable;
use crate::structures::parameter;
use crate::node;

#[derive(PartialEq,Clone,Debug)]
pub struct Node{
    pub kind: NodeType,
    pub tokens: Vec<tokens::Token>,
}
#[derive(PartialEq,Clone,Debug)]
pub enum NodeType{
    VoidNode, //Node for the case their is not else instruction in the if node
    Popnode {ide:value_source::Identifier}, //Node for Pop instruction
    Copynode {ide:value_source::Identifier}, //Node for copy instruction
    Pushnode {value:value_source::ValueSource}, //Node for push instruction
    PrintNode{ln:bool,newline:bool}, //Node for print instruction
    IfNode{instructions:Vec<Node>,else_instructions:Vec<Node>}, //Node for if instruction
    WhileNode{instructions:Vec<Node>}, //Node for while instruction
    VarNode {name: String,kind:variable::VariableType,asing_value:Option<value_source::ValueSource>,constant:bool}, //Node for var instruction
    ArrNode {name: String,positions:parser::PositionsPair,kind:variable::VariableType,asign_value:Option<Vec<value_source::ValueSource>>,constant:bool},//Node for arr instruction
    ReadNode {format:variable::VariableType}, //Node for read instruction
    ParseNode {format:variable::VariableType}, //Node for parse instruction
    FunctionNode{name:String,parameters:Vec<parameter::Parameter>,actions:Vec<node::Node>,return_value:functions::FunctionReturnType},
    ReturnNode{value:value::ReturnValue}, //Node for return instruction
    DoNode{name: String,sublevels: Vec<String>,arguments: Vec<value_source::ValueSource>,}, //Node for do instruction
    IncrementNode{ide:Option<value_source::Identifier>}, //Node for instruction increment
    DecrementNode{ide:Option<value_source::Identifier>}, //Node for instruction decrement
    LenNode{ide:String},//Node for distance node
    IncludeNode{file:String},
    AddNode, //Node for add instruction
    SubNode, //Node for sub instruction
    MultNode, //Node for mult instruction
    DivNode, //Node for div instruction
    ModNode, //Node for mod instruction
    EquNode, //Node for equal instruction
    GreaterNode, //Node for bigger instruction
    LessNode, //Node for lower instruction
    GreaterEquNode, //Node for biggerEqual instruction
    LessEquNode, //Node for lowerEqual instruction
    NotNode, //Node for not instruction
    AndNode, //Node for and instruction
    OrNode, //Node for or instruction
}