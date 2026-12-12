//! Windows-specific actions. Each module registers its actions through `register_all`.

mod input;
mod keys;
mod sources;
mod system;

pub use sources::{list as list_source, Choice};

use deck_core::{ActionError, Registry};
use futures_util::future::BoxFuture;

pub fn register_all(registry: &mut Registry) {
    keys::register(registry);
    system::register(registry);
}

/// Runs blocking Win32 work off the async runtime threads.
pub(crate) fn blocking<F>(f: F) -> BoxFuture<'static, Result<(), ActionError>>
where
    F: FnOnce() -> Result<(), ActionError> + Send + 'static,
{
    Box::pin(async move {
        tokio::task::spawn_blocking(f)
            .await
            .map_err(|e| ActionError::with_detail("internal", e.to_string()))?
    })
}
