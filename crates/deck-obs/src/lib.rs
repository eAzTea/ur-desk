//! OBS Studio control through obs-websocket 5: scene switching, showing/hiding sources, audio,
//! recording, streaming and more. `register_all` adds the actions to the registry.

mod actions;
mod client;

pub use client::{Filter, ObsError, ObsHandle, ObsInfo, SceneItem, SceneList};

use deck_core::Registry;

pub fn register_all(registry: &mut Registry, obs: &ObsHandle) {
    actions::register(registry, obs);
}
