#[derive(Debug, Clone)]
pub enum Expr {
    Int(i64),
    Ident(String),
    BinOp{ op: char, lhs: Box<Expr>, rhs: Box<Expr> },
    Call{ name: String, args: Vec<Expr> },
}

#[derive(Debug, Clone)]
pub enum Stmt {
    Let{ name: String, ty: String, init: Expr },
    Return{ expr: Expr },
    ExprStmt{ expr: Expr },
}

#[derive(Debug, Clone)]
pub struct Function {
    pub name: String,
    pub params: Vec<(String, String)>, // (name, type)
    pub ret_type: String,
    pub body: Vec<Stmt>,
}

#[derive(Debug, Clone)]
pub struct Program {
    pub functions: Vec<Function>,
}