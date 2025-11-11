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
                // int or bool
                let ptype = match &self.lex.cur.kind {
                    TokenKind::KwInt => { self.lex.bump_token()?; "int".to_string() }
                    TokenKind::KwBool => { self.lex.bump_token()?; "bool".to_string() }
                    _ => return Err(ParseError::UnexpectedToken("expected type 'int' or 'bool'".into())),
                };
                params.push((pname, ptype));
                if self.lex.cur.kind == TokenKind::Comma { self.lex.bump_token()?; continue; }
                else { break; }
            }
        }
        self.expect(TokenKind::RParen)?;
        // return type (int or bool)
        let ret_type = match &self.lex.cur.kind {
            TokenKind::KwInt => { self.lex.bump_token()?; "int".to_string() }
            TokenKind::KwBool => { self.lex.bump_token()?; "bool".to_string() }
            other => return Err(ParseError::UnexpectedToken(format!("expected return type 'int' or 'bool', got {:?}", other))),
        };
        // =
        self.expect(TokenKind::Eq)?;
        // body: statements until 'end'
        let mut body = Vec::new();
        while self.lex.cur.kind != TokenKind::KwEnd {
            body.push(self.parse_stmt()?);
        }
        self.expect(TokenKind::KwEnd)?;
        Ok(Function { name, params, ret_type, body })
    }

    fn parse_stmt(&mut self) -> Result<Stmt, ParseError> {
        match &self.lex.cur.kind {
            TokenKind::KwLet => {
                self.lex.bump_token()?;
                let name = self.expect_ident()?;
                let ty = match &self.lex.cur.kind {
                    TokenKind::KwInt => { self.lex.bump_token()?; "int".to_string() }
                    TokenKind::KwBool => { self.lex.bump_token()?; "bool".to_string() }
                    _ => return Err(ParseError::UnexpectedToken("expected type 'int' or 'bool' after let".into())),
                };
                self.expect(TokenKind::Eq)?;
                let init = self.parse_expr()?;
                self.expect(TokenKind::Semi)?;
                Ok(Stmt::Let { name, ty, init })
            }
            TokenKind::KwReturn => {
                self.lex.bump_token()?;
                let e = self.parse_expr()?;
                self.expect(TokenKind::Semi)?;
                Ok(Stmt::Return { expr: e })
            }
            TokenKind::KwIf => {
                self.lex.bump_token()?;
                let cond = self.parse_expr()?;
                self.expect(TokenKind::KwThen)?;
                let mut then_body = Vec::new();
                while self.lex.cur.kind != TokenKind::KwElse && self.lex.cur.kind != TokenKind::KwEnd {
                    then_body.push(self.parse_stmt()?);
                }
                let else_body = if self.lex.cur.kind == TokenKind::KwElse {
                    self.lex.bump_token()?;
                    let mut else_stmts = Vec::new();
                    while self.lex.cur.kind != TokenKind::KwEnd {
                        else_stmts.push(self.parse_stmt()?);
                    }
                    Some(else_stmts)
                } else {
                    None
                };
                self.expect(TokenKind::KwEnd)?;
                Ok(Stmt::If { cond, then_body, else_body })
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
            TokenKind::KwTrue => {
                self.lex.bump_token()?;
                Ok(Expr::Bool(true))
            }
            TokenKind::KwFalse => {
                self.lex.bump_token()?;
                Ok(Expr::Bool(false))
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
            EqEq | NotEq => 5,  // comparison (lowest)
            Lt | Le | Gt | Ge => 7,
            Plus | Minus => 10,
            Mul | Div => 20,  // arithmetic (highest)
            _ => 0,
        }
    }

    fn parse_expr_bp(&mut self, min_bp: i32) -> Result<Expr, ParseError> {
        let mut lhs = self.parse_primary()?;

        loop {
            let op_kind = &self.lex.cur.kind;
            let prec = Self::get_binop_prec(op_kind);
            if prec < min_bp { break; }
            // map token to string
            let op_str = match op_kind {
                TokenKind::Plus => "+",
                TokenKind::Minus => "-",
                TokenKind::Mul => "*",
                TokenKind::Div => "/",
                TokenKind::EqEq => "==",
                TokenKind::NotEq => "!=",
                TokenKind::Lt => "<",
                TokenKind::Le => "<=",
                TokenKind::Gt => ">",
                TokenKind::Ge => ">=",
                _ => break,
            };
            self.lex.bump_token()?; // consume op
            let rhs = self.parse_expr_bp(prec + 1)?;
            lhs = Expr::BinOp { op: op_str.to_string(), lhs: Box::new(lhs), rhs: Box::new(rhs) };
        }
        Ok(lhs)
    }

    fn parse_expr(&mut self) -> Result<Expr, ParseError> {
        self.parse_expr_bp(0)
    }
}