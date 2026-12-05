use std::fmt;
use std::io;

#[derive(Debug)]
pub enum CliError {
    IoError(io::Error),
    ParserError(String),
    SessionError(String),
    ModelError(String),
    Cancelled,
}

impl CliError {
    pub fn suggested_action(&self) -> &'static str {
        match self {
            CliError::IoError(_) => {
                "Verify the file path exists, check read/write permissions, and confirm stdin/stdout pipes are open."
            }
            CliError::ParserError(_) => {
                "Ensure the model emits balanced <think>...</think> tags and valid UTF-8 token chunks."
            }
            CliError::SessionError(_) => {
                "Confirm ONNX Runtime / DirectML drivers are installed and your GPU has sufficient VRAM (16 GB limit)."
            }
            CliError::ModelError(_) => {
                "Pass a valid .onnx file path as the first CLI argument (e.g., `daedalus-cli models/model.onnx`)."
            }
            CliError::Cancelled => {
                "Generation stopped by user interrupt (Ctrl+C). Re-run the command to start a new session."
            }
        }
    }
}

impl fmt::Display for CliError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CliError::IoError(err) => write!(f, "I/O Error: {}", err),
            CliError::ParserError(msg) => write!(f, "Parser Error: {}", msg),
            CliError::SessionError(msg) => write!(f, "Session Error: {}", msg),
            CliError::ModelError(msg) => write!(f, "Model Error: {}", msg),
            CliError::Cancelled => write!(f, "Operation Cancelled: SIGINT received"),
        }
    }
}

impl std::error::Error for CliError {}

impl From<io::Error> for CliError {
    fn from(err: io::Error) -> Self {
        CliError::IoError(err)
    }
}

pub struct DiagnosticMiddleware;

impl DiagnosticMiddleware {
    pub fn wrap_error<E: fmt::Display>(err: E, phase: &str) -> CliError {
        let msg = err.to_string();
        let cli_err = match phase {
            "Model Loading" => CliError::ModelError(msg),
            "Session Initialization" => CliError::SessionError(msg),
            "Token Streaming" => CliError::ParserError(msg),
            _ => CliError::IoError(io::Error::new(io::ErrorKind::Other, msg)),
        };
        eprintln!("[error] [{}] {}", phase, cli_err);
        eprintln!("  Suggested Action: {}", cli_err.suggested_action());
        cli_err
    }
}

pub type Result<T> = std::result::Result<T, CliError>;
