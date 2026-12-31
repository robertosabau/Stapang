use crate::structures::{node_data, value, value_source, variable};

#[derive(PartialEq,Clone,Debug)]
pub struct Node{
    pub kind: NodeType,
    pub line: u32,
}
#[derive(PartialEq,Clone,Debug)]
pub enum NodeType{
    VoidNode, //Node for the case their is not else instruction in the if node
    Popnode {ide:Box<value_source::Identifier>}, //Node for Pop instruction
    Copynode {ide:Box<value_source::Identifier>}, //Node for copy instruction
    Pushnode {value:Box<value_source::ValueSource>}, //Node for push instruction
    PrintNode{ln:bool,newline:bool}, //Node for print instruction
    IfNode{data:Box<node_data::IfData>}, //Node for if instruction
    WhileNode{instructions:Box<Vec<Node>>}, //Node for while instruction
    VarNode {data: Box<node_data::VarData>}, //Node for var instruction
    ArrNode {data: Box<node_data::ArrData>},//Node for arr instruction
    ReadNode {format:variable::VariableType}, //Node for read instruction
    ParseNode {format:variable::VariableType}, //Node for parse instruction
    FunctionNode{data:Box<node_data::FunctionData>},
    ReturnNode{value:Box<value::ReturnValue>}, //Node for return instruction
    DoNode{data: Box<node_data::DoData>}, //Node for do instruction
    IncrementNode{ide:Box<Option<value_source::Identifier>>}, //Node for instruction increment
    DecrementNode{ide:Box<Option<value_source::Identifier>>}, //Node for instruction decrement
    LenNode{ide:Box<str>},//Node for distance node
    IncludeNode{file:Box<str>},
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