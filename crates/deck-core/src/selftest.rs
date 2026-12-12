//! Built-in self-test: exercises the real server over a real WebSocket from inside the app.
//! It proves the server, pairing, authentication and Origin/Host protection work. It cannot prove
//! that the Windows Firewall lets a phone in, because it connects from this PC.

use crate::core::Core;
use crate::views::CheckResult;
use deck_protocol::wire::{ClientMsg, InputKind, ServerMsg};
use deck_protocol::PROTOCOL_VERSION;
use futures_util::{SinkExt, StreamExt};
use std::net::SocketAddr;
use std::time::{Duration, Instant};
use tokio::net::TcpStream;
use tokio_tungstenite::tungstenite::client::IntoClientRequest;
use tokio_tungstenite::tungstenite::http::HeaderValue;
use tokio_tungstenite::tungstenite::{Error as WsError, Message};
use tokio_tungstenite::{MaybeTlsStream, WebSocketStream};

type Ws = WebSocketStream<MaybeTlsStream<TcpStream>>;

const STEP_TIMEOUT: Duration = Duration::from_secs(4);
const PING_ROUNDS: usize = 20;

fn check(id: &str, ok: bool, detail: impl Into<Option<String>>) -> CheckResult {
    CheckResult { id: id.into(), ok, detail: detail.into() }
}

async fn connect(addr: SocketAddr, origin: Option<&str>, host: Option<&str>) -> Result<Ws, WsError> {
    let mut req = format!("ws://{addr}/ws").into_client_request()?;
    if let Some(o) = origin {
        req.headers_mut().insert("Origin", HeaderValue::from_str(o).expect("valid header"));
    }
    if let Some(h) = host {
        req.headers_mut().insert("Host", HeaderValue::from_str(h).expect("valid header"));
    }
    let (ws, _) = tokio::time::timeout(STEP_TIMEOUT, tokio_tungstenite::connect_async(req))
        .await
        .map_err(|_| WsError::Io(std::io::Error::new(std::io::ErrorKind::TimedOut, "connect timed out")))??;
    Ok(ws)
}

fn is_forbidden(r: &Result<Ws, WsError>) -> bool {
    matches!(r, Err(WsError::Http(resp)) if resp.status().as_u16() == 403)
}

async fn send(ws: &mut Ws, msg: &ClientMsg) -> bool {
    let text = serde_json::to_string(msg).expect("serializable");
    ws.send(Message::Text(text.into())).await.is_ok()
}

async fn recv(ws: &mut Ws) -> Option<ServerMsg> {
    loop {
        let frame = tokio::time::timeout(STEP_TIMEOUT, ws.next()).await.ok()??.ok()?;
        match frame {
            Message::Text(t) => return serde_json::from_str(t.as_str()).ok(),
            Message::Close(_) => return None,
            _ => continue,
        }
    }
}

pub async fn run(core: &Core) -> Vec<CheckResult> {
    let mut out = Vec::new();
    let Some(addr) = core.server_addr().await else {
        return vec![check("serverRunning", false, None)];
    };
    out.push(check("serverRunning", true, addr.to_string()));
    let origin = format!("http://{addr}");

    // 1. Reachable with a legitimate origin.
    match connect(addr, Some(&origin), None).await {
        Ok(_) => out.push(check("reachable", true, None)),
        Err(e) => {
            out.push(check("reachable", false, e.to_string()));
            return out;
        }
    }

    // 2./3. Foreign Origin and foreign Host are refused.
    let r = connect(addr, Some("http://evil.example"), None).await;
    out.push(check("foreignOrigin", is_forbidden(&r), None));
    let evil_host = format!("evil.example:{}", addr.port());
    let r = connect(addr, Some(&origin), Some(&evil_host)).await;
    out.push(check("foreignHost", is_forbidden(&r), None));

    // 4. Input without authentication is refused.
    let unauth = async {
        let mut ws = connect(addr, Some(&origin), None).await.ok()?;
        send(&mut ws, &ClientMsg::Input { element: "x".into(), seq: 1, kind: InputKind::Tap }).await;
        match recv(&mut ws).await {
            Some(ServerMsg::Error { code }) if code == "unauthorized" => Some(true),
            _ => Some(false),
        }
    }
    .await
    .unwrap_or(false);
    out.push(check("unauthenticatedRejected", unauth, None));

    // 5. A wrong device token is refused.
    let bad_token = async {
        let mut ws = connect(addr, Some(&origin), None).await.ok()?;
        send(&mut ws, &ClientMsg::Hello { v: PROTOCOL_VERSION, token: "0".repeat(64) }).await;
        match recv(&mut ws).await {
            Some(ServerMsg::Error { code }) if code == "unauthorized" => Some(true),
            _ => Some(false),
        }
    }
    .await
    .unwrap_or(false);
    out.push(check("wrongTokenRejected", bad_token, None));

    // 6. Full pairing with confirmation, token login and a welcome that leaks no actions.
    let secret = core.issue_hidden_pairing_secret();
    let mut paired_device: Option<String> = None;
    let mut session: Option<Ws> = None;
    let pairing = async {
        let mut ws = connect(addr, Some(&origin), None).await.ok()?;
        send(&mut ws, &ClientMsg::PairRequest { v: PROTOCOL_VERSION, secret, name: "Selftest".into() }).await;
        match recv(&mut ws).await {
            Some(ServerMsg::PairPending { .. }) => {}
            _ => return None,
        }
        if !core.confirm_internal_pairing() {
            return None;
        }
        let token = match recv(&mut ws).await {
            Some(ServerMsg::Paired { token, .. }) => token,
            _ => return None,
        };
        send(&mut ws, &ClientMsg::Hello { v: PROTOCOL_VERSION, token }).await;
        match recv(&mut ws).await {
            Some(ServerMsg::Welcome { device_id, profile, .. }) => {
                let json = serde_json::to_string(&profile).ok()?;
                let leaks = json.contains("bindings") || json.contains("params") || json.contains("action");
                Some((ws, device_id, leaks))
            }
            _ => None,
        }
    }
    .await;
    match pairing {
        Some((ws, device_id, leaks)) => {
            out.push(check("pairing", true, None));
            out.push(check("noCommandsOnPhone", !leaks, None));
            paired_device = Some(device_id);
            session = Some(ws);
        }
        None => out.push(check("pairing", false, None)),
    }

    // 7. Round-trip latency over the authenticated socket.
    if let Some(ws) = session.as_mut() {
        let mut samples = Vec::with_capacity(PING_ROUNDS);
        let mut ok = true;
        for n in 0..PING_ROUNDS as u64 {
            let t = Instant::now();
            if !send(ws, &ClientMsg::Ping { n }).await {
                ok = false;
                break;
            }
            match recv(ws).await {
                Some(ServerMsg::Pong { n: back }) if back == n => samples.push(t.elapsed().as_secs_f64() * 1000.0),
                _ => {
                    ok = false;
                    break;
                }
            }
        }
        if ok && !samples.is_empty() {
            samples.sort_by(|a, b| a.total_cmp(b));
            let median = samples[samples.len() / 2];
            let worst = samples[samples.len() - 1];
            out.push(check("roundTrip", median < 50.0, format!("median {median:.2} ms, max {worst:.2} ms")));
        } else {
            out.push(check("roundTrip", false, None));
        }
    }

    drop(session);
    if let Some(id) = paired_device {
        core.remove_device_silently(&id);
    }
    out
}
