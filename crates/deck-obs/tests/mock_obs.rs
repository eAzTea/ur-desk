//! Runs the OBS actions against a small in-process obs-websocket 5 server.

use base64::{engine::general_purpose::STANDARD as B64, Engine};
use deck_core::{ActionCtx, InputKind, Registry};
use deck_obs::{register_all, ObsHandle};
use deck_protocol::model::ObsSettings;
use futures_util::{SinkExt, StreamExt};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::sync::{Arc, Mutex};
use tokio::net::TcpListener;
use tokio_tungstenite::tungstenite::Message;

const PASSWORD: &str = "secret";
const SALT: &str = "lM1GncleQOaCu9lT1yeUZhFYnqhsLLP1G5lAGo3ixaI=";
const CHALLENGE: &str = "+IxH4CnCiqpX1rM9scsNynZzbOe4KhDeYcTNS3PDaeY=";

#[derive(Default)]
struct State {
    scene: String,
    item_enabled: bool,
    requests: Vec<(String, Value)>,
}

async fn serve(listener: TcpListener, state: Arc<Mutex<State>>) {
    loop {
        let Ok((tcp, _)) = listener.accept().await else { return };
        let state = state.clone();
        tokio::spawn(async move {
            let mut ws = tokio_tungstenite::accept_async(tcp).await.unwrap();
            let hello = json!({ "op": 0, "d": { "obsWebSocketVersion": "5.5.0", "rpcVersion": 1,
                "authentication": { "challenge": CHALLENGE, "salt": SALT } } });
            ws.send(Message::Text(hello.to_string().into())).await.unwrap();
            let Some(Ok(Message::Text(t))) = ws.next().await else { return };
            let identify: Value = serde_json::from_str(t.as_str()).unwrap();
            let secret = B64.encode(Sha256::digest(format!("{PASSWORD}{SALT}")));
            let expected = B64.encode(Sha256::digest(format!("{secret}{CHALLENGE}")));
            if identify["d"]["authentication"] != expected.as_str() {
                let _ = ws.close(None).await;
                return;
            }
            ws.send(Message::Text(json!({ "op": 2, "d": { "negotiatedRpcVersion": 1 } }).to_string().into())).await.unwrap();
            while let Some(Ok(Message::Text(t))) = ws.next().await {
                let msg: Value = serde_json::from_str(t.as_str()).unwrap();
                let d = &msg["d"];
                let ty = d["requestType"].as_str().unwrap().to_string();
                let data = d["requestData"].clone();
                let (ok, code, resp) = {
                    let mut st = state.lock().unwrap();
                    st.requests.push((ty.clone(), data.clone()));
                    match ty.as_str() {
                        "GetSceneList" => (
                            true, 100,
                            json!({ "currentProgramSceneName": st.scene, "scenes": [
                                { "sceneIndex": 0, "sceneName": "Chat" }, { "sceneIndex": 1, "sceneName": "Game" } ] }),
                        ),
                        "SetCurrentProgramScene" => {
                            st.scene = data["sceneName"].as_str().unwrap().into();
                            (true, 100, Value::Null)
                        }
                        "GetSceneItemId" if data["sourceName"] == "Webcam" => (true, 100, json!({ "sceneItemId": 7 })),
                        "GetSceneItemId" => (false, 600, Value::Null),
                        "GetSceneItemEnabled" => (true, 100, json!({ "sceneItemEnabled": st.item_enabled })),
                        "SetSceneItemEnabled" => {
                            st.item_enabled = data["sceneItemEnabled"].as_bool().unwrap();
                            (true, 100, Value::Null)
                        }
                        "StartRecord" => (false, 500, Value::Null),
                        _ => (false, 204, Value::Null),
                    }
                };
                let mut reply = json!({ "op": 7, "d": { "requestType": ty, "requestId": d["requestId"],
                    "requestStatus": { "result": ok, "code": code, "comment": "x" } } });
                if !resp.is_null() {
                    reply["d"]["responseData"] = resp;
                }
                ws.send(Message::Text(reply.to_string().into())).await.unwrap();
            }
        });
    }
}

