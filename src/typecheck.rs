use crate::ast::{Program, Function, Expr, Stmt};
use crate::errors::ParseError;
use std::collections::HashMap;

/// Для старту: тільки int тип, строгість перевірок.
pub fn type_check_program(prog: &Program) -> Result<(), ParseError> {
    // register functions signatures
    let mut funcs: HashMap<String, (Vec<String>, String)> = HashMap::new();
    for f in &prog.functions {
        let param_types = f.params.iter().map(|(_,t)| t.clone()).collect::<Vec<_>>();
        funcs.insert(f.name.clone(), (param_types, f.ret_type.clone()));
    }
    // ensure main exists
    if !funcs.contains_key("main") {
        return Err(ParseError::TypeError("main not found".into()));
    }
    // check each function
    for f in &prog.functions {
        type_check_function(f, &funcs)?;
    }
    Ok(())
}

fn type_check_function(f: &Function, funcs: &HashMap<String, (Vec<String>, String)>) -> Result<(), ParseError> {
    let mut vars: HashMap<String, String> = HashMap::new();
    for (n, t) in &f.params { vars.insert(n.clone(), t.clone()); }

    type_check_stmts(&f.body, &mut vars, funcs, &f.ret_type)?;
    Ok(())
}

fn type_check_stmts(stmts: &[Stmt], vars: &mut HashMap<String, String>, funcs: &HashMap<String, (Vec<String>, String)>, ret_type: &str) -> Result<(), ParseError> {
    for stmt in stmts {
        match stmt {
            Stmt::Let { name, ty, init } => {
                let it = type_of_expr(init, vars, funcs)?;
                if &it != ty {
                    return Err(ParseError::TypeError(format!("cannot assign {} to {}:{}", it, name, ty)));
                }
                vars.insert(name.clone(), ty.clone());
            }
            Stmt::Return { expr } => {
                let rt = type_of_expr(expr, vars, funcs)?;
                if rt != ret_type {
                    return Err(ParseError::TypeError(format!("return type mismatch: expected {}, got {}", ret_type, rt)));
                }
            }
            Stmt::ExprStmt { expr } => {
                // ensure expr type-checks (calls, etc.)
                let _ = type_of_expr(expr, vars, funcs)?;
            }
            Stmt::If { cond, then_body, else_body } => {
                let cond_ty = type_of_expr(cond, vars, funcs)?;
                if cond_ty != "bool" {
                    return Err(ParseError::TypeError(format!("if condition must be bool, got {}", cond_ty)));
                }
                type_check_stmts(then_body, vars, funcs, ret_type)?;
                if let Some(else_stmts) = else_body {
                    type_check_stmts(else_stmts, vars, funcs, ret_type)?;
                }
            }
        }
    }
    Ok(())
}

fn type_of_expr(e: &Expr, vars: &HashMap<String, String>, funcs: &HashMap<String, (Vec<String>, String)>) -> Result<String, ParseError> {
    match e {
        Expr::Int(_) => Ok("int".into()),
        Expr::Bool(_) => Ok("bool".into()),
        Expr::Ident(name) => {
            vars.get(name).cloned().ok_or_else(|| ParseError::TypeError(format!("unknown identifier {}", name)))
        }
        Expr::BinOp { op, lhs, rhs } => {
            let lt = type_of_expr(lhs, vars, funcs)?;
            let rt = type_of_expr(rhs, vars, funcs)?;
            
            match op.as_str() {
                "+" | "-" | "*" | "/" => {
                    // Arithmetic ops: int + int => int
                    if lt == "int" && rt == "int" {
                        Ok("int".into())
                    } else {
                        Err(ParseError::TypeError(format!("arithmetic op requires int operands, got {} and {}", lt, rt)))
                    }
                }
                "==" | "!=" | "<" | "<=" | ">" | ">=" => {
                    // Comparison ops: int op int => bool
                    if lt == "int" && rt == "int" {
                        Ok("bool".into())
                    } else {
                        Err(ParseError::TypeError(format!("comparison op requires int operands, got {} and {}", lt, rt)))
                    }
                }
                _ => Err(ParseError::TypeError(format!("unknown binary operator {}", op)))
            }
        }
        Expr::Call { name, args } => {
            if name == "print" {
                if args.len() != 1 { return Err(ParseError::TypeError("print expects 1 arg".into())); }
                let at = type_of_expr(&args[0], vars, funcs)?;
                if at != "int" { return Err(ParseError::TypeError("print expects int".into())); }
                return Ok("int".into()); // print returns int (we ignore the value)
            }
            let sig = funcs.get(name).ok_or_else(|| ParseError::TypeError(format!("unknown function {}", name)))?;
            if sig.0.len() != args.len() { return Err(ParseError::TypeError(format!("function {} expects {} args, got {}", name, sig.0.len(), args.len()))); }
            for (i, a) in args.iter().enumerate() {
                let at = type_of_expr(a, vars, funcs)?;
                if at != sig.0[i] { return Err(ParseError::TypeError(format!("arg {} type mismatch in call to {}", i+1, name))); }
            }
            Ok(sig.1.clone())
        }
    }
}