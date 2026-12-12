//! Headless server used by the end-to-end tests (and for debugging without the desktop window).
//!
//! Prints one JSON object per line on stdout and reads commands on stdin:
//!   confirm <id>   confirm a pending pairing request
//!   deny <id>      deny it
//!   quit           stop

use deck_core::{Core, CoreEvent, CoreOptions, Registry};
use deck_core::paths::DataDir;
use serde_json::json;
use std::path::PathBuf;
use tokio::io::{AsyncBufReadExt, BufReader};

#[cfg(feature = "e2e")]
mod record;

struct Args {
    data_dir: PathBuf,
    bind: Option<String>,
    port: Option<u16>,
}

fn parse_args() -> Result<Args, String> {
    let mut data_dir = None;
    let mut bind = None;
    let mut port = None;
    let mut it = std::env::args().skip(1);
    while let Some(a) = it.next() {
        match a.as_str() {
            "--data-dir" => data_dir = it.next().map(PathBuf::from),
            "--bind" => bind = it.next(),
            "--port" => port = it.next().and_then(|p| p.parse().ok()),
            "--e2e" => {}
            other => return Err(format!("unknown argument: {other}")),
        }
    }
    Ok(Args { data_dir: data_dir.ok_or("--data-dir is required")?, bind, port })
}

fn emit(v: serde_json::Value) {
    println!("{v}");
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt().with_writer(std::io::stderr).init();
    let args = match parse_args() {
        Ok(a) => a,
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(2);
        }
    };

    let mut registry = Registry::new();
    deck_windows::register_all(&mut registry);
    #[cfg(feature = "e2e")]
    record::register(&mut registry);

    let loopback = args.bind.as_deref().map(|b| b.starts_with("127.")).unwrap_or(false);
    let data = match DataDir::new(args.data_dir) {
        Ok(d) => d,
        Err(e) => {
            eprintln!("cannot use data directory: {e}");
            std::process::exit(1);
        }
    };
    let core = match Core::new(data, registry, CoreOptions { allow_loopback: loopback }) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("startup failed: {e}");
            std::process::exit(1);
        }
    };

    #[cfg(feature = "e2e")]
    if let Err(e) = record::use_recorder(&core) {
        eprintln!("cannot prepare test layout: {e}");
        std::process::exit(1);
    }

    if args.bind.is_some() || args.port.is_some() {
        let s = core.settings();
        let bind = args.bind.or(s.bind_ip);
        let port = args.port.unwrap_or(s.port);
        let st = core.set_network(bind, port).await;
        if let Err(e) = st {
            eprintln!("network setup failed: {e}");
            std::process::exit(1);
        }
    } else {
        core.start_server().await;
    }

    let status = core.server_status().await;
    if !status.running {
        emit(json!({"event": "serverFailed", "error": status.error}));
        std::process::exit(1);
    }
    emit(json!({"event": "ready", "url": status.url, "port": status.port}));
    if let Some(p) = core.pairing_view().await {
        emit(json!({"event": "pairing", "url": p.url, "code": p.code}));
    }

    let mut events = core.subscribe();
    let ev_core = core.clone();
    tokio::spawn(async move {
        while let Ok(e) = events.recv().await {
            match e {
                CoreEvent::PairingRequested { id } => {
                    if let Some(p) = ev_core.pending_pairings().into_iter().find(|p| p.id == id) {
                        emit(json!({"event": "pairRequest", "id": p.id, "name": p.name, "verify": p.verify}));
                    }
                }
                other => emit(json!({"event": "core", "detail": other})),
            }
        }
    });

    let mut lines = BufReader::new(tokio::io::stdin()).lines();
    loop {
        tokio::select! {
            line = lines.next_line() => {
                let Ok(Some(line)) = line else { break };
                #[cfg(feature = "e2e")]
                if let Some((cmd, arg)) = line.split_once(' ').or(Some((line.as_str(), ""))) {
                    if let Some(res) = record::command(&core, cmd, arg.trim()) {
                        emit(json!({"event": "edited", "ok": res.is_ok(), "error": res.err()}));
                        continue;
                    }
                }
                let mut parts = line.split_whitespace();
                match (parts.next(), parts.next()) {
                    (Some("confirm"), Some(id)) => emit(json!({"event": "confirmed", "ok": core.confirm_pairing(id)})),
                    (Some("deny"), Some(id)) => emit(json!({"event": "denied", "ok": core.deny_pairing(id)})),
                    (Some("pairing"), _) => {
                        if let Some(p) = core.pairing_view().await {
                            emit(json!({"event": "pairing", "url": p.url, "code": p.code}));
                        }
                    }
                    (Some("quit"), _) => break,
                    _ => {}
                }
            }
            _ = tokio::signal::ctrl_c() => break,
        }
    }
    core.stop_server().await;
}
