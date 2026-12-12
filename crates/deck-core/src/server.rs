//! Embedded HTTP + WebSocket server for the phone web app.
//!
//! Only the static mobile bundle and `/ws` are served. There is no editor API here: the editor talks to
//! the core through Tauri IPC and is therefore unreachable from the network.

use crate::actions::ActionCtx;
use crate::core::Core;
use crate::error::ServerError;
use crate::hub::Out;
use crate::pairing::Decision;
use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::extract::{ConnectInfo, Request, State};
use axum::http::{header, HeaderMap, HeaderValue, StatusCode, Uri};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::serve::ListenerExt;
use axum::Router;
use deck_protocol::wire::{AckStatus, ClientMsg, ServerMsg};
use deck_protocol::PROTOCOL_VERSION;
use rust_embed::RustEmbed;
use std::net::{IpAddr, SocketAddr};
use std::time::Duration;
use tokio::sync::{mpsc, oneshot, watch};
use tokio::time::Instant;

#[derive(RustEmbed)]
#[folder = "../../apps/mobile/dist"]
struct MobileAssets;

const MAX_MESSAGE_BYTES: usize = 16 * 1024;
const MAX_MESSAGES_PER_SECOND: u32 = 200;
const AUTH_TIMEOUT: Duration = Duration::from_secs(5);
const PAIR_WAIT: Duration = Duration::from_secs(65);
const POST_PAIR_HELLO_TIMEOUT: Duration = Duration::from_secs(30);

#[derive(Clone)]
struct AppState {
    core: Core,
    port: u16,
    shutdown: watch::Receiver<bool>,
}

pub struct ServerHandle {
    pub addr: SocketAddr,
    shutdown: watch::Sender<bool>,
    join: tokio::task::JoinHandle<()>,
}

impl ServerHandle {
    pub async fn stop(self) {
        let _ = self.shutdown.send(true);
        let mut join = self.join;
        if tokio::time::timeout(Duration::from_secs(3), &mut join).await.is_err() {
            join.abort();
        }
    }
}

fn map_bind_error(e: std::io::Error, ip: IpAddr, port: u16) -> ServerError {
    match e.kind() {
        std::io::ErrorKind::AddrInUse => ServerError::PortInUse(port),
        std::io::ErrorKind::PermissionDenied => ServerError::PortBlocked(port),
        std::io::ErrorKind::AddrNotAvailable => ServerError::AddressUnavailable(ip.to_string()),
        _ => ServerError::Other(e.to_string()),
    }
}

pub async fn start(core: Core, ip: IpAddr, port: u16) -> Result<ServerHandle, ServerError> {
    let listener = tokio::net::TcpListener::bind((ip, port)).await.map_err(|e| map_bind_error(e, ip, port))?;
    let addr = listener.local_addr().map_err(|e| ServerError::Other(e.to_string()))?;
    let listener = listener.tap_io(|tcp| {
        let _ = tcp.set_nodelay(true);
    });
    let (shutdown_tx, shutdown_rx) = watch::channel(false);

    let state = AppState { core, port: addr.port(), shutdown: shutdown_rx.clone() };
    let app = Router::new()
        .route("/ws", get(ws_handler))
        .fallback(get(static_handler))
        .layer(middleware::from_fn_with_state(state.clone(), guard))
        .with_state(state);

    let mut graceful = shutdown_rx;
    let join = tokio::spawn(async move {
        let result = axum::serve(listener, app.into_make_service_with_connect_info::<SocketAddr>())
            .with_graceful_shutdown(async move {
                let _ = graceful.wait_for(|v| *v).await;
            })
            .await;
        if let Err(e) = result {
            tracing::error!(error = %e, "phone server stopped with an error");
        }
    });
    tracing::info!(%addr, "phone server listening");
    Ok(ServerHandle { addr, shutdown: shutdown_tx, join })
}

