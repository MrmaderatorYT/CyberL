use std::env;
use std::fs;
use my_lang_rust::{lexer::Lexer, parser::Parser, typecheck::type_check_program, codegen::codegen_program};

fn main() -> anyhow::Result<()> {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: {} <input.mylang>", args[0]);
        std::process::exit(1);
    }
    let path = &args[1];
    let src = fs::read_to_string(path)?;
    let mut lex = Lexer::new(&src);
    let mut parser = Parser::new(&mut lex);
    let prog = parser.parse_program()?;
    type_check_program(&prog)?;
    codegen_program(&prog, "out.c")?;
    println!("Generated out.c — compile with: gcc out.c -o program && ./program");
    Ok(())
}