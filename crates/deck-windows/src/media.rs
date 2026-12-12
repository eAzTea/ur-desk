//! Media key actions.

use crate::input::tap_key;
use deck_core::{Action, ActionCtx, ActionError, Registry};
use deck_core::InputKind;
use futures_util::future::BoxFuture;
use serde_json::Value;
use windows::Win32::UI::Input::KeyboardAndMouse::{VIRTUAL_KEY, VK_MEDIA_PLAY_PAUSE};

struct MediaKey {
    id: &'static str,
    vk: VIRTUAL_KEY,
}

impl Action for MediaKey {
    fn id(&self) -> &'static str {
        self.id
    }

    fn execute(&self, _ctx: ActionCtx, _params: Value, _input: InputKind) -> BoxFuture<'static, Result<(), ActionError>> {
        let vk = self.vk;
        Box::pin(async move {
            tokio::task::spawn_blocking(move || tap_key(vk))
                .await
                .map_err(|e| ActionError::with_detail("internal", e.to_string()))?
                .map_err(|d| ActionError::with_detail("inputBlocked", d))
        })
    }
}

pub fn register(registry: &mut Registry) {
    registry.register(MediaKey { id: "media.playPause", vk: VK_MEDIA_PLAY_PAUSE });
}
