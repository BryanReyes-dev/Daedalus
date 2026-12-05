mod error;

use crate::error::{CliError, DiagnosticMiddleware, Result};
use daedalus_onnx::{InferenceSession, ModelData, StreamSegment, TokenStreamer};
use ndarray::Array4;
use std::env;
use std::io::{self, BufRead, Write};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

enum LifecycleState {
    InitializingEngine,
    LoadingModel,
    InitializingSession,
    Ready,
    Streaming,
    Completed,
    Cancelled,
}

impl LifecycleState {
    fn emit(&self) {
        let (event, message) = match self {
            LifecycleState::InitializingEngine => ("initializing_engine", "Initializing Daedalus Engine..."),
            LifecycleState::LoadingModel => ("loading_model", "Loading ONNX model weights..."),
            LifecycleState::InitializingSession => ("initializing_session", "Initializing ONNX Runtime session..."),
            LifecycleState::Ready => ("ready", "Engine ready. Enter prompt lines (Ctrl+C to cancel):"),
            LifecycleState::Streaming => ("streaming", "Streaming inference tokens..."),
            LifecycleState::Completed => ("completed", "Inference stream completed."),
            LifecycleState::Cancelled => ("cancelled", "Interrupt received; flushing buffers and shutting down."),
        };
        eprintln!("[{}] {}", event, message);
    }
}

fn prompt_to_tensor(prompt: &str) -> Array4<f32> {
    let bytes: Vec<f32> = prompt.bytes().map(|b| b as f32).collect();
    let len = bytes.len().max(1);
    let data = if bytes.is_empty() { vec![0.0] } else { bytes };
    Array4::from_shape_vec((1, 1, 1, len), data).expect("valid 4D tensor shape")
}

fn flush_remaining(streamer: &mut TokenStreamer, stdout: &mut impl Write) -> Result<()> {
    for segment in streamer.flush() {
        match segment {
            StreamSegment::Thinking(text) => {
                writeln!(stdout, "\n[REASONING]\n{}", text)
                    .map_err(|e| DiagnosticMiddleware::wrap_error(e, "Output Flush"))?;
            }
            StreamSegment::Answer(text) => {
                writeln!(stdout, "{}", text)
                    .map_err(|e| DiagnosticMiddleware::wrap_error(e, "Output Flush"))?;
            }
        }
    }
    stdout
        .flush()
        .map_err(|e| DiagnosticMiddleware::wrap_error(e, "Output Flush"))
}

fn main() -> Result<()> {
    let running = Arc::new(AtomicBool::new(true));
    let r = Arc::clone(&running);
    ctrlc::set_handler(move || {
        r.store(false, Ordering::SeqCst);
    })
    .map_err(|e| DiagnosticMiddleware::wrap_error(e, "Signal Handler Setup"))?;

    LifecycleState::InitializingEngine.emit();

    let model_path = env::args()
        .nth(1)
        .unwrap_or_else(|| "models/model.onnx".to_string());

    LifecycleState::LoadingModel.emit();
    let model_data = ModelData::new(&model_path)
        .map_err(|e| DiagnosticMiddleware::wrap_error(e, "Model Loading"))?;

    LifecycleState::InitializingSession.emit();
    let mut session = InferenceSession::new(&model_data)
        .map_err(|e| DiagnosticMiddleware::wrap_error(e, "Session Initialization"))?;

    LifecycleState::Ready.emit();
    let mut streamer = TokenStreamer::new();
    let stdin = io::stdin();
    let mut stdout = io::stdout();

    for line in stdin.lock().lines() {
        if !running.load(Ordering::SeqCst) {
            LifecycleState::Cancelled.emit();
            flush_remaining(&mut streamer, &mut stdout)?;
            return Err(CliError::Cancelled);
        }

        let prompt = line.map_err(|e| DiagnosticMiddleware::wrap_error(e, "Reading stdin"))?;
        if prompt.trim().is_empty() {
            continue;
        }

        LifecycleState::Streaming.emit();
        let input_tensor = prompt_to_tensor(&prompt);
        let segments = streamer
            .stream_inference(&mut session, input_tensor)
            .map_err(|e| DiagnosticMiddleware::wrap_error(e, "Token Streaming"))?;

        for segment in segments {
            if !running.load(Ordering::SeqCst) {
                LifecycleState::Cancelled.emit();
                flush_remaining(&mut streamer, &mut stdout)?;
                return Err(CliError::Cancelled);
            }
            match segment {
                StreamSegment::Thinking(text) => {
                    writeln!(stdout, "\n[REASONING]\n{}", text)
                        .map_err(|e| DiagnosticMiddleware::wrap_error(e, "Writing stdout"))?;
                }
                StreamSegment::Answer(text) => {
                    write!(stdout, "{}", text)
                        .map_err(|e| DiagnosticMiddleware::wrap_error(e, "Writing stdout"))?;
                }
            }
        }
        writeln!(stdout).ok();
        stdout.flush().ok();
        LifecycleState::Completed.emit();
    }

    flush_remaining(&mut streamer, &mut stdout)?;
    Ok(())
}
