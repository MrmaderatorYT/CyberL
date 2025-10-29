use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub enum TokenKind {
    Eof,
    Ident(String),
    Number(i64),
    KwFn,
    KwLet,
    KwReturn,
    KwEnd,
    KwInt,
    KwPrint,
    LParen,
    RParen,
    Comma,
    Semi,
    Eq,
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
            KwFn => write!(f, "fn"),
            KwLet => write!(f, "let"),
            KwReturn => write!(f, "return"),
            KwEnd => write!(f, "end"),
            KwInt => write!(f, "int"),
            KwPrint => write!(f, "print"),
            LParen => write!(f, "("),
            RParen => write!(f, ")"),
            Comma => write!(f, ","),
            Semi => write!(f, ";"),
            Eq => write!(f, "="),
            Plus => write!(f, "+"),
            Minus => write!(f, "-"),
            Mul => write!(f, "*"),
            Div => write!(f, "/"),
        }
    }
}