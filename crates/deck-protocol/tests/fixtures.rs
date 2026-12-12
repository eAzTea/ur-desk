//! The golden fixtures are shared with the TypeScript protocol package, which parses the same
//! files with zod. Round-tripping here guarantees the Rust side emits exactly this shape.

use deck_protocol::wire::{ClientMsg, ServerMsg};
use serde_json::Value;

fn load(name: &str) -> Vec<Value> {
    let path = format!("{}/fixtures/{name}", env!("CARGO_MANIFEST_DIR"));
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

#[test]
fn client_fixtures_round_trip() {
    for v in load("client_messages.json") {
        let msg: ClientMsg = serde_json::from_value(v.clone()).unwrap_or_else(|e| panic!("{v}: {e}"));
        assert_eq!(serde_json::to_value(&msg).unwrap(), v);
    }
}

#[test]
fn server_fixtures_round_trip() {
    for v in load("server_messages.json") {
        let msg: ServerMsg = serde_json::from_value(v.clone()).unwrap_or_else(|e| panic!("{v}: {e}"));
        assert_eq!(serde_json::to_value(&msg).unwrap(), v);
    }
}

#[test]
fn unknown_fields_are_rejected() {
    let v = serde_json::json!({ "t": "ping", "n": 1, "cmd": "calc.exe" });
    assert!(serde_json::from_value::<ClientMsg>(v).is_err());
}

#[test]
fn phone_cannot_send_commands() {
    let v = serde_json::json!({ "t": "input", "element": "x", "seq": 1, "kind": "tap", "command": "calc.exe" });
    assert!(serde_json::from_value::<ClientMsg>(v).is_err());
}
