package com.cyberl;

import java.util.List;

public class AST {
    
    // Expression types
    public static abstract class Expr {
        public abstract <T> T accept(ExprVisitor<T> visitor);
    }

    public interface ExprVisitor<T> {
        T visitIntExpr(IntExpr expr);
        T visitIdentExpr(IdentExpr expr);
        T visitBinOpExpr(BinOpExpr expr);
        T visitCallExpr(CallExpr expr);
    }

    public static class IntExpr extends Expr {
        public final long value;

        public IntExpr(long value) {
            this.value = value;
        }

        @Override
        public <T> T accept(ExprVisitor<T> visitor) {
            return visitor.visitIntExpr(this);
        }
    }

    public static class IdentExpr extends Expr {
        public final String name;

        public IdentExpr(String name) {
            this.name = name;
        }

        @Override
        public <T> T accept(ExprVisitor<T> visitor) {
            return visitor.visitIdentExpr(this);
        }
    }

    public static class BinOpExpr extends Expr {
        public final char op;
        public final Expr lhs;
        public final Expr rhs;

        public BinOpExpr(char op, Expr lhs, Expr rhs) {
            this.op = op;
            this.lhs = lhs;
            this.rhs = rhs;
        }

        @Override
        public <T> T accept(ExprVisitor<T> visitor) {
            return visitor.visitBinOpExpr(this);
        }
    }

    public static class CallExpr extends Expr {
        public final String name;
        public final List<Expr> args;

        public CallExpr(String name, List<Expr> args) {
            this.name = name;
            this.args = args;
        }

        @Override
        public <T> T accept(ExprVisitor<T> visitor) {
            return visitor.visitCallExpr(this);
        }
    }

    // Statement types
    public static abstract class Stmt {
        public abstract <T> T accept(StmtVisitor<T> visitor);
    }

    public interface StmtVisitor<T> {
        T visitLetStmt(LetStmt stmt);
        T visitReturnStmt(ReturnStmt stmt);
        T visitExprStmt(ExprStmt stmt);
    }

    public static class LetStmt extends Stmt {
        public final String name;
        public final String type;
        public final Expr init;

        public LetStmt(String name, String type, Expr init) {
            this.name = name;
            this.type = type;
            this.init = init;
        }

        @Override
        public <T> T accept(StmtVisitor<T> visitor) {
            return visitor.visitLetStmt(this);
        }
    }

    public static class ReturnStmt extends Stmt {
        public final Expr expr;

        public ReturnStmt(Expr expr) {
            this.expr = expr;
        }

        @Override
        public <T> T accept(StmtVisitor<T> visitor) {
            return visitor.visitReturnStmt(this);
        }
    }

    public static class ExprStmt extends Stmt {
        public final Expr expr;

        public ExprStmt(Expr expr) {
            this.expr = expr;
        }

        @Override
        public <T> T accept(StmtVisitor<T> visitor) {
            return visitor.visitExprStmt(this);
        }
    }

    // Function and Program
    public static class Param {
        public final String name;
        public final String type;

        public Param(String name, String type) {
            this.name = name;
            this.type = type;
        }
    }

    public static class Function {
        public final String name;
        public final List<Param> params;
        public final String retType;
        public final List<Stmt> body;

        public Function(String name, List<Param> params, String retType, List<Stmt> body) {
            this.name = name;
            this.params = params;
            this.retType = retType;
            this.body = body;
        }
    }

    public static class Program {
        public final List<Function> functions;

        public Program(List<Function> functions) {
            this.functions = functions;
        }
    }
}

