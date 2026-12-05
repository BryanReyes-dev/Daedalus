mod error;
use daedalus_onnx::{ThinkParser, StreamSegment};
use std::io::{self, BufRead};
use crate::error::{CliError, DiagnosticMiddleware, Result};

fn main() -> Result<()> {
    let mut parser = ThinkParser::new();
    let stdin = io::stdin();
    let handle = stdin.lock();

    for line in handle.lines() {
        let line = match line {
            Ok(l) => l,
            Err(e) => return Err(DiagnosticMiddleware::wrap_error(e, "Reading stdin")),
        };

        for segment in parser.feed(&line) {
            match segment {
                StreamSegment::Thinking(text) => {
                    println!("  [REASONING]");
                    println!("  {}", text);
                }
                StreamSegment::Answer(text) => {
                    println!("\n{}", text);
                }
            }
        }
    }

    // Handle any remaining segments in the parser
    for segment in parser.flush() {
        match segment {
            StreamSegment::Thinking(text) => {
                println!("  [REASONING]");
                println!("  {}", text);
            }
            StreamSegment::Answer(text) => {
                println!("\n{}", text);
            }
        }
    }

    Ok(())
}

