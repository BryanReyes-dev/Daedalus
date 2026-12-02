//! In-process ONNX inference runner for Daedalus.
//!
//! Wraps `ort::session::Session` with explicit error handling and
//! execution-provider selection (DirectML on Windows when enabled, CPU fallback).

use std::fmt;

use ndarray::ArrayD;
use ort::ep::ExecutionProviderDispatch;
use ort::session::Session;
use ort::value::TensorRef;

pub mod cache;
pub use cache::SessionCache;

/// Errors returned by [`ModelRunner`] during session setup or inference.
#[derive(Debug)]
pub enum OnnxError {
    /// Failed to read a model file from disk.
    Io(String),
    /// Failed to create the ONNX Runtime session builder or configure execution providers.
    SessionBuild(ort::Error),
    /// Failed to load the ONNX model from memory.
    ModelLoad(ort::Error),
    /// Failed to wrap the input `ndarray` into an ONNX Runtime tensor.
    TensorCreation(ort::Error),
    /// Failed while executing inference on the session.
    Inference(ort::Error),
    /// Failed to extract the output tensor from the session outputs.
    OutputExtraction(ort::Error),
}

impl fmt::Display for OnnxError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(msg) => write!(f, "failed to read ONNX model file: {msg}"),
            Self::SessionBuild(err) => write!(f, "failed to build ONNX session: {err}"),
            Self::ModelLoad(err) => write!(f, "failed to load ONNX model from bytes: {err}"),
            Self::TensorCreation(err) => write!(f, "failed to create input tensor: {err}"),
            Self::Inference(err) => write!(f, "ONNX inference failed: {err}"),
            Self::OutputExtraction(err) => write!(f, "failed to extract output tensor: {err}"),
        }
    }
}

impl std::error::Error for OnnxError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::SessionBuild(err)
            | Self::ModelLoad(err)
            | Self::TensorCreation(err)
            | Self::Inference(err)
            | Self::OutputExtraction(err) => Some(err),
            Self::Io(_) => None,
        }
    }
}

/// Selected ONNX Runtime execution provider.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExecutionProviderChoice {
    /// Standard CPU execution provider.
    Cpu,
    /// Windows DirectML execution provider.
    DirectMl,
}

impl ExecutionProviderChoice {
    /// Resolves the preferred execution provider for the current target and features.
    pub const fn resolve() -> Self {
        #[cfg(all(target_os = "windows", feature = "directml"))]
        {
            Self::DirectMl
        }
        #[cfg(not(all(target_os = "windows", feature = "directml")))]
        {
            Self::Cpu
        }
    }

    fn to_dispatch(self) -> ExecutionProviderDispatch {
        match self {
            #[cfg(all(target_os = "windows", feature = "directml"))]
            Self::DirectMl => ort::ep::DirectML::default().build(),
            #[cfg(not(all(target_os = "windows", feature = "directml")))]
            Self::DirectMl => ort::ep::CPU::default().build(),
            Self::Cpu => ort::ep::CPU::default().build(),
        }
    }
}

/// In-process ONNX model runner.
pub struct ModelRunner {
    session: Session,
    provider: ExecutionProviderChoice,
}

impl fmt::Debug for ModelRunner {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ModelRunner")
            .field("provider", &self.provider)
            .finish_non_exhaustive()
    }
}

impl ModelRunner {
    /// Loads an ONNX model from an in-memory byte slice.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, OnnxError> {
        let provider = ExecutionProviderChoice::resolve();
        let env = ort::init().build().map_err(OnnxError::SessionBuild)?;
        let builder = Session::builder(&env).map_err(OnnxError::SessionBuild)?;
        let mut builder = builder
            .with_execution_providers([provider.to_dispatch()])
            .map_err(|err| OnnxError::SessionBuild(err.into()))?;
        let session = builder
            .commit_from_memory(bytes)
            .map_err(OnnxError::ModelLoad)?;

        Ok(Self { session, provider })
    }

    /// Returns the execution provider selected for this runner.
    pub const fn execution_provider(&self) -> ExecutionProviderChoice {
        self.provider
    }

    /// Runs `f32` inference for a single named input and returns `(shape, data)` for the first output.
    pub fn run_f32(
        &mut self,
        input_name: &str,
        input: ArrayD<f32>,
    ) -> Result<(Vec<usize>, Vec<f32>), OnnxError> {
        let tensor_ref = TensorRef::from_array_view(&input).map_err(OnnxError::TensorCreation)?;
        let outputs = self
            .session
            .run(ort::inputs![input_name => tensor_ref])
            .map_err(OnnxError::Inference)?;

        let (shape, data) = outputs[0]
            .try_extract_tensor::<f32>()
            .map_err(OnnxError::OutputExtraction)?;

        let dims = shape.iter().map(|&d| d as usize).collect();
        Ok((dims, data.to_vec()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn execution_provider_resolves_for_target_and_features() {
        let choice = ExecutionProviderChoice::resolve();
        if cfg!(all(target_os = "windows", feature = "directml")) {
            assert_eq!(choice, ExecutionProviderChoice::DirectMl);
        } else {
            assert_eq!(choice, ExecutionProviderChoice::Cpu);
        }
    }

    #[test]
    fn from_bytes_rejects_invalid_model_bytes() {
        let result = ModelRunner::from_bytes(b"invalid");
        assert!(result.is_err());
        if let Err(err) = result {
            let msg = err.to_string();
            assert!(!msg.is_empty());
        }
    }

    #[test]
    fn onnx_error_implements_display_and_std_error() {
        fn assert_error<T: std::error::Error + fmt::Display>() {}
        assert_error::<OnnxError>();
    }
}