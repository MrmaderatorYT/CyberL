use crate::token::{Token, TokenKind};
use crate::errors::ParseError;

pub struct Lexer<'a> {
    src: &'a str,
    chars: Vec<char>,
    pos: usize,
    line: usize,
    col: usize,
    pub cur: Token,
}

impl<'a> Lexer<'a> {
    pub fn new(src: &'a str) -> Self {
        let mut lx = Self {
            src,
            chars: src.chars().collect(),
            pos: 0,
            line: 1,
            col: 1,
            cur: Token::new(TokenKind::Eof, 1, 1),
        };
        lx.cur = lx.next_token().unwrap_or_else(|e| {
            panic!("lexer init error: {:?}", e);
        });
        lx
    }

    fn peek(&self) -> Option<char> {
        self.chars.get(self.pos).cloned()
    }
    fn bump(&mut self) -> Option<char> {
        let c = self.peek();
        if c.is_some() {
            if c == Some('\n') { self.line += 1; self.col = 1; }
            else { self.col += 1; }
            self.pos += 1;
        }
        c
    }

    fn skip_whitespace_and_comments(&mut self) {
        loop {
            match self.peek() {
                Some(c) if c.is_whitespace() => { self.bump(); }
                Some('/') => {
                    if let Some(next) = self.chars.get(self.pos + 1) {
                        if *next == '/' {
                            // skip until end of line
                            while let Some(cc) = self.peek() {
                                self.bump();
                                if cc == '\n' { break; }
                            }
                            continue;
                        } else { break; }
                    } else { break; }
                }
                _ => break,
            }
        }
    }

    pub fn next_token(&mut self) -> Result<Token, ParseError> {
        self.skip_whitespace_and_comments();
        let line = self.line;
        let col = self.col;
        let ch = match self.peek() {
            Some(c) => c,
            None => {
                return Ok(Token::new(TokenKind::Eof, line, col));
            }
        };

        if ch.is_ascii_alphabetic() || ch == '_' {
            let mut s = String::new();
            while let Some(c) = self.peek() {
                if c.is_ascii_alphanumeric() || c == '_' {
                    s.push(c);
                    self.bump();
                } else { break; }
            }
            let kind = match s.as_str() {
                "fn" => TokenKind::KwFn,
                "let" => TokenKind::KwLet,
                "return" => TokenKind::KwReturn,
                "end" => TokenKind::KwEnd,
                "int" => TokenKind::KwInt,
                "bool" => TokenKind::KwBool,
                "true" => TokenKind::KwTrue,
                "false" => TokenKind::KwFalse,
                "print" => TokenKind::KwPrint,
                "if" => TokenKind::KwIf,
                "else" => TokenKind::KwElse,
                "then" => TokenKind::KwThen,
                _ => TokenKind::Ident(s),
            };
            return Ok(Token::new(kind, line, col));
        }

        if ch.is_ascii_digit() {
            let mut s = String::new();
            while let Some(c) = self.peek() {
                if c.is_ascii_digit() {
                    s.push(c);
                    self.bump();
                } else { break; }
            }
            let v: i64 = s.parse().unwrap();
            return Ok(Token::new(TokenKind::Number(v), line, col));
        }

        // single or double-char tokens
        self.bump();
        let kind = match ch {
            '(' => TokenKind::LParen,
            ')' => TokenKind::RParen,
            ',' => TokenKind::Comma,
            ';' => TokenKind::Semi,
            '=' => {
                if self.peek() == Some('=') {
                    self.bump();
                    TokenKind::EqEq
                } else {
                    TokenKind::Eq
                }
            }
            '!' => {
                if self.peek() == Some('=') {
                    self.bump();
                    TokenKind::NotEq
                } else {
                    return Err(ParseError::LexError(format!("Unexpected '!', expected '!='")));
                }
            }
            '<' => {
                if self.peek() == Some('=') {
                    self.bump();
                    TokenKind::Le
                } else {
                    TokenKind::Lt
                }
            }
            '>' => {
                if self.peek() == Some('=') {
                    self.bump();
                    TokenKind::Ge
                } else {
                    TokenKind::Gt
                }
            }
            '+' => TokenKind::Plus,
            '-' => TokenKind::Minus,
            '*' => TokenKind::Mul,
            '/' => TokenKind::Div,
            _ => return Err(ParseError::LexError(format!("Unknown char '{}'", ch))),
        };
        Ok(Token::new(kind, line, col))
    }

    /// consume current token and advance
    pub fn bump_token(&mut self) -> Result<(), ParseError> {
        self.cur = self.next_token()?;
        Ok(())
    }
}