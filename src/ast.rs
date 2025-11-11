#[derive(Debug, Clone)]
pub enum Expr {
    Int(i64),
    Bool(bool),
    Ident(String),
    BinOp{ op: String, lhs: Box<Expr>, rhs: Box<Expr> }, // op: "+", "-", "*", "/", "==", "!=", "<", "<=", ">", ">="
    Call{ name: String, args: Vec<Expr> },
}

#[derive(Debug, Clone)]
pub enum Stmt {
    Let{ name: String, ty: String, init: Expr },
    Return{ expr: Expr },
    ExprStmt{ expr: Expr },
    If{ cond: Expr, then_body: Vec<Stmt>, else_body: Option<Vec<Stmt>> },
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