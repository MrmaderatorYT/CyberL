use thiserror::Error;

#[derive(Error, Debug)]
pub enum ParseError {
    #[error("lex error: {0}")]
    LexError(String),

    #[error("unexpected token: {0}")]
    UnexpectedToken(String),

    #[error("type error: {0}")]
    TypeError(String),

    #[error("io error: {0}")]
    IOError(String),

    #[error("codegen error: {0}")]
    CodeGenError(String),
}