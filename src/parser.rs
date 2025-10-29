use crate::lexer::Lexer;
use crate::token::{Token, TokenKind};
use crate::ast::{Program, Function, Stmt, Expr};
use crate::errors::ParseError;

pub struct Parser<'a> {
    lex: &'a mut Lexer<'a>,
}

impl<'a> Parser<'a> {
    pub fn new(lex: &'a mut Lexer<'a>) -> Self { Self { lex } }

    fn expect_ident(&mut self) -> Result<String, ParseError> {
        match &self.lex.cur.kind {
            TokenKind::Ident(s) => {
                let v = s.clone();
                self.lex.bump_token()?;
                Ok(v)
            }
            other => Err(ParseError::UnexpectedToken(format!("{:?}", other))),
        }
    }

    fn expect(&mut self, want: TokenKind) -> Result<(), ParseError> {
        if std::mem::discriminant(&self.lex.cur.kind) == std::mem::discriminant(&want) {
            self.lex.bump_token()?;
            Ok(())
        } else {
            Err(ParseError::UnexpectedToken(format!("expected {:?}, got {:?}", want, self.lex.cur.kind)))
        }
    }

    pub fn parse_program(&mut self) -> Result<Program, ParseError> {
        let mut funcs = Vec::new();
        while self.lex.cur.kind != TokenKind::Eof {
            if self.lex.cur.kind == TokenKind::KwFn {
                self.lex.bump_token()?;
                funcs.push(self.parse_function()?);
            } else {
                return Err(ParseError::UnexpectedToken(format!("expected 'fn' at top-level, got {:?}", self.lex.cur.kind)));
            }
        }
        Ok(Program { functions: funcs })
    }

    fn parse_function(&mut self) -> Result<Function, ParseError> {
        // name
        let name = self.expect_ident()?;
        // (
        self.expect(TokenKind::LParen)?;
        // params
        let mut params = Vec::new();
        if self.lex.cur.kind != TokenKind::RParen {
            loop {
                let pname = self.expect_ident()?;
                // only int supported
                match &self.lex.cur.kind {
                    TokenKind::KwInt => { self.lex.bump_token()?; params.push((pname, "int".into())); }
                    _ => return Err(ParseError::UnexpectedToken("expected type 'int'".into())),
                }
                if self.lex.cur.kind == TokenKind::Comma { self.lex.bump_token()?; continue; }
                else { break; }
            }
        }
        self.expect(TokenKind::RParen)?;
        // return type (only 'int' supported)
        match &self.lex.cur.kind {
            TokenKind::KwInt => { self.lex.bump_token()?; }
            other => return Err(ParseError::UnexpectedToken(format!("expected return type 'int', got {:?}", other))),
        }
        // =
        self.expect(TokenKind::Eq)?;
        // body: statements until 'end'
        let mut body = Vec::new();
        while self.lex.cur.kind != TokenKind::KwEnd {
            body.push(self.parse_stmt()?);
        }
        self.expect(TokenKind::KwEnd)?;
        Ok(Function { name, params, ret_type: "int".into(), body })
    }

    fn parse_stmt(&mut self) -> Result<Stmt, ParseError> {
        match &self.lex.cur.kind {
            TokenKind::KwLet => {
                self.lex.bump_token()?;
                let name = self.expect_ident()?;
                match &self.lex.cur.kind {
                    TokenKind::KwInt => self.lex.bump_token()?,
                    _ => return Err(ParseError::UnexpectedToken("expected type after let".into())),
                }
                self.expect(TokenKind::Eq)?;
                let init = self.parse_expr()?;
                self.expect(TokenKind::Semi)?;
                Ok(Stmt::Let { name, ty: "int".into(), init })
            }
            TokenKind::KwReturn => {
                self.lex.bump_token()?;
                let e = self.parse_expr()?;
                self.expect(TokenKind::Semi)?;
                Ok(Stmt::Return { expr: e })
            }
            _ => {
                let e = self.parse_expr()?;
                self.expect(TokenKind::Semi)?;
                Ok(Stmt::ExprStmt { expr: e })
            }
        }
    }

    fn parse_primary(&mut self) -> Result<Expr, ParseError> {
        match &self.lex.cur.kind {
            TokenKind::Number(n) => {
                let v = *n;
                self.lex.bump_token()?;
                Ok(Expr::Int(v))
            }
            TokenKind::Ident(s) => {
                let name = s.clone();
                self.lex.bump_token()?;
                // call with parens?
                if self.lex.cur.kind == TokenKind::LParen {
                    self.lex.bump_token()?;
                    let mut args = Vec::new();
                    if self.lex.cur.kind != TokenKind::RParen {
                        loop {
                            args.push(self.parse_expr()?);
                            if self.lex.cur.kind == TokenKind::Comma { self.lex.bump_token()?; continue; }
                            else { break; }
                        }
                    }
                    self.expect(TokenKind::RParen)?;
                    Ok(Expr::Call { name, args })
                } else {
                    Ok(Expr::Ident(name))
                }
            }
            TokenKind::KwPrint => {
                // treat print as ident-call
                self.lex.bump_token()?;
                if self.lex.cur.kind == TokenKind::LParen {
                    self.lex.bump_token()?;
                    let arg = self.parse_expr()?;
                    self.expect(TokenKind::RParen)?;
                    Ok(Expr::Call { name: "print".into(), args: vec![arg] })
                } else {
                    Err(ParseError::UnexpectedToken("print requires parentheses".into()))
                }
            }
            TokenKind::LParen => {
                self.lex.bump_token()?;
                let e = self.parse_expr()?;
                self.expect(TokenKind::RParen)?;
                Ok(e)
            }
            other => Err(ParseError::UnexpectedToken(format!("unexpected primary {:?}", other))),
        }
    }

    // Pratt / precedence parsing
    fn get_binop_prec(token: &TokenKind) -> i32 {
        use TokenKind::*;
        match token {
            Plus | Minus => 10,
            Mul | Div => 20,
            _ => 0,
        }
    }

    fn parse_expr_bp(&mut self, min_bp: i32) -> Result<Expr, ParseError> {
        let mut lhs = self.parse_primary()?;

        loop {
            let op_kind = &self.lex.cur.kind;
            let prec = Self::get_binop_prec(op_kind);
            if prec < min_bp { break; }
            // map token to char
            let op_char = match op_kind {
                TokenKind::Plus => '+',
                TokenKind::Minus => '-',
                TokenKind::Mul => '*',
                TokenKind::Div => '/',
                _ => break,
            };
            self.lex.bump_token()?; // consume op
            let rhs = self.parse_expr_bp(prec + 1)?;
            lhs = Expr::BinOp { op: op_char, lhs: Box::new(lhs), rhs: Box::new(rhs) };
        }
        Ok(lhs)
    }

    fn parse_expr(&mut self) -> Result<Expr, ParseError> {
        self.parse_expr_bp(0)
    }
}