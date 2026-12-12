//! Test-only action that records presses on stdout instead of touching the system.
//! Compiled only with the `e2e` feature; never part of the product.

use deck_core::{Action, ActionCtx, ActionError, InputKind, Registry};
use futures_util::future::BoxFuture;
use serde_json::{json, Value};

struct Record;

impl Action for Record {
    fn id(&self) -> &'static str {
        "test.record"
    }

    fn execute(&self, _ctx: ActionCtx, params: Value, input: InputKind) -> BoxFuture<'static, Result<(), ActionError>> {
        Box::pin(async move {
            println!("{}", json!({"event": "action", "params": params, "input": format!("{input:?}")}));
            if params.get("fail").and_then(Value::as_bool).unwrap_or(false) {
                return Err(ActionError::new("testFailure"));
            }
            Ok(())
        })
    }
}

pub fn register(registry: &mut Registry) {
    registry.register(Record);
}

/// Rebinds the seeded button to the recording action so tests never press a real media key.
pub fn use_recorder(core: &deck_core::Core) -> Result<(), String> {
    edit_button(core, |el| {
        if let Some(tap) = el.bindings.on_tap.as_mut() {
            tap.action_type = "test.record".into();
        }
    })
}

/// Handles the test-only stdin commands `retitle <text>` and `failmode on|off`.
pub fn command(core: &deck_core::Core, cmd: &str, arg: &str) -> Option<Result<(), String>> {
    match cmd {
        "retitle" => Some(edit_button(core, |el| el.appearance.title = arg.to_string())),
        "failmode" => Some(edit_button(core, |el| {
            if let Some(tap) = el.bindings.on_tap.as_mut() {
                tap.params = json!({ "fail": arg == "on" });
            }
        })),
        _ => None,
    }
}

fn edit_button(core: &deck_core::Core, f: impl FnOnce(&mut deck_protocol::model::Element)) -> Result<(), String> {
    let mut cfg = core.config_snapshot();
    let el = cfg
        .profiles
        .first_mut()
        .and_then(|p| p.folders.first_mut())
        .and_then(|f| f.pages.first_mut())
        .and_then(|p| p.elements.first_mut())
        .ok_or("no button")?;
    f(el);
    core.replace_layout(cfg)
}
