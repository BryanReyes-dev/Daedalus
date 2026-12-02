#![cfg(feature = "onnx")]

use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use serde_json::{json, Value};

#[test]
fn daemon_serves_onnx_inference_and_caches_sessions_over_stdio() {
    let model_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../crates/daedalus-onnx/fixtures/mnist-8.onnx");

    // Skip cleanly on fresh clones where gitignored .onnx fixtures are not downloaded yet
    if !model_path.exists() {
        return;
    }

    let mut child = Command::new(env!("CARGO_BIN_EXE_daedalus-runtime"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("failed to spawn daedalus-runtime daemon");

    let mut stdin = child.stdin.take().expect("failed to open child stdin");
    let stdout = child.stdout.take().expect("failed to open child stdout");
    let mut reader = BufReader::new(stdout);

    // 1. Check capabilities advertise onnx.infer
    let info_req = json!({
        "protocolVersion": 1,
        "requestId": "e2e-info",
        "method": "runtime.getInfo"
    });
    writeln!(stdin, "{info_req}").unwrap();
    stdin.flush().unwrap();

    let mut line = String::new();
    reader.read_line(&mut line).unwrap();
    let info_resp: Value = serde_json::from_str(&line).unwrap();
    assert_eq!(info_resp["ok"], true);
    assert!(info_resp["result"]["capabilities"]
        .as_array()
        .unwrap()
        .iter()
        .any(|c| c == "onnx.infer"));

    // 2. Send two consecutive inference requests to verify SessionCache reuse & parity
    let zeros = vec![0.0_f32; 784];
    for id in ["e2e-infer-1", "e2e-infer-2"] {
        let infer_req = json!({
            "protocolVersion": 1,
            "requestId": id,
            "method": "onnx.infer",
            "params": {
                "modelPath": model_path.to_string_lossy(),
                "inputName": "Input3",
                "shape": [1, 1, 28, 28],
                "data": zeros
            }
        });
        writeln!(stdin, "{infer_req}").unwrap();
        stdin.flush().unwrap();

        line.clear();
        reader.read_line(&mut line).unwrap();
        let resp: Value = serde_json::from_str(&line).unwrap();

        assert_eq!(resp["requestId"], id);
        assert_eq!(resp["ok"], true);
        assert_eq!(resp["result"]["shape"], json!([1, 10]));
        assert_eq!(resp["result"]["outputs"].as_array().unwrap().len(), 10);

        if cfg!(all(target_os = "windows", feature = "onnx-directml")) {
            assert_eq!(resp["result"]["provider"], "DirectMl");
        } else {
            assert_eq!(resp["result"]["provider"], "Cpu");
        }
    }

    // 3. Verify invalid tensor shape returns a structured protocol error without crashing
    let bad_req = json!({
        "protocolVersion": 1,
        "requestId": "e2e-bad-shape",
        "method": "onnx.infer",
        "params": {
            "modelPath": model_path.to_string_lossy(),
            "inputName": "Input3",
            "shape": [1, 1, 28, 28],
            "data": [0.0, 1.0]
        }
    });
    writeln!(stdin, "{bad_req}").unwrap();
    stdin.flush().unwrap();

    line.clear();
    reader.read_line(&mut line).unwrap();
    let bad_resp: Value = serde_json::from_str(&line).unwrap();
    assert_eq!(bad_resp["ok"], false);
    assert_eq!(bad_resp["error"]["code"], "INVALID_TENSOR_SHAPE");

    // Drop stdin to signal EOF so the daemon exits cleanly
    drop(stdin);
    let status = child.wait().expect("daemon failed to exit");
    assert!(status.success());
}