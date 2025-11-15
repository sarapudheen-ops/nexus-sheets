use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum AstNode {
    Number(f64),
    String(String),
    Boolean(bool),
    UnaryOp { op: UnaryOperator, expr: Box<AstNode> },
    BinaryOp {
        op: BinaryOperator,
        left: Box<AstNode>,
        right: Box<AstNode>,
    },
    Function {
        name: String,
        args: Vec<AstNode>,
    },
    CellReference(CellReference),
    RangeReference(RangeReference),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum UnaryOperator {
    Plus,
    Minus,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum BinaryOperator {
    Add,
    Subtract,
    Multiply,
    Divide,
    Power,
    Concat,
    Equal,
    NotEqual,
    GreaterThan,
    GreaterThanOrEqual,
    LessThan,
    LessThanOrEqual,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CellReference {
    pub sheet: Option<String>,
    pub column: ColumnReference,
    pub row: RowReference,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RangeReference {
    pub sheet: Option<String>,
    pub start: CellReference,
    pub end: CellReference,
}

#[allow(dead_code)]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ColumnReference {
    Relative(u32),
    Absolute(u32),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum RowReference {
    Relative(u32),
    Absolute(u32),
}