struct Fixture {
    registry: Registry,
    obs: ObsHandle,
    state: Arc<Mutex<State>>,
}

async fn fixture(password: &str) -> Fixture {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let state = Arc::new(Mutex::new(State { scene: "Chat".into(), ..Default::default() }));
    tokio::spawn(serve(listener, state.clone()));
    let obs = ObsHandle::new(ObsSettings { host: "127.0.0.1".into(), port, password: password.into() });
    let mut registry = Registry::new();
    register_all(&mut registry, &obs);
    Fixture { registry, obs, state }
}

async fn press(f: &Fixture, id: &str, params: Value) -> Result<(), String> {
    let action = f.registry.get(id).unwrap();
    action
        .execute(ActionCtx { device_id: "d".into() }, params, InputKind::Tap)
        .await
        .map_err(|e| e.code)
}

#[tokio::test]
async fn switches_scenes_and_steps_through_them() {
    let f = fixture(PASSWORD).await;
    press(&f, "obs.scene.switch", json!({ "scene": "Game" })).await.unwrap();
    assert_eq!(f.state.lock().unwrap().scene, "Game");
    // UI order is Game, Chat; stepping forward from the last scene wraps to the first.
    press(&f, "obs.scene.next", json!({})).await.unwrap();
    assert_eq!(f.state.lock().unwrap().scene, "Chat");
    press(&f, "obs.scene.previous", json!({})).await.unwrap();
    assert_eq!(f.state.lock().unwrap().scene, "Game");
    assert_eq!(press(&f, "obs.scene.switch", json!({})).await, Err("obsNotConfigured".into()));
}

#[tokio::test]
async fn shows_hides_and_toggles_sources_in_the_live_scene() {
    let f = fixture(PASSWORD).await;
    press(&f, "obs.source.show", json!({ "source": "Webcam" })).await.unwrap();
    assert!(f.state.lock().unwrap().item_enabled);
    press(&f, "obs.source.toggle", json!({ "scene": "Game", "source": "Webcam" })).await.unwrap();
    assert!(!f.state.lock().unwrap().item_enabled);
    press(&f, "obs.source.toggle", json!({ "source": "Webcam" })).await.unwrap();
    assert!(f.state.lock().unwrap().item_enabled);
    assert_eq!(press(&f, "obs.source.hide", json!({ "source": "Nope" })).await, Err("obsNotFound".into()));
    let reqs = f.state.lock().unwrap().requests.clone();
    let set: Vec<_> = reqs.iter().filter(|(t, _)| t == "SetSceneItemEnabled").collect();
    assert_eq!(set.len(), 3);
    assert_eq!(set[1].1["sceneName"], "Game");
}

#[tokio::test]
async fn already_running_output_is_not_an_error() {
    let f = fixture(PASSWORD).await;
    press(&f, "obs.record.start", json!({})).await.unwrap();
    assert_eq!(press(&f, "obs.hotkey", json!({ "hotkey": "X" })).await, Err("obsFailed".into()));
}

#[tokio::test]
async fn reports_wrong_password_and_reconnects_after_settings_change() {
    let f = fixture("wrong").await;
    assert_eq!(press(&f, "obs.record.start", json!({})).await, Err("obsAuth".into()));
    let mut s = f.obs.settings();
    s.password = PASSWORD.into();
    f.obs.set_settings(s);
    press(&f, "obs.record.start", json!({})).await.unwrap();
    assert_eq!(f.obs.scenes().await.unwrap().scenes, vec!["Game", "Chat"]);
}

#[tokio::test]
async fn unreachable_obs_gives_a_stable_code() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    drop(listener);
    let obs = ObsHandle::new(ObsSettings { host: "127.0.0.1".into(), port, password: String::new() });
    assert_eq!(obs.info().await.unwrap_err().code, "obsUnreachable");
}

#[tokio::test]
async fn rejects_non_text_parameters() {
    let f = fixture(PASSWORD).await;
    let a = f.registry.get("obs.source.toggle").unwrap();
    assert!(a.validate(&json!({ "source": 5 })).is_err());
    assert!(a.validate(&json!({ "source": "Cam" })).is_ok());
    assert!(a.validate(&json!({})).is_ok());
}
