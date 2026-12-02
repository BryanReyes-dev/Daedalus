use std::path::PathBuf;
use daedalus_onnx::ModelRunner;
use ndarray::{ArrayD, IxDyn};

#[test]
fn runs_mnist_end_to_end() {
    let model_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures")
        .join("mnist-8.onnx");

    let bytes = std::fs::read(&model_path)
        .expect("fixtures/mnist-8.onnx should exist");

    let mut runner = ModelRunner::from_bytes(&bytes)
        .expect("ModelRunner should load valid mnist-8.onnx bytes");

    let input = ArrayD::<f32>::zeros(IxDyn(&[1, 1, 28, 28]));

    let (out_shape, out_values) = runner
        .run_f32("Input3", input)
        .expect("inference should succeed");

    println!("Provider: {:?} | Shape: {:?} | Logits: {:?}", runner.execution_provider(), out_shape, out_values);

    assert_eq!(out_shape, vec![1, 10]);
    assert_eq!(out_values.len(), 10);
    assert!(out_values.iter().all(|v| v.is_finite()));
}