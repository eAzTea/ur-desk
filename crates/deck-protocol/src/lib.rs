//! Wire protocol and persisted data model shared by the core and (via fixtures) the TypeScript side.

pub mod model;
pub mod wire;

/// Version of the phone <-> PC WebSocket protocol.
pub const PROTOCOL_VERSION: u32 = 1;
