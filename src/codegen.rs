use crate::ast::{Program, Function, Stmt, Expr};
use std::fs::File;
use std::io::{Write, BufWriter};
use crate::errors::ParseError;

pub fn codegen_program(prog: &Program, out_path: &str) -> Result<(), ParseError> {
    let f = File::create(out_path).map_err(|e| ParseError::IOError(e.to_string()))?;
    let mut w = BufWriter::new(f);
    writeln!(w, "#include <stdio.h>").map_err(|e| ParseError::IOError(e.to_string()))?;
    writeln!(w).map_err(|e| ParseError::IOError(e.to_string()))?;
    // prototypes
    for func in &prog.functions {
        write!(w, "int {}(", func.name).map_err(|e| ParseError::IOError(e.to_string()))?;
        for (i, (pname, _pty)) in func.params.iter().enumerate() {
            write!(w, "int {}", pname).map_err(|e| ParseError::IOError(e.to_string()))?;
            if i + 1 < func.params.len() { write!(w, ", " ).map_err(|e| ParseError::IOError(e.to_string()))?; }
        }
        writeln!(w, ");").map_err(|e| ParseError::IOError(e.to_string()))?;
    }
    writeln!(w).map_err(|e| ParseError::IOError(e.to_string()))?;

    for func in &prog.functions {
        gen_function(&mut w, func)?;
    }
    Ok(())
}

fn gen_function<W: Write>(w: &mut W, func: &Function) -> Result<(), ParseError> {
    write!(w, "int {}(", func.name).map_err(|e| ParseError::IOError(e.to_string()))?;
    for (i, (pname, _)) in func.params.iter().enumerate() {
        write!(w, "int {}", pname).map_err(|e| ParseError::IOError(e.to_string()))?;
        if i + 1 < func.params.len() { write!(w, ", ").map_err(|e| ParseError::IOError(e.to_string()))?; }
    }
    writeln!(w, ") {{").map_err(|e| ParseError::IOError(e.to_string()))?;

    for stmt in &func.body {
        match stmt {
            Stmt::Let { name, ty: _, init } => {
                write!(w, "    int {} = ", name).map_err(|e| ParseError::IOError(e.to_string()))?;
                emit_expr(w, init)?;
                writeln!(w, ";").map_err(|e| ParseError::IOError(e.to_string()))?;
            }
            Stmt::Return { expr } => {
                write!(w, "    return ").map_err(|e| ParseError::IOError(e.to_string()))?;
                emit_expr(w, expr)?;
                writeln!(w, ";").map_err(|e| ParseError::IOError(e.to_string()))?;
            }
            Stmt::ExprStmt { expr } => {
                write!(w, "    ").map_err(|e| ParseError::IOError(e.to_string()))?;
                emit_expr(w, expr)?;
                writeln!(w, ";").map_err(|e| ParseError::IOError(e.to_string()))?;
            }
        }
    }

    writeln!(w, "}}").map_err(|e| ParseError::IOError(e.to_string()))?;
    writeln!(w).map_err(|e| ParseError::IOError(e.to_string()))?;
    Ok(())
}

fn emit_expr<W: Write>(w: &mut W, expr: &Expr) -> Result<(), ParseError> {
    match expr {
        Expr::Int(v) => write!(w, "{}", v).map_err(|e| ParseError::IOError(e.to_string())),
        Expr::Ident(s) => write!(w, "{}", s).map_err(|e| ParseError::IOError(e.to_string())),
        Expr::BinOp { op, lhs, rhs } => {
            write!(w, "(").map_err(|e| ParseError::IOError(e.to_string()))?;
            emit_expr(w, lhs)?;
            write!(w, " {} ", op).map_err(|e| ParseError::IOError(e.to_string()))?;
            emit_expr(w, rhs)?;
            write!(w, ")").map_err(|e| ParseError::IOError(e.to_string()))
        }
        Expr::Call { name, args } => {
            if name == "print" {
                if args.len() != 1 { return Err(ParseError::CodeGenError("print takes 1 arg".into())); }
                write!(w, "printf(\"%d\\n\", ").map_err(|e| ParseError::IOError(e.to_string()))?;
                emit_expr(w, &args[0])?;
                write!(w, ")").map_err(|e| ParseError::IOError(e.to_string()))
            } else {
                write!(w, "{}(", name).map_err(|e| ParseError::IOError(e.to_string()))?;
                for (i, a) in args.iter().enumerate() {
                    emit_expr(w, a)?;
                    if i + 1 < args.len() { write!(w, ", ").map_err(|e| ParseError::IOError(e.to_string()))?; }
                }
                write!(w, ")").map_err(|e| ParseError::IOError(e.to_string()))
            }
        }
    }
}