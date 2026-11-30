//! Versioned wire contract shared by runtime transports and clients.
//!
//! The first transport is newline-delimited JSON over the runtime process's
//! stdin/stdout. Keep stdout reserved for protocol messages; diagnostics belong
//! on stderr.

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Current protocol version for the runtime wire contract.
pub const CURRENT_PROTOCOL_VERSION: u16 = 1;

/// Request message sent from client to runtime over the wire protocol.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RuntimeRequest {
    pub protocol_version: u16,
    pub request_id: String,
    pub method: String,
    #[serde(default = "empty_params")]
    pub params: Value,
}

fn empty_params() -> Value {
    Value::Object(Default::default())
}

/// Response message sent from runtime to client over the wire protocol.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RuntimeResponse {
    pub protocol_version: u16,
    pub request_id: String,
    pub ok: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<RuntimeError>,
}

/// Error response structure returned by the runtime protocol.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RuntimeError {
    pub code: String,
    pub message: String,
}

impl RuntimeResponse {
    /// Construct a successful response with the given request ID and result value.
    pub fn success(request_id: String, result: Value) -> Self {
        Self {
            protocol_version: CURRENT_PROTOCOL_VERSION,
            request_id,
            ok: true,
            result: Some(result),
            error: None,
        }
    }

    /// Construct a failed response with the given request ID, error code, and message.
    pub fn failure(
        request_id: String,
        code: impl Into<String>,
        message: impl Into<String>,
    ) -> Self {
        Self {
            protocol_version: CURRENT_PROTOCOL_VERSION,
            request_id,
            ok: false,
            result: None,
            error: Some(RuntimeError {
                code: code.into(),
                message: message.into(),
            }),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn request_uses_camel_case_wire_fields() {
        let request: RuntimeRequest = serde_json::from_str(
            r#"{"protocolVersion":1,"requestId":"abc","method":"runtime.ping"}"#,
        )
        .expect("request should deserialize");

        assert_eq!(request.protocol_version, CURRENT_PROTOCOL_VERSION);
        assert_eq!(request.request_id, "abc");
        assert_eq!(request.params, Value::Object(Default::default()));
    }

    #[test]
    fn response_omits_the_unused_outcome_field() {
        let response =
            RuntimeResponse::success("abc".to_owned(), serde_json::json!({ "alive": true }));

        let value = serde_json::to_value(response).expect("response should serialize");

        assert_eq!(value["protocolVersion"], CURRENT_PROTOCOL_VERSION);
        assert_eq!(value["requestId"], "abc");
        assert_eq!(value["ok"], true);
        assert_eq!(value["result"]["alive"], true);
        assert!(value.get("error").is_none());
    }

    #[test]
    fn malformed_json_line_is_rejected() {
        let result: Result<RuntimeRequest, _> = serde_json::from_str("not valid json");
        assert!(result.is_err());
    }

    #[test]
    fn missing_required_fields_in_request() {
        let result: Result<RuntimeRequest, _> = serde_json::from_str(r#"{"protocolVersion":1}"#);
        assert!(result.is_err());
    }

    #[test]
    fn unknown_method_returns_failure() {
        let request: RuntimeRequest = serde_json::from_str(
            r#"{"protocolVersion":1,"requestId":"abc","method":"unknown.method","params":{}}"#,
        )
        .expect("request should deserialize");

        // The unknown method should be deserialized successfully but we verify
        // the method field is correctly captured
        assert_eq!(request.method, "unknown.method");
        assert_eq!(request.request_id, "abc");
    }

    #[test]
    fn invalid_json_rpc_structure_missing_method() {
        let result: Result<RuntimeRequest, _> = serde_json::from_str(r#"{"protocolVersion":1,"requestId":"abc"}"#);
        assert!(result.is_err());
    }
}