/// DNS-rebinding protection: the `Host` header must be an IP literal (or `localhost`) with our port.
fn host_allowed(host: &str, port: u16) -> bool {
    let (name, host_port) = if let Some(rest) = host.strip_prefix('[') {
        match rest.split_once("]:") {
            Some((n, p)) => (n, p),
            None => return false,
        }
    } else {
        match host.rsplit_once(':') {
            Some((n, p)) => (n, p),
            None => return false,
        }
    };
    if host_port.parse::<u16>().ok() != Some(port) {
        return false;
    }
    name.eq_ignore_ascii_case("localhost") || name.parse::<IpAddr>().is_ok()
}

fn origin_allowed(origin: &str, host: &str) -> bool {
    origin == format!("http://{host}")
}

fn forbidden(msg: &'static str) -> Response {
    (StatusCode::FORBIDDEN, msg).into_response()
}

async fn guard(State(st): State<AppState>, req: Request, next: Next) -> Response {
    let host = req.headers().get(header::HOST).and_then(|h| h.to_str().ok()).unwrap_or("");
    if !host_allowed(host, st.port) {
        tracing::warn!(host, "rejected request: bad Host header");
        return forbidden("forbidden host");
    }
    let mut resp = next.run(req).await;
    let h = resp.headers_mut();
    h.insert(header::X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff"));
    h.insert(header::REFERRER_POLICY, HeaderValue::from_static("no-referrer"));
    resp
}

async fn static_handler(uri: Uri) -> Response {
    let path = uri.path().trim_start_matches('/');
    let path = if path.is_empty() { "index.html" } else { path };
    let (file, is_index) = match MobileAssets::get(path) {
        Some(f) => (f, path == "index.html"),
        None if !path.contains('.') => match MobileAssets::get("index.html") {
            Some(f) => (f, true),
            None => return StatusCode::NOT_FOUND.into_response(),
        },
        None => return StatusCode::NOT_FOUND.into_response(),
    };
    let mime = mime_guess::from_path(path).first_or_octet_stream().to_string();
    let cache = if is_index { "no-store" } else { "public, max-age=31536000, immutable" };
    let mut resp = Response::new(axum::body::Body::from(file.data.into_owned()));
    let h = resp.headers_mut();
    h.insert(header::CONTENT_TYPE, HeaderValue::from_str(&mime).unwrap_or(HeaderValue::from_static("application/octet-stream")));
    h.insert(header::CACHE_CONTROL, HeaderValue::from_static(cache));
    if is_index {
        h.insert(
            header::CONTENT_SECURITY_POLICY,
            HeaderValue::from_static(
                "default-src 'self'; connect-src 'self' ws: wss:; img-src 'self' data: blob:; media-src 'self' data: blob:; style-src 'self' 'unsafe-inline'; frame-ancestors 'none'",
            ),
        );
    }
    resp
}

async fn ws_handler(
    ws: WebSocketUpgrade,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    State(st): State<AppState>,
) -> Response {
    let host = headers.get(header::HOST).and_then(|h| h.to_str().ok()).unwrap_or("");
    if let Some(origin) = headers.get(header::ORIGIN) {
        let ok = origin.to_str().map(|o| origin_allowed(o, host)).unwrap_or(false);
        if !ok {
            tracing::warn!(?origin, host, "rejected websocket: bad Origin");
            return forbidden("forbidden origin");
        }
    }
    let ua = headers.get(header::USER_AGENT).and_then(|v| v.to_str().ok()).unwrap_or("").to_string();
    let core = st.core.clone();
    let shutdown = st.shutdown.clone();
    ws.max_message_size(MAX_MESSAGE_BYTES)
        .max_frame_size(MAX_MESSAGE_BYTES)
        .on_upgrade(move |socket| connection(socket, core, peer.ip(), ua, shutdown))
}

struct Authed {
    device_id: String,
    conn: u64,
    last_seq: u64,
}

async fn send(socket: &mut WebSocket, msg: &ServerMsg) -> bool {
    match serde_json::to_string(msg) {
        Ok(text) => socket.send(Message::Text(text.into())).await.is_ok(),
        Err(_) => false,
    }
}

async fn wait_pair(rx: &mut Option<oneshot::Receiver<Decision>>) -> Result<Decision, oneshot::error::RecvError> {
    match rx.as_mut() {
        Some(r) => r.await,
        None => std::future::pending().await,
    }
}

async fn connection(mut socket: WebSocket, core: Core, peer: IpAddr, ua: String, mut shutdown: watch::Receiver<bool>) {
    let (tx, mut rx) = mpsc::unbounded_channel::<Out>();
    let mut auth: Option<Authed> = None;
    let mut pair_rx: Option<oneshot::Receiver<Decision>> = None;
    let mut deadline: Option<Instant> = Some(Instant::now() + AUTH_TIMEOUT);
    let mut window_start = Instant::now();
    let mut window_count: u32 = 0;

    'conn: loop {
        let sleep = async {
            match deadline {
                Some(d) => tokio::time::sleep_until(d).await,
                None => std::future::pending().await,
            }
        };
        tokio::select! {
            _ = shutdown.changed() => break 'conn,
            _ = sleep => {
                let _ = send(&mut socket, &ServerMsg::Error { code: "timeout".into() }).await;
                break 'conn;
            }
            decision = wait_pair(&mut pair_rx) => {
                pair_rx = None;
                match decision {
                    Ok(Decision::Approved { token, device_name }) => {
                        let msg = ServerMsg::Paired { token: token.expose().to_string(), device_name };
                        if !send(&mut socket, &msg).await { break 'conn; }
                        deadline = Some(Instant::now() + POST_PAIR_HELLO_TIMEOUT);
                    }
                    Ok(Decision::Denied) => {
                        let _ = send(&mut socket, &ServerMsg::PairDenied { code: "denied".into() }).await;
                        break 'conn;
                    }
                    Err(_) => {
                        let _ = send(&mut socket, &ServerMsg::PairDenied { code: "timeout".into() }).await;
                        break 'conn;
                    }
                }
            }
            out = rx.recv() => match out {
                Some(Out::Msg(m)) => { if !send(&mut socket, &m).await { break 'conn; } }
                Some(Out::Close) | None => break 'conn,
            },
            frame = socket.recv() => {
                let Some(Ok(frame)) = frame else { break 'conn };
                let text = match frame {
                    Message::Text(t) => t,
                    Message::Close(_) => break 'conn,
                    Message::Ping(_) | Message::Pong(_) => continue 'conn,
                    Message::Binary(_) => {
                        let _ = send(&mut socket, &ServerMsg::Error { code: "badMessage".into() }).await;
                        break 'conn;
                    }
                };

                let now = Instant::now();
                if now.duration_since(window_start) >= Duration::from_secs(1) {
                    window_start = now;
                    window_count = 0;
                }
                window_count += 1;
                if window_count > MAX_MESSAGES_PER_SECOND {
                    let _ = send(&mut socket, &ServerMsg::Error { code: "rateLimited".into() }).await;
                    break 'conn;
                }

                let msg: ClientMsg = match serde_json::from_str(text.as_str()) {
                    Ok(m) => m,
                    Err(_) => {
                        let _ = send(&mut socket, &ServerMsg::Error { code: "badMessage".into() }).await;
                        break 'conn;
                    }
                };

                match msg {
                    ClientMsg::Hello { v, token } => {
                        if v != PROTOCOL_VERSION {
                            let _ = send(&mut socket, &ServerMsg::Error { code: "protocolVersion".into() }).await;
                            break 'conn;
                        }
                        if auth.is_some() { continue 'conn; }
                        let Some(device) = core.authenticate(&token, peer) else {
                            let _ = send(&mut socket, &ServerMsg::Error { code: "unauthorized".into() }).await;
                            break 'conn;
                        };
                        let conn = core.hub().register(&device.id, tx.clone());
                        let welcome = ServerMsg::Welcome {
                            v: PROTOCOL_VERSION,
                            device_id: device.id.clone(),
                            device_name: device.name.clone(),
                            brand: crate::brand::NAME.to_string(),
                            profile: core.public_profile_for(&device),
                        };
                        auth = Some(Authed { device_id: device.id, conn, last_seq: 0 });
                        deadline = None;
                        core.notify_devices_changed();
                        if !send(&mut socket, &welcome).await { break 'conn; }
                    }
                    ClientMsg::PairRequest { v, secret, name } => {
                        if v != PROTOCOL_VERSION || auth.is_some() || pair_rx.is_some() {
                            let _ = send(&mut socket, &ServerMsg::Error { code: "badMessage".into() }).await;
                            break 'conn;
                        }
                        match core.begin_pairing(&secret, &name, peer, &ua) {
                            Ok(r) => {
                                if !send(&mut socket, &ServerMsg::PairPending { verify: r.verify }).await { break 'conn; }
                                pair_rx = Some(r.rx);
                                deadline = Some(Instant::now() + PAIR_WAIT);
                            }
                            Err(e) => {
                                let _ = send(&mut socket, &ServerMsg::PairDenied { code: e.code().into() }).await;
                                break 'conn;
                            }
                        }
                    }
                    ClientMsg::Ping { n } => {
                        if auth.is_none() {
                            let _ = send(&mut socket, &ServerMsg::Error { code: "unauthorized".into() }).await;
                            break 'conn;
                        }
                        if !send(&mut socket, &ServerMsg::Pong { n }).await { break 'conn; }
                    }
                    ClientMsg::Input { element, seq, kind } => {
                        let received = std::time::Instant::now();
                        let Some(a) = auth.as_mut() else {
                            let _ = send(&mut socket, &ServerMsg::Error { code: "unauthorized".into() }).await;
                            break 'conn;
                        };
                        if seq <= a.last_seq {
                            tracing::debug!(seq, "ignored stale or duplicate input");
                            continue 'conn;
                        }
                        a.last_seq = seq;
                        match core.resolve_action(&a.device_id, &element, kind) {
                            Err("unauthorized") => {
                                let _ = send(&mut socket, &ServerMsg::Error { code: "unauthorized".into() }).await;
                                break 'conn;
                            }
                            Err(code) => {
                                let ack = ServerMsg::Ack { seq, status: AckStatus::Error, code: Some(code.into()), latency_us: None };
                                if !send(&mut socket, &ack).await { break 'conn; }
                            }
                            Ok((action, params)) => {
                                let ctx = ActionCtx { device_id: a.device_id.clone() };
                                let out = tx.clone();
                                tokio::spawn(async move {
                                    let fut = action.execute(ctx, params, kind);
                                    let latency = received.elapsed().as_micros() as u64;
                                    let _ = out.send(Out::Msg(ServerMsg::Ack {
                                        seq, status: AckStatus::Started, code: None, latency_us: Some(latency),
                                    }));
                                    let done = match fut.await {
                                        Ok(()) => ServerMsg::Ack { seq, status: AckStatus::Ok, code: None, latency_us: None },
                                        Err(e) => {
                                            tracing::warn!(code = %e.code, detail = ?e.detail, "action failed");
                                            ServerMsg::Ack { seq, status: AckStatus::Error, code: Some(e.code), latency_us: None }
                                        }
                                    };
                                    let _ = out.send(Out::Msg(done));
                                });
                            }
                        }
                    }
                }
            }
        }
    }

    if let Some(a) = auth {
        core.hub().unregister(a.conn);
        core.notify_devices_changed();
    }
    let _ = socket.send(Message::Close(None)).await;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn host_header_must_be_ip_with_our_port() {
        assert!(host_allowed("192.168.1.20:47821", 47821));
        assert!(host_allowed("127.0.0.1:47821", 47821));
        assert!(host_allowed("localhost:47821", 47821));
        assert!(host_allowed("[::1]:47821", 47821));
        assert!(!host_allowed("evil.example:47821", 47821), "DNS rebinding");
        assert!(!host_allowed("192.168.1.20:80", 47821));
        assert!(!host_allowed("192.168.1.20", 47821));
        assert!(!host_allowed("", 47821));
    }

    #[test]
    fn origin_must_match_host() {
        assert!(origin_allowed("http://192.168.1.20:47821", "192.168.1.20:47821"));
        assert!(!origin_allowed("http://evil.example", "192.168.1.20:47821"));
        assert!(!origin_allowed("https://192.168.1.20:47821", "192.168.1.20:47821"));
    }
}
