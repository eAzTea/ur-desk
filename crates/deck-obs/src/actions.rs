//! OBS actions. Parameters are plain strings; names refer to scenes, sources, inputs and filters in OBS.
//! A source action without a scene follows the scene that is live in OBS.

use crate::client::{ObsError, ObsHandle, OUTPUT_NOT_RUNNING, OUTPUT_RUNNING};
use deck_core::{Action, ActionCtx, ActionError, ActionInfo, InputKind, Registry};
use futures_util::future::BoxFuture;
use serde_json::{json, Value};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Toggle,
    On,
    Off,
}

#[derive(Clone, Copy)]
enum Op {
    SceneSwitch,
    SceneStep(i32),
    Source(Mode),
    Mute(Mode),
    Filter(Mode),
    Stream(Mode),
    Record(Mode),
    RecordPause,
    VirtualCam(Mode),
    ReplayToggle,
    ReplaySave,
    StudioToggle,
    Transition,
    Hotkey,
}

struct ObsAction {
    id: &'static str,
    op: Op,
    obs: ObsHandle,
}

/// Every action id with the operation behind it. The editor's catalog (apps/desktop/ui/editor.js)
/// describes the parameters of the same ids.
fn catalog() -> Vec<(&'static str, Op)> {
    use Mode::*;
    use Op::*;
    vec![
        ("obs.scene.switch", SceneSwitch),
        ("obs.scene.next", SceneStep(1)),
        ("obs.scene.previous", SceneStep(-1)),
        ("obs.source.toggle", Source(Toggle)),
        ("obs.source.show", Source(On)),
        ("obs.source.hide", Source(Off)),
        ("obs.mute.toggle", Mute(Toggle)),
        ("obs.mute.on", Mute(On)),
        ("obs.mute.off", Mute(Off)),
        ("obs.filter.toggle", Filter(Toggle)),
        ("obs.filter.on", Filter(On)),
        ("obs.filter.off", Filter(Off)),
        ("obs.stream.toggle", Stream(Toggle)),
        ("obs.stream.start", Stream(On)),
        ("obs.stream.stop", Stream(Off)),
        ("obs.record.toggle", Record(Toggle)),
        ("obs.record.start", Record(On)),
        ("obs.record.stop", Record(Off)),
        ("obs.record.pause", RecordPause),
        ("obs.virtualcam.toggle", VirtualCam(Toggle)),
        ("obs.virtualcam.start", VirtualCam(On)),
        ("obs.virtualcam.stop", VirtualCam(Off)),
        ("obs.replay.toggle", ReplayToggle),
        ("obs.replay.save", ReplaySave),
        ("obs.studio.toggle", StudioToggle),
        ("obs.studio.transition", Transition),
        ("obs.hotkey", Hotkey),
    ]
}

pub fn register(registry: &mut Registry, obs: &ObsHandle) {
    for (id, op) in catalog() {
        registry.register(ObsAction { id, op, obs: obs.clone() });
    }
}

const MAX_TEXT: usize = 256;
const PARAM_KEYS: &[&str] = &["scene", "source", "input", "filter", "hotkey"];

fn text(params: &Value, key: &str) -> Option<String> {
    params.get(key).and_then(Value::as_str).map(str::trim).filter(|s| !s.is_empty()).map(String::from)
}

fn required(params: &Value, key: &str) -> Result<String, ObsError> {
    text(params, key).ok_or_else(|| ObsError::not_configured(key))
}

fn to_action_error(e: ObsError) -> ActionError {
    ActionError::with_detail(e.code, e.detail)
}

/// Starting a running output or stopping an idle one is not a failure.
fn settled(r: Result<Value, ObsError>) -> Result<(), ObsError> {
    match r {
        Ok(_) => Ok(()),
        Err(e) if e.status == OUTPUT_RUNNING || e.status == OUTPUT_NOT_RUNNING => Ok(()),
        Err(e) => Err(e),
    }
}

