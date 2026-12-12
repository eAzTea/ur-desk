//! Core of the macro deck: model persistence, pairing/auth, action registry and the phone server.

pub mod actions;
pub mod brand;
pub mod core;
pub mod devices;
pub mod error;
pub mod firewall;
pub mod hub;
pub mod net;
pub mod pairing;
pub mod paths;
pub mod selftest;
pub mod server;
pub mod storage;
pub mod util;
pub mod views;

pub use crate::core::{Core, CoreEvent, CoreOptions};
pub use actions::{
    param_int, param_str, param_str_opt, Action, ActionCtx, ActionError, ActionInfo, FieldKind, FieldSpec, Registry,
};
pub use deck_protocol::wire::InputKind;
