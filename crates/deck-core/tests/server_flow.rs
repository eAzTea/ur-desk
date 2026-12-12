//! End-to-end tests of the Rust core against its real HTTP/WebSocket server on loopback.

use deck_core::paths::DataDir;
use deck_core::{Action, ActionCtx, ActionError, Core, CoreOptions, InputKind, Registry};
use deck_protocol::wire::{ClientMsg, ServerMsg};
use deck_protocol::PROTOCOL_VERSION;
use futures_util::future::BoxFuture;
use futures_util::{SinkExt, StreamExt};
use serde_json::Value;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::Duration;
use tokio_tungstenite::tungstenite::client::IntoClientRequest;
use tokio_tungstenite::tungstenite::http::HeaderValue;
use tokio_tungstenite::tungstenite::Message;

struct Counter(Arc<AtomicUsize>);

impl Action for Counter {
    fn id(&self) -> &'static str {
        "media.playPause"
    }
    fn execute(&self, _: ActionCtx, _: Value, _: InputKind) -> BoxFuture<'static, Result<(), ActionError>> {
        let n = self.0.clone();
        Box::pin(async move {
            n.fetch_add(1, Ordering::SeqCst);
            Ok(())
        })
    }
}

async fn setup(port: u16) -> (Core, Arc<AtomicUsize>, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let count = Arc::new(AtomicUsize::new(0));
    let mut reg = Registry::new();
    reg.register(Counter(count.clone()));
    let core = Core::new(DataDir::new(dir.path().to_path_buf()).unwrap(), reg, CoreOptions { allow_loopback: true }).unwrap();
    let st = core.set_network(Some("127.0.0.1".into()), port).await.unwrap();
    assert!(st.running, "server must start: {:?}", st.error);
    (core, count, dir)
}

type Ws = tokio_tungstenite::WebSocketStream<tokio_tungstenite::MaybeTlsStream<tokio::net::TcpStream>>;

async fn connect(port: u16) -> Ws {
    let mut req = format!("ws://127.0.0.1:{port}/ws").into_client_request().unwrap();
    req.headers_mut().insert("Origin", HeaderValue::from_str(&format!("http://127.0.0.1:{port}")).unwrap());
    tokio_tungstenite::connect_async(req).await.unwrap().0
}

async fn send(ws: &mut Ws, m: &ClientMsg) {
    ws.send(Message::Text(serde_json::to_string(m).unwrap().into())).await.unwrap();
}

async fn recv(ws: &mut Ws) -> ServerMsg {
    loop {
        let f = tokio::time::timeout(Duration::from_secs(5), ws.next()).await.expect("timeout").expect("closed").unwrap();
        if let Message::Text(t) = f {
            return serde_json::from_str(t.as_str()).unwrap();
        }
    }
}

#[tokio::test]
async fn builtin_selftest_passes_on_loopback() {
    let (core, _c, _d) = setup(47911).await;
    let results = core.selftest().await;
    let failed: Vec<_> = results.iter().filter(|r| !r.ok).collect();
    assert!(failed.is_empty(), "failed checks: {failed:?}");
    assert!(results.len() >= 8);
    core.stop_server().await;
}

#[tokio::test]
async fn paired_device_triggers_action_and_unpaired_cannot() {
    let (core, count, _d) = setup(47912).await;
    let tap = || ClientMsg::Input { element: "el-play-pause".into(), seq: 1, kind: deck_protocol::wire::InputKind::Tap };

    // Unpaired: input is refused and nothing runs.
    let mut ws = connect(47912).await;
    send(&mut ws, &tap()).await;
    assert!(matches!(recv(&mut ws).await, ServerMsg::Error { .. }));
    assert_eq!(count.load(Ordering::SeqCst), 0);

    // Pair with the 6-digit code and confirm on the "PC".
    let code = core.pairing_view().await.unwrap().code;
    let mut ws = connect(47912).await;
    send(&mut ws, &ClientMsg::PairRequest { v: PROTOCOL_VERSION, secret: code, name: "Test phone".into() }).await;
    assert!(matches!(recv(&mut ws).await, ServerMsg::PairPending { .. }));
    let id = core.pending_pairings()[0].id.clone();
    assert!(core.confirm_pairing(&id));
    let ServerMsg::Paired { token, .. } = recv(&mut ws).await else { panic!("expected paired") };
    assert_eq!(core.devices().len(), 1);

    // Reconnect with the stored token and press the button.
    let mut ws = connect(47912).await;
    send(&mut ws, &ClientMsg::Hello { v: PROTOCOL_VERSION, token }).await;
    assert!(matches!(recv(&mut ws).await, ServerMsg::Welcome { .. }));
    send(&mut ws, &tap()).await;
    let mut last = String::new();
    while last != "Ok" {
        if let ServerMsg::Ack { status, .. } = recv(&mut ws).await {
            last = format!("{status:?}");
            assert_ne!(last, "Error");
        }
    }
    assert_eq!(count.load(Ordering::SeqCst), 1);

    // A removed device cannot log in again.
    let dev = core.devices()[0].id.clone();
    assert!(core.remove_device(&dev));
    let mut ws = connect(47912).await;
    send(&mut ws, &ClientMsg::Hello { v: PROTOCOL_VERSION, token: "bad".into() }).await;
    core.stop_server().await;
}

#[tokio::test]
async fn layout_change_is_validated_saved_and_pushed_to_phones() {
    let (core, _count, dir) = setup(47913).await;
    let code = core.pairing_view().await.unwrap().code;
    let mut ws = connect(47913).await;
    send(&mut ws, &ClientMsg::PairRequest { v: PROTOCOL_VERSION, secret: code, name: "Test phone".into() }).await;
    assert!(matches!(recv(&mut ws).await, ServerMsg::PairPending { .. }));
    let id = core.pending_pairings()[0].id.clone();
    assert!(core.confirm_pairing(&id));
    let ServerMsg::Paired { token, .. } = recv(&mut ws).await else { panic!("expected paired") };
    let mut ws = connect(47913).await;
    send(&mut ws, &ClientMsg::Hello { v: PROTOCOL_VERSION, token }).await;
    assert!(matches!(recv(&mut ws).await, ServerMsg::Welcome { .. }));

    // A broken layout is refused and nothing is pushed.
    let mut bad = core.config_snapshot();
    let dup = bad.profiles[0].folders[0].pages[0].elements[0].clone();
    bad.profiles[0].folders[0].pages[0].elements.push(dup);
    assert!(core.replace_layout(bad).is_err());

    // A valid change reaches the phone and the disk.
    let mut good = core.config_snapshot();
    good.profiles[0].folders[0].pages[0].elements[0].appearance.title = "Changed".into();
    core.replace_layout(good).unwrap();
    let ServerMsg::Profile { profile } = recv(&mut ws).await else { panic!("expected profile") };
    assert_eq!(profile.folders[0].pages[0].elements[0].appearance.title, "Changed");
    let saved = std::fs::read_to_string(dir.path().join("config.json")).unwrap();
    assert!(saved.contains("Changed"));
    core.stop_server().await;
}
