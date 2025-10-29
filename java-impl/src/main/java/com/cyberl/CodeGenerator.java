package com.cyberl;

import java.io.BufferedWriter;
import java.io.FileWriter;
import java.io.IOException;

public class CodeGenerator {

    public static void generateCode(AST.Program program, String outputPath) throws ParseException {
        try (BufferedWriter writer = new BufferedWriter(new FileWriter(outputPath))) {
            writer.write("#include <stdio.h>\n\n");

            // Write function prototypes
            for (AST.Function func : program.functions) {
                writer.write("int " + func.name + "(");
                for (int i = 0; i < func.params.size(); i++) {
                    writer.write("int " + func.params.get(i).name);
                    if (i + 1 < func.params.size()) {
                        writer.write(", ");
                    }
                }
                writer.write(");\n");
            }
            writer.write("\n");

            // Write function definitions
            for (AST.Function func : program.functions) {
                generateFunction(writer, func);
            }

        } catch (IOException e) {
            throw new ParseException("IO error: " + e.getMessage());
        }
    }

    private static void generateFunction(BufferedWriter writer, AST.Function func) throws IOException {
        writer.write("int " + func.name + "(");
        for (int i = 0; i < func.params.size(); i++) {
            writer.write("int " + func.params.get(i).name);
            if (i + 1 < func.params.size()) {
                writer.write(", ");
            }
        }
        writer.write(") {\n");

        for (AST.Stmt stmt : func.body) {
            stmt.accept(new AST.StmtVisitor<Void>() {
                @Override
                public Void visitLetStmt(AST.LetStmt stmt) {
                    try {
                        writer.write("    int " + stmt.name + " = ");
                        emitExpr(writer, stmt.init);
                        writer.write(";\n");
                    } catch (IOException e) {
                        throw new RuntimeException(e);
                    }
                    return null;
                }

                @Override
                public Void visitReturnStmt(AST.ReturnStmt stmt) {
                    try {
                        writer.write("    return ");
                        emitExpr(writer, stmt.expr);
                        writer.write(";\n");
                    } catch (IOException e) {
                        throw new RuntimeException(e);
                    }
                    return null;
                }

                @Override
                public Void visitExprStmt(AST.ExprStmt stmt) {
                    try {
                        writer.write("    ");
                        emitExpr(writer, stmt.expr);
                        writer.write(";\n");
                    } catch (IOException e) {
                        throw new RuntimeException(e);
                    }
                    return null;
                }
            });
        }

        writer.write("}\n\n");
    }

    private static void emitExpr(BufferedWriter writer, AST.Expr expr) throws IOException {
        expr.accept(new AST.ExprVisitor<Void>() {
            @Override
            public Void visitIntExpr(AST.IntExpr expr) {
                try {
                    writer.write(String.valueOf(expr.value));
                } catch (IOException e) {
                    throw new RuntimeException(e);
                }
                return null;
            }

            @Override
            public Void visitIdentExpr(AST.IdentExpr expr) {
                try {
                    writer.write(expr.name);
                } catch (IOException e) {
                    throw new RuntimeException(e);
                }
                return null;
            }

            @Override
            public Void visitBinOpExpr(AST.BinOpExpr expr) {
                try {
                    writer.write("(");
                    emitExpr(writer, expr.lhs);
                    writer.write(" " + expr.op + " ");
                    emitExpr(writer, expr.rhs);
                    writer.write(")");
                } catch (IOException e) {
                    throw new RuntimeException(e);
                }
                return null;
            }

            @Override
            public Void visitCallExpr(AST.CallExpr expr) {
                try {
                    if (expr.name.equals("print")) {
                        if (expr.args.size() != 1) {
                            throw new RuntimeException("print takes 1 arg");
                        }
                        writer.write("printf(\"%d\\n\", ");
                        emitExpr(writer, expr.args.get(0));
                        writer.write(")");
                    } else {
                        writer.write(expr.name + "(");
                        for (int i = 0; i < expr.args.size(); i++) {
                            emitExpr(writer, expr.args.get(i));
                            if (i + 1 < expr.args.size()) {
                                writer.write(", ");
                            }
                        }
                        writer.write(")");
                    }
                } catch (IOException e) {
                    throw new RuntimeException(e);
                }
                return null;
            }
        });
    }
}

