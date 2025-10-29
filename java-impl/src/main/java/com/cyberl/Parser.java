package com.cyberl;

import java.util.ArrayList;
import java.util.List;

public class Parser {
    private final Lexer lexer;

    public Parser(Lexer lexer) {
        this.lexer = lexer;
    }

    private String expectIdent() throws ParseException {
        if (lexer.getCurrent().getKind() != Token.TokenKind.IDENT) {
            throw new ParseException("Expected identifier, got " + lexer.getCurrent().getKind());
        }
        String name = lexer.getCurrent().getLexeme();
        lexer.bumpToken();
        return name;
    }

    private void expect(Token.TokenKind kind) throws ParseException {
        if (lexer.getCurrent().getKind() != kind) {
            throw new ParseException("Expected " + kind + ", got " + lexer.getCurrent().getKind());
        }
        lexer.bumpToken();
    }

    public AST.Program parseProgram() throws ParseException {
        List<AST.Function> functions = new ArrayList<>();
        
        while (lexer.getCurrent().getKind() != Token.TokenKind.EOF) {
            if (lexer.getCurrent().getKind() == Token.TokenKind.KW_FN) {
                lexer.bumpToken();
                functions.add(parseFunction());
            } else {
                throw new ParseException("Expected 'fn' at top-level, got " + lexer.getCurrent().getKind());
            }
        }
        
        return new AST.Program(functions);
    }

    private AST.Function parseFunction() throws ParseException {
        String name = expectIdent();
        expect(Token.TokenKind.LPAREN);
        
        // Parse parameters
        List<AST.Param> params = new ArrayList<>();
        if (lexer.getCurrent().getKind() != Token.TokenKind.RPAREN) {
            while (true) {
                String paramName = expectIdent();
                if (lexer.getCurrent().getKind() != Token.TokenKind.KW_INT) {
                    throw new ParseException("Expected type 'int'");
                }
                lexer.bumpToken();
                params.add(new AST.Param(paramName, "int"));
                
                if (lexer.getCurrent().getKind() == Token.TokenKind.COMMA) {
                    lexer.bumpToken();
                } else {
                    break;
                }
            }
        }
        
        expect(Token.TokenKind.RPAREN);
        
        // Return type
        if (lexer.getCurrent().getKind() != Token.TokenKind.KW_INT) {
            throw new ParseException("Expected return type 'int'");
        }
        lexer.bumpToken();
        
        expect(Token.TokenKind.EQ);
        
        // Parse body
        List<AST.Stmt> body = new ArrayList<>();
        while (lexer.getCurrent().getKind() != Token.TokenKind.KW_END) {
            body.add(parseStmt());
        }
        expect(Token.TokenKind.KW_END);
        
        return new AST.Function(name, params, "int", body);
    }

    private AST.Stmt parseStmt() throws ParseException {
        switch (lexer.getCurrent().getKind()) {
            case KW_LET: {
                lexer.bumpToken();
                String name = expectIdent();
                if (lexer.getCurrent().getKind() != Token.TokenKind.KW_INT) {
                    throw new ParseException("Expected type after let");
                }
                lexer.bumpToken();
                expect(Token.TokenKind.EQ);
                AST.Expr init = parseExpr();
                expect(Token.TokenKind.SEMI);
                return new AST.LetStmt(name, "int", init);
            }
            case KW_RETURN: {
                lexer.bumpToken();
                AST.Expr expr = parseExpr();
                expect(Token.TokenKind.SEMI);
                return new AST.ReturnStmt(expr);
            }
            default: {
                AST.Expr expr = parseExpr();
                expect(Token.TokenKind.SEMI);
                return new AST.ExprStmt(expr);
            }
        }
    }

    private AST.Expr parsePrimary() throws ParseException {
        switch (lexer.getCurrent().getKind()) {
            case NUMBER: {
                long value = lexer.getCurrent().getNumberValue();
                lexer.bumpToken();
                return new AST.IntExpr(value);
            }
            case IDENT: {
                String name = lexer.getCurrent().getLexeme();
                lexer.bumpToken();
                
                // Check for function call
                if (lexer.getCurrent().getKind() == Token.TokenKind.LPAREN) {
                    lexer.bumpToken();
                    List<AST.Expr> args = new ArrayList<>();
                    
                    if (lexer.getCurrent().getKind() != Token.TokenKind.RPAREN) {
                        while (true) {
                            args.add(parseExpr());
                            if (lexer.getCurrent().getKind() == Token.TokenKind.COMMA) {
                                lexer.bumpToken();
                            } else {
                                break;
                            }
                        }
                    }
                    expect(Token.TokenKind.RPAREN);
                    return new AST.CallExpr(name, args);
                } else {
                    return new AST.IdentExpr(name);
                }
            }
            case KW_PRINT: {
                lexer.bumpToken();
                if (lexer.getCurrent().getKind() != Token.TokenKind.LPAREN) {
                    throw new ParseException("print requires parentheses");
                }
                lexer.bumpToken();
                AST.Expr arg = parseExpr();
                expect(Token.TokenKind.RPAREN);
                List<AST.Expr> args = new ArrayList<>();
                args.add(arg);
                return new AST.CallExpr("print", args);
            }
            case LPAREN: {
                lexer.bumpToken();
                AST.Expr expr = parseExpr();
                expect(Token.TokenKind.RPAREN);
                return expr;
            }
            default:
                throw new ParseException("Unexpected primary: " + lexer.getCurrent().getKind());
        }
    }

    private int getBinOpPrec(Token.TokenKind kind) {
        switch (kind) {
            case PLUS:
            case MINUS:
                return 10;
            case MUL:
            case DIV:
                return 20;
            default:
                return 0;
        }
    }

    private AST.Expr parseExprBp(int minBp) throws ParseException {
        AST.Expr lhs = parsePrimary();

        while (true) {
            Token.TokenKind opKind = lexer.getCurrent().getKind();
            int prec = getBinOpPrec(opKind);
            if (prec < minBp) break;

            char opChar;
            switch (opKind) {
                case PLUS: opChar = '+'; break;
                case MINUS: opChar = '-'; break;
                case MUL: opChar = '*'; break;
                case DIV: opChar = '/'; break;
                default: return lhs;
            }

            lexer.bumpToken();
            AST.Expr rhs = parseExprBp(prec + 1);
            lhs = new AST.BinOpExpr(opChar, lhs, rhs);
        }

        return lhs;
    }

    private AST.Expr parseExpr() throws ParseException {
        return parseExprBp(0);
    }
}

