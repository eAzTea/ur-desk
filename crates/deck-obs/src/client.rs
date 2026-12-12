//! Minimal obs-websocket v5 client (OBS Studio 28+). One connection, one request at a time;
//! the connection is opened on demand and reopened when it breaks or the settings change.

use base64::{engine::general_purpose::STANDARD as B64, Engine};
use deck_protocol::model::ObsSettings;
use futures_util::{SinkExt, StreamExt};
use parking_lot::RwLock;
use serde::Serialize;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;
use tokio::net::TcpStream;
use tokio::sync::Mutex;
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::{MaybeTlsStream, WebSocketStream};

type Ws = WebSocketStream<MaybeTlsStream<TcpStream>>;

const TIMEOUT: Duration = Duration::from_secs(5);

pub const OUTPUT_RUNNING: u32 = 500;
pub const OUTPUT_NOT_RUNNING: u32 = 501;
const RESOURCE_NOT_FOUND: u32 = 600;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObsError {
    /// Stable code shown to the phone: `obsUnreachable`, `obsAuth`, `obsNotFound`, `obsNotConfigured`, `obsFailed`.
    pub code: &'static str,
    pub detail: String,
    /// obs-websocket `RequestStatus.code`, 0 when OBS did not answer the request.
    pub status: u32,
}

impl ObsError {
    fn new(code: &'static str, detail: impl Into<String>) -> Self {
        Self { code, detail: detail.into(), status: 0 }
    }
    pub fn not_configured(what: &str) -> Self {
        Self::new("obsNotConfigured", format!("{what} is not set"))
    }
    pub fn not_found(what: &str) -> Self {
        Self::new("obsNotFound", what)
    }
}

