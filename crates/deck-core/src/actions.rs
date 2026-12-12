//! Action registry. Each action type registers an id, a parameter validator and an execute function.
//! What an action does is only ever defined on the PC.

use deck_protocol::wire::InputKind;
use futures_util::future::BoxFuture;
use serde::Serialize;
use serde_json::Value;
use std::collections::HashMap;
use std::sync::Arc;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActionError {
    /// Stable machine-readable code; translated by the UIs.
    pub code: String,
    pub detail: Option<String>,
}

impl ActionError {
    pub fn new(code: impl Into<String>) -> Self {
        Self { code: code.into(), detail: None }
    }
    pub fn with_detail(code: impl Into<String>, detail: impl Into<String>) -> Self {
        Self { code: code.into(), detail: Some(detail.into()) }
    }
}

#[derive(Debug, Clone)]
pub struct ActionCtx {
    pub device_id: String,
}

pub trait Action: Send + Sync {
    fn id(&self) -> &'static str;

    /// Describes the action for the editor: category, default icon and the parameter form.
    /// The editor builds its form from this, so a new action needs no UI code.
    fn info(&self) -> ActionInfo {
        ActionInfo::new(self.id(), "other", "star")
    }

    fn validate(&self, _params: &Value) -> Result<(), ActionError> {
        Ok(())
    }

    fn execute(&self, ctx: ActionCtx, params: Value, input: InputKind) -> BoxFuture<'static, Result<(), ActionError>>;
}

/// One entry of the action catalog shown in the editor.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ActionInfo {
    pub id: &'static str,
    pub category: &'static str,
    pub icon: &'static str,
    /// The action reacts to press and release (hold keys); the editor binds both.
    pub hold: bool,
    pub fields: Vec<FieldSpec>,
}

impl ActionInfo {
    pub fn new(id: &'static str, category: &'static str, icon: &'static str) -> Self {
        Self { id, category, icon, hold: false, fields: Vec::new() }
    }

    pub fn hold(mut self) -> Self {
        self.hold = true;
        self
    }

    pub fn field(mut self, f: FieldSpec) -> Self {
        self.fields.push(f);
        self
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FieldSpec {
    pub key: &'static str,
    pub kind: FieldKind,
    pub required: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default: Option<Value>,
    pub options: Vec<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max: Option<i64>,
    pub placeholder: &'static str,
    /// For `FieldKind::Dynamic`: which live list the editor asks the backend for.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<&'static str>,
    /// Adds a browse button: `file`, `folder`, `wav` or `exe`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub browse: Option<&'static str>,
}

#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum FieldKind {
    Text,
    Multiline,
    Number,
    Select,
    Bool,
    /// A text input with suggestions from a live list (`FieldSpec::source`).
    Dynamic,
}

impl FieldSpec {
    fn base(key: &'static str, kind: FieldKind) -> Self {
        Self { key, kind, required: false, default: None, options: Vec::new(), min: None, max: None, placeholder: "", source: None, browse: None }
    }
    pub fn browse(mut self, what: &'static str) -> Self {
        self.browse = Some(what);
        self
    }
    pub fn text(key: &'static str) -> Self {
        Self::base(key, FieldKind::Text)
    }
    pub fn multiline(key: &'static str) -> Self {
        Self::base(key, FieldKind::Multiline)
    }
    pub fn number(key: &'static str, min: i64, max: i64, default: i64) -> Self {
        Self { min: Some(min), max: Some(max), default: Some(default.into()), ..Self::base(key, FieldKind::Number) }
    }
    pub fn select(key: &'static str, options: &[&'static str], default: &'static str) -> Self {
        Self { options: options.to_vec(), default: Some(default.into()), ..Self::base(key, FieldKind::Select) }
    }
    pub fn boolean(key: &'static str, default: bool) -> Self {
        Self { default: Some(default.into()), ..Self::base(key, FieldKind::Bool) }
    }
    pub fn dynamic(key: &'static str, source: &'static str) -> Self {
        Self { source: Some(source), ..Self::base(key, FieldKind::Dynamic) }
    }
    pub fn required(mut self) -> Self {
        self.required = true;
        self
    }
    pub fn hint(mut self, placeholder: &'static str) -> Self {
        self.placeholder = placeholder;
        self
    }
}

/// Reads a trimmed, non-empty string parameter.
pub fn param_str(params: &Value, key: &str) -> Result<String, ActionError> {
    match params.get(key).and_then(Value::as_str).map(str::trim) {
        Some(s) if !s.is_empty() => Ok(s.to_string()),
        _ => Err(ActionError::with_detail("invalidParams", format!("{key} is required"))),
    }
}

pub fn param_str_opt(params: &Value, key: &str) -> Option<String> {
    params.get(key).and_then(Value::as_str).map(str::trim).filter(|s| !s.is_empty()).map(String::from)
}

pub fn param_int(params: &Value, key: &str, default: i64) -> i64 {
    params.get(key).and_then(Value::as_i64).unwrap_or(default)
}

#[derive(Default, Clone)]
pub struct Registry {
    map: HashMap<&'static str, Arc<dyn Action>>,
}

impl Registry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register(&mut self, action: impl Action + 'static) {
        let id = action.id();
        assert!(self.map.insert(id, Arc::new(action)).is_none(), "action id registered twice: {id}");
    }

    pub fn get(&self, id: &str) -> Option<Arc<dyn Action>> {
        self.map.get(id).cloned()
    }

    pub fn ids(&self) -> Vec<&'static str> {
        let mut ids: Vec<_> = self.map.keys().copied().collect();
        ids.sort_unstable();
        ids
    }

    pub fn catalog(&self) -> Vec<ActionInfo> {
        let mut all: Vec<ActionInfo> = self.map.values().map(|a| a.info()).collect();
        all.sort_by(|a, b| (a.category, a.id).cmp(&(b.category, b.id)));
        all
    }
}
