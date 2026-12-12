//! Action registry. Each action type registers an id, a parameter validator and an execute function.
//! What an action does is only ever defined on the PC.

use deck_protocol::wire::InputKind;
use futures_util::future::BoxFuture;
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

    fn validate(&self, _params: &Value) -> Result<(), ActionError> {
        Ok(())
    }

    fn execute(&self, ctx: ActionCtx, params: Value, input: InputKind) -> BoxFuture<'static, Result<(), ActionError>>;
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
}