impl std::fmt::Display for ObsError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.code, self.detail)
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ObsInfo {
    pub obs_version: String,
    pub websocket_version: String,
    pub current_scene: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SceneList {
    pub current: Option<String>,
    /// In the order OBS shows them (top first).
    pub scenes: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SceneItem {
    pub id: i64,
    pub name: String,
    pub enabled: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Filter {
    pub name: String,
    pub enabled: bool,
}

struct Inner {
    settings: RwLock<(u64, ObsSettings)>,
    conn: Mutex<Option<(u64, Ws)>>,
    next_id: AtomicU64,
}

#[derive(Clone)]
pub struct ObsHandle {
    inner: Arc<Inner>,
}

fn auth_string(password: &str, salt: &str, challenge: &str) -> String {
    let secret = B64.encode(Sha256::digest(format!("{password}{salt}").as_bytes()));
    B64.encode(Sha256::digest(format!("{secret}{challenge}").as_bytes()))
}

async fn next_json(ws: &mut Ws) -> Result<Option<Value>, ObsError> {
    loop {
        let frame = tokio::time::timeout(TIMEOUT, ws.next())
            .await
            .map_err(|_| ObsError::new("obsUnreachable", "OBS did not answer in time"))?;
        match frame {
            Some(Ok(Message::Text(t))) => {
                return serde_json::from_str(t.as_str()).map(Some).map_err(|e| ObsError::new("obsFailed", e.to_string()))
            }
            Some(Ok(Message::Close(_))) | None => return Ok(None),
            Some(Ok(_)) => continue,
            Some(Err(e)) => return Err(ObsError::new("obsUnreachable", e.to_string())),
        }
    }
}

async fn send_json(ws: &mut Ws, v: Value) -> Result<(), ObsError> {
    ws.send(Message::Text(v.to_string().into())).await.map_err(|e| ObsError::new("obsUnreachable", e.to_string()))
}

async fn connect(s: &ObsSettings) -> Result<Ws, ObsError> {
    let host = if s.host.contains(':') && !s.host.starts_with('[') { format!("[{}]", s.host) } else { s.host.clone() };
    let url = format!("ws://{host}:{}", s.port);
    let (mut ws, _) = tokio::time::timeout(TIMEOUT, tokio_tungstenite::connect_async(url))
        .await
        .map_err(|_| ObsError::new("obsUnreachable", "connection timed out"))?
        .map_err(|e| ObsError::new("obsUnreachable", e.to_string()))?;

    let hello = next_json(&mut ws).await?.ok_or_else(|| ObsError::new("obsUnreachable", "closed before hello"))?;
    if hello["op"] != 0 {
        return Err(ObsError::new("obsFailed", "unexpected greeting; is this an obs-websocket server?"));
    }
    let mut identify = json!({ "rpcVersion": 1, "eventSubscriptions": 0 });
    let mut sent_auth = false;
    if let Some(auth) = hello["d"].get("authentication") {
        if s.password.is_empty() {
            return Err(ObsError::new("obsAuth", "OBS needs a password"));
        }
        let salt = auth["salt"].as_str().unwrap_or_default();
        let challenge = auth["challenge"].as_str().unwrap_or_default();
        identify["authentication"] = json!(auth_string(&s.password, salt, challenge));
        sent_auth = true;
    }
    send_json(&mut ws, json!({ "op": 1, "d": identify })).await?;
    match next_json(&mut ws).await {
        Ok(Some(v)) if v["op"] == 2 => Ok(ws),
        Ok(_) if sent_auth => Err(ObsError::new("obsAuth", "OBS rejected the password")),
        Ok(_) => Err(ObsError::new("obsUnreachable", "OBS closed the connection")),
        Err(e) if sent_auth && e.code == "obsUnreachable" => Err(ObsError::new("obsAuth", "OBS rejected the password")),
        Err(e) => Err(e),
    }
}

enum Failure {
    Transport,
    Obs(ObsError),
}

async fn exchange(ws: &mut Ws, id: &str, ty: &str, data: &Value) -> Result<Value, Failure> {
    let mut d = json!({ "requestType": ty, "requestId": id });
    if !data.is_null() {
        d["requestData"] = data.clone();
    }
    send_json(ws, json!({ "op": 6, "d": d })).await.map_err(|_| Failure::Transport)?;
    loop {
        let msg = next_json(ws).await.map_err(|_| Failure::Transport)?.ok_or(Failure::Transport)?;
        if msg["op"] != 7 || msg["d"]["requestId"] != id {
            continue;
        }
        let status = &msg["d"]["requestStatus"];
        if status["result"].as_bool() == Some(true) {
            return Ok(msg["d"].get("responseData").cloned().unwrap_or(Value::Null));
        }
        let code = status["code"].as_u64().unwrap_or(0) as u32;
        let comment = status["comment"].as_str().unwrap_or("request failed").to_string();
        let kind = if code == RESOURCE_NOT_FOUND { "obsNotFound" } else { "obsFailed" };
        return Err(Failure::Obs(ObsError { code: kind, detail: comment, status: code }));
    }
}

impl ObsHandle {
    pub fn new(settings: ObsSettings) -> Self {
        Self { inner: Arc::new(Inner { settings: RwLock::new((0, settings)), conn: Mutex::new(None), next_id: AtomicU64::new(1) }) }
    }

    pub fn settings(&self) -> ObsSettings {
        self.inner.settings.read().1.clone()
    }

    /// Applies new connection settings; the next request reconnects.
    pub fn set_settings(&self, settings: ObsSettings) {
        let mut s = self.inner.settings.write();
        s.0 += 1;
        s.1 = settings;
    }

    /// Sends one request and returns its `responseData` (or `Null`).
    pub async fn request(&self, ty: &str, data: Value) -> Result<Value, ObsError> {
        let id = format!("r{}", self.inner.next_id.fetch_add(1, Ordering::Relaxed));
        let mut conn = self.inner.conn.lock().await;
        for attempt in 0..2 {
            let (generation, settings) = self.inner.settings.read().clone();
            if conn.as_ref().is_some_and(|(g, _)| *g != generation) {
                *conn = None;
            }
            let fresh = conn.is_none();
            if fresh {
                *conn = Some((generation, connect(&settings).await?));
            }
            let (_, ws) = conn.as_mut().expect("connection was just opened");
            match exchange(ws, &id, ty, &data).await {
                Ok(v) => return Ok(v),
                Err(Failure::Obs(e)) => return Err(e),
                Err(Failure::Transport) => {
                    *conn = None;
                    if fresh || attempt == 1 {
                        return Err(ObsError::new("obsUnreachable", "connection to OBS was lost"));
                    }
                }
            }
        }
        Err(ObsError::new("obsUnreachable", "connection to OBS was lost"))
    }

    pub async fn info(&self) -> Result<ObsInfo, ObsError> {
        let v = self.request("GetVersion", Value::Null).await?;
        let current_scene = self.scenes().await.ok().and_then(|s| s.current);
        Ok(ObsInfo {
            obs_version: v["obsVersion"].as_str().unwrap_or_default().into(),
            websocket_version: v["obsWebSocketVersion"].as_str().unwrap_or_default().into(),
            current_scene,
        })
    }

    pub async fn scenes(&self) -> Result<SceneList, ObsError> {
        let v = self.request("GetSceneList", Value::Null).await?;
        let mut scenes: Vec<(i64, String)> = v["scenes"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|s| Some((s["sceneIndex"].as_i64().unwrap_or(0), s["sceneName"].as_str()?.to_string())))
            .collect();
        // obs-websocket lists scenes bottom-up.
        scenes.sort_by_key(|(i, _)| std::cmp::Reverse(*i));
        Ok(SceneList {
            current: v["currentProgramSceneName"].as_str().map(String::from),
            scenes: scenes.into_iter().map(|(_, n)| n).collect(),
        })
    }

    pub async fn scene_items(&self, scene: &str) -> Result<Vec<SceneItem>, ObsError> {
        let v = self.request("GetSceneItemList", json!({ "sceneName": scene })).await?;
        Ok(v["sceneItems"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|i| {
                Some(SceneItem {
                    id: i["sceneItemId"].as_i64()?,
                    name: i["sourceName"].as_str()?.to_string(),
                    enabled: i["sceneItemEnabled"].as_bool().unwrap_or(true),
                })
            })
            .collect())
    }

    pub async fn inputs(&self) -> Result<Vec<String>, ObsError> {
        let v = self.request("GetInputList", Value::Null).await?;
        Ok(v["inputs"].as_array().into_iter().flatten().filter_map(|i| i["inputName"].as_str().map(String::from)).collect())
    }

    pub async fn filters(&self, source: &str) -> Result<Vec<Filter>, ObsError> {
        let v = self.request("GetSourceFilterList", json!({ "sourceName": source })).await?;
        Ok(v["filters"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|f| {
                Some(Filter { name: f["filterName"].as_str()?.to_string(), enabled: f["filterEnabled"].as_bool().unwrap_or(true) })
            })
            .collect())
    }

    pub async fn hotkeys(&self) -> Result<Vec<String>, ObsError> {
        let v = self.request("GetHotkeyList", Value::Null).await?;
        Ok(v["hotkeys"].as_array().into_iter().flatten().filter_map(|h| h.as_str().map(String::from)).collect())
    }
}
