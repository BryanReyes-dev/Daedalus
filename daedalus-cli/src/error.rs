use std::fmt;
use std::io;

#[derive(Debug)]
pub enum CliError {
    IoError(io::Error),
    ParserError(String),
    SessionError(String),
    ModelError(String),
    MiddlewareError(String),
}

impl std::error::Error for CliError {}

impl fmt::Display for CliError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CliError::IoError(e) => write!(f, "I/O Error: {}", e),
            CliError::ParserError(e) => write!(f, "Parser Error: {}", e),
            CliError::SessionError(e) => write!(f, "Session Error: {}", e),
            CliError::ModelError(e) => write!(f, "Model Error: {}", e),
            CliError::MiddlewareError(e) => write!(f, "Middleware Error: {}", e),
        }
    }
}

impl From<io::Error> for CliError {
    fn from(err: io::Error) -> Self {
        CliError::IoError(err)
    }
}

pub type Result<T> = std::result::Result<T, CliError>;

pub trait Diagnostic {
    fn report(&self) -> String;
}

pub struct DiagnosticMiddleware;

impl DiagnosticMiddleware {
    pub fn wrap_error<E: std::fmt::Display>(err: E, context: &str) -> CliError {
        CliError::MiddlewareError(format!("[{}] {}", context, err))
    }
}