impl ObsAction {
    async fn run(obs: ObsHandle, op: Op, params: Value) -> Result<(), ObsError> {
        match op {
            Op::SceneSwitch => {
                let scene = required(&params, "scene")?;
                obs.request("SetCurrentProgramScene", json!({ "sceneName": scene })).await?;
            }
            Op::SceneStep(dir) => {
                let list = obs.scenes().await?;
                if list.scenes.is_empty() {
                    return Err(ObsError::not_found("no scenes"));
                }
                let n = list.scenes.len() as i32;
                let cur = list.current.and_then(|c| list.scenes.iter().position(|s| *s == c)).map_or(if dir > 0 { -1 } else { 0 }, |i| i as i32);
                let next = &list.scenes[((cur + dir).rem_euclid(n)) as usize];
                obs.request("SetCurrentProgramScene", json!({ "sceneName": next })).await?;
            }
            Op::Source(mode) => {
                let source = required(&params, "source")?;
                let scene = match text(&params, "scene") {
                    Some(s) => s,
                    None => obs.scenes().await?.current.ok_or_else(|| ObsError::not_found("no current scene"))?,
                };
                let item = obs.request("GetSceneItemId", json!({ "sceneName": scene, "sourceName": source })).await?;
                let item_id = item["sceneItemId"].as_i64().ok_or_else(|| ObsError::not_found(&source))?;
                let enabled = match mode {
                    Mode::On => true,
                    Mode::Off => false,
                    Mode::Toggle => {
                        let cur = obs.request("GetSceneItemEnabled", json!({ "sceneName": scene, "sceneItemId": item_id })).await?;
                        !cur["sceneItemEnabled"].as_bool().unwrap_or(false)
                    }
                };
                obs.request(
                    "SetSceneItemEnabled",
                    json!({ "sceneName": scene, "sceneItemId": item_id, "sceneItemEnabled": enabled }),
                )
                .await?;
            }
            Op::Mute(mode) => {
                let input = required(&params, "input")?;
                match mode {
                    Mode::Toggle => obs.request("ToggleInputMute", json!({ "inputName": input })).await?,
                    m => obs.request("SetInputMute", json!({ "inputName": input, "inputMuted": m == Mode::On })).await?,
                };
            }
            Op::Filter(mode) => {
                let source = required(&params, "source")?;
                let filter = required(&params, "filter")?;
                let enabled = match mode {
                    Mode::On => true,
                    Mode::Off => false,
                    Mode::Toggle => {
                        let cur = obs.request("GetSourceFilter", json!({ "sourceName": source, "filterName": filter })).await?;
                        !cur["filterEnabled"].as_bool().unwrap_or(false)
                    }
                };
                obs.request(
                    "SetSourceFilterEnabled",
                    json!({ "sourceName": source, "filterName": filter, "filterEnabled": enabled }),
                )
                .await?;
            }
            Op::Stream(m) => settled(obs.request(output_request("Stream", m), Value::Null).await)?,
            Op::Record(m) => settled(obs.request(output_request("Record", m), Value::Null).await)?,
            Op::VirtualCam(m) => settled(obs.request(output_request("VirtualCam", m), Value::Null).await)?,
            Op::RecordPause => {
                obs.request("ToggleRecordPause", Value::Null).await?;
            }
            Op::ReplayToggle => {
                obs.request("ToggleReplayBuffer", Value::Null).await?;
            }
            Op::ReplaySave => {
                obs.request("SaveReplayBuffer", Value::Null).await?;
            }
            Op::StudioToggle => {
                let cur = obs.request("GetStudioModeEnabled", Value::Null).await?;
                let on = !cur["studioModeEnabled"].as_bool().unwrap_or(false);
                obs.request("SetStudioModeEnabled", json!({ "studioModeEnabled": on })).await?;
            }
            Op::Transition => {
                obs.request("TriggerStudioModeTransition", Value::Null).await?;
            }
            Op::Hotkey => {
                let name = required(&params, "hotkey")?;
                obs.request("TriggerHotkeyByName", json!({ "hotkeyName": name })).await?;
            }
        }
        Ok(())
    }
}

fn output_request(what: &str, mode: Mode) -> &'static str {
    match (what, mode) {
        ("Stream", Mode::Toggle) => "ToggleStream",
        ("Stream", Mode::On) => "StartStream",
        ("Stream", Mode::Off) => "StopStream",
        ("Record", Mode::Toggle) => "ToggleRecord",
        ("Record", Mode::On) => "StartRecord",
        ("Record", Mode::Off) => "StopRecord",
        (_, Mode::Toggle) => "ToggleVirtualCam",
        (_, Mode::On) => "StartVirtualCam",
        (_, Mode::Off) => "StopVirtualCam",
    }
}

impl Action for ObsAction {
    fn id(&self) -> &'static str {
        self.id
    }

    /// The parameter pickers need live data from OBS (a source depends on the scene), so the editor
    /// renders them itself (apps/desktop/ui/obs.js); the catalog only places the action in the palette.
    fn info(&self) -> ActionInfo {
        let icon = match self.id {
            "obs.scene.switch" | "obs.studio.toggle" => "scene",
            "obs.scene.next" | "obs.studio.transition" => "next",
            "obs.scene.previous" => "previous",
            "obs.source.toggle" | "obs.source.show" => "eye",
            "obs.source.hide" => "eye-off",
            "obs.mute.toggle" | "obs.mute.off" => "mic",
            "obs.mute.on" => "mic-off",
            "obs.stream.toggle" | "obs.stream.start" => "broadcast",
            "obs.stream.stop" | "obs.record.stop" | "obs.virtualcam.stop" => "stop",
            "obs.record.toggle" | "obs.record.start" => "record",
            "obs.record.pause" => "pause",
            "obs.virtualcam.toggle" | "obs.virtualcam.start" => "camera",
            "obs.replay.toggle" | "obs.replay.save" => "replay",
            _ => "star",
        };
        ActionInfo::new(self.id, "obs", icon)
    }

    /// Only rejects wrong types and absurd lengths. Missing names are reported when the button is
    /// pressed, so a half-configured button can still be saved by the editor.
    fn validate(&self, params: &Value) -> Result<(), ActionError> {
        if !(params.is_object() || params.is_null()) {
            return Err(ActionError::with_detail("invalidParams", "params must be an object"));
        }
        for key in PARAM_KEYS {
            match params.get(key) {
                None | Some(Value::Null) => {}
                Some(Value::String(s)) if s.chars().count() <= MAX_TEXT => {}
                Some(_) => return Err(ActionError::with_detail("invalidParams", format!("{key} must be text of up to {MAX_TEXT} characters"))),
            }
        }
        Ok(())
    }

    fn execute(&self, _ctx: ActionCtx, params: Value, _input: InputKind) -> BoxFuture<'static, Result<(), ActionError>> {
        let obs = self.obs.clone();
        let op = self.op;
        Box::pin(async move { Self::run(obs, op, params).await.map_err(to_action_error) })
    }
}
