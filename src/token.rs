use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub enum TokenKind {
    Eof,
    Ident(String),
    Number(i64),
    Bool(bool),
    KwFn,
    KwLet,
    KwReturn,
    KwEnd,
    KwInt,
    KwBool,
    KwTrue,
    KwFalse,
    KwPrint,
    KwIf,
    KwElse,
    KwThen,
    LParen,
    RParen,
    Comma,
    Semi,
    Eq,
    EqEq,       // ==
    NotEq,      // !=
    Lt,         // <
    Le,         // <=
    Gt,         // >
    Ge,         // >=
    Plus,
    Minus,
    Mul,
    Div,
}

#[derive(Debug, Clone)]
pub struct Token {
    pub kind: TokenKind,
    pub line: usize,
    pub col: usize,
}

impl Token {
    pub fn new(kind: TokenKind, line: usize, col: usize) -> Self {
        Self { kind, line, col }
    }
}

impl fmt::Display for Token {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        use TokenKind::*;
        match &self.kind {
            Eof => write!(f, "EOF"),
            Ident(s) => write!(f, "Ident({}) at {}:{}", s, self.line, self.col),
            Number(n) => write!(f, "Number({}) at {}:{}", n, self.line, self.col),
            Bool(b) => write!(f, "Bool({}) at {}:{}", b, self.line, self.col),
            KwFn => write!(f, "fn"),
            KwLet => write!(f, "let"),
            KwReturn => write!(f, "return"),
            KwEnd => write!(f, "end"),
            KwInt => write!(f, "int"),
            KwBool => write!(f, "bool"),
            KwTrue => write!(f, "true"),
            KwFalse => write!(f, "false"),
            KwPrint => write!(f, "print"),
            KwIf => write!(f, "if"),
            KwElse => write!(f, "else"),
            KwThen => write!(f, "then"),
            LParen => write!(f, "("),
            RParen => write!(f, ")"),
            Comma => write!(f, ","),
            Semi => write!(f, ";"),
            Eq => write!(f, "="),
            EqEq => write!(f, "=="),
            NotEq => write!(f, "!="),
            Lt => write!(f, "<"),
            Le => write!(f, "<="),
            Gt => write!(f, ">"),
            Ge => write!(f, ">="),
            Plus => write!(f, "+"),
            Minus => write!(f, "-"),
            Mul => write!(f, "*"),
            Div => write!(f, "/"),
        }
    }
}