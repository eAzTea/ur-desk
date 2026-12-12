//! Windows-specific actions. Each action registers itself through `register_all`.

mod input;
mod media;

use deck_core::Registry;

pub fn register_all(registry: &mut Registry) {
    media::register(registry);
}
