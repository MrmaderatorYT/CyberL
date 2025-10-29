package com.cyberl;

import java.util.HashMap;
import java.util.List;
import java.util.Map;
import java.util.stream.Collectors;

public class TypeChecker {
    
    public static void typeCheckProgram(AST.Program program) throws ParseException {
        // Register function signatures
        Map<String, FunctionSignature> functions = new HashMap<>();
        for (AST.Function func : program.functions) {
            List<String> paramTypes = func.params.stream()
                .map(p -> p.type)
                .collect(Collectors.toList());
            functions.put(func.name, new FunctionSignature(paramTypes, func.retType));
        }

        // Ensure main exists
        if (!functions.containsKey("main")) {
            throw new ParseException("main function not found");
        }

        // Type check each function
        for (AST.Function func : program.functions) {
            typeCheckFunction(func, functions);
        }
    }

    private static void typeCheckFunction(AST.Function func, Map<String, FunctionSignature> functions) throws ParseException {
        Map<String, String> vars = new HashMap<>();
        for (AST.Param param : func.params) {
            vars.put(param.name, param.type);
        }

        for (AST.Stmt stmt : func.body) {
            stmt.accept(new AST.StmtVisitor<Void>() {
                @Override
                public Void visitLetStmt(AST.LetStmt stmt) {
                    try {
                        String initType = typeOfExpr(stmt.init, vars, functions);
                        if (!initType.equals(stmt.type)) {
                            throw new ParseException("Cannot assign " + initType + " to " + stmt.name + ":" + stmt.type);
                        }
                        vars.put(stmt.name, stmt.type);
                    } catch (ParseException e) {
                        throw new RuntimeException(e);
                    }
                    return null;
                }

                @Override
                public Void visitReturnStmt(AST.ReturnStmt stmt) {
                    try {
                        String retType = typeOfExpr(stmt.expr, vars, functions);
                        if (!retType.equals(func.retType)) {
                            throw new ParseException("Return type mismatch: expected " + func.retType + ", got " + retType);
                        }
                    } catch (ParseException e) {
                        throw new RuntimeException(e);
                    }
                    return null;
                }

                @Override
                public Void visitExprStmt(AST.ExprStmt stmt) {
                    try {
                        typeOfExpr(stmt.expr, vars, functions);
                    } catch (ParseException e) {
                        throw new RuntimeException(e);
                    }
                    return null;
                }
            });
        }
    }

    private static String typeOfExpr(AST.Expr expr, Map<String, String> vars, Map<String, FunctionSignature> functions) throws ParseException {
        return expr.accept(new AST.ExprVisitor<String>() {
            @Override
            public String visitIntExpr(AST.IntExpr expr) {
                return "int";
            }

            @Override
            public String visitIdentExpr(AST.IdentExpr expr) {
                String type = vars.get(expr.name);
                if (type == null) {
                    throw new RuntimeException(new ParseException("Unknown identifier: " + expr.name));
                }
                return type;
            }

            @Override
            public String visitBinOpExpr(AST.BinOpExpr expr) {
                try {
                    String lhsType = typeOfExpr(expr.lhs, vars, functions);
                    String rhsType = typeOfExpr(expr.rhs, vars, functions);
                    if (lhsType.equals("int") && rhsType.equals("int")) {
                        return "int";
                    } else {
                        throw new RuntimeException(new ParseException("Binary op applied to non-int"));
                    }
                } catch (ParseException e) {
                    throw new RuntimeException(e);
                }
            }

            @Override
            public String visitCallExpr(AST.CallExpr expr) {
                try {
                    if (expr.name.equals("print")) {
                        if (expr.args.size() != 1) {
                            throw new RuntimeException(new ParseException("print expects 1 arg"));
                        }
                        String argType = typeOfExpr(expr.args.get(0), vars, functions);
                        if (!argType.equals("int")) {
                            throw new RuntimeException(new ParseException("print expects int"));
                        }
                        return "int";
                    }

                    FunctionSignature sig = functions.get(expr.name);
                    if (sig == null) {
                        throw new RuntimeException(new ParseException("Unknown function: " + expr.name));
                    }

                    if (sig.paramTypes.size() != expr.args.size()) {
                        throw new RuntimeException(new ParseException("Function " + expr.name + " expects " + sig.paramTypes.size() + " args, got " + expr.args.size()));
                    }

                    for (int i = 0; i < expr.args.size(); i++) {
                        String argType = typeOfExpr(expr.args.get(i), vars, functions);
                        if (!argType.equals(sig.paramTypes.get(i))) {
                            throw new RuntimeException(new ParseException("Arg " + (i + 1) + " type mismatch in call to " + expr.name));
                        }
                    }

                    return sig.retType;
                } catch (ParseException e) {
                    throw new RuntimeException(e);
                }
            }
        });
    }

    private static class FunctionSignature {
        final List<String> paramTypes;
        final String retType;

        FunctionSignature(List<String> paramTypes, String retType) {
            this.paramTypes = paramTypes;
            this.retType = retType;
        }
    }
}

