#[derive(Debug, Clone, PartialEq)]
pub struct Program {
    pub items: Vec<Item>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Item {
    Import(Import),
    Function(Function),
    Class(Class),
    Protocol(Protocol),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Import {
    pub path: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Function {
    pub name: String,
    pub params: Vec<Param>,
    pub return_type: Option<TypeRef>,
    pub body: Block,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Class {
    pub name: String,
    pub conforms_to: Vec<String>,
    pub members: Vec<ClassMember>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Protocol {
    pub name: String,
    pub requirements: Vec<ProtocolRequirement>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ProtocolRequirement {
    Message(MethodSelector),
}

#[derive(Debug, Clone, PartialEq)]
pub enum ClassMember {
    Field(Field),
    Init(Init),
    Message(MessageMethod),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Field {
    pub name: String,
    pub ty: TypeRef,
    pub default: Option<Expr>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Init {
    pub params: Vec<Param>,
    pub body: Block,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MessageMethod {
    pub selector: MethodSelector,
    pub return_type: Option<TypeRef>,
    pub body: Block,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Param {
    pub external_label: Option<String>,
    pub name: String,
    pub ty: TypeRef,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TypeRef {
    pub name: String,
    pub args: Vec<TypeRef>,
    pub mutable_borrow: bool,
    pub immutable_borrow: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Block {
    pub statements: Vec<Stmt>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Stmt {
    Let {
        name: String,
        value: Expr,
    },
    TryLet {
        name: String,
        value: Expr,
    },
    Assign {
        target: Expr,
        value: Expr,
    },
    Return(Option<Expr>),
    Expr(Expr),
    If {
        condition: Expr,
        then_block: Block,
        else_block: Option<Block>,
    },
    While {
        condition: Expr,
        body: Block,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    Ident(String),
    Member {
        base: Box<Expr>,
        field: String,
    },
    String(String),
    Bool(bool),
    Number(i64),
    Call {
        callee: Box<Expr>,
        args: Vec<Expr>,
    },
    KeywordConstruct {
        callee: String,
        selector: Selector,
    },
    MessageSend {
        receiver: Box<Expr>,
        selector: Selector,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub struct Selector {
    pub pieces: Vec<SelectorPiece>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SelectorPiece {
    pub label: String,
    pub argument: Option<Expr>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MethodSelector {
    pub pieces: Vec<MethodSelectorPiece>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MethodSelectorPiece {
    pub label: String,
    pub parameter: Option<Param>,
}
