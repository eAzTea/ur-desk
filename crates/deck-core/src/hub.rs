//! Registry of connected phone sockets.

use deck_protocol::wire::ServerMsg;
use parking_lot::Mutex;
use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicU64, Ordering};
use tokio::sync::mpsc::UnboundedSender;

#[derive(Debug)]
pub enum Out {
    Msg(ServerMsg),
    Close,
}

struct Client {
    device_id: String,
    tx: UnboundedSender<Out>,
}

#[derive(Default)]
pub struct Hub {
    next: AtomicU64,
    clients: Mutex<HashMap<u64, Client>>,
}

impl Hub {
    pub fn register(&self, device_id: &str, tx: UnboundedSender<Out>) -> u64 {
        let id = self.next.fetch_add(1, Ordering::Relaxed);
        self.clients.lock().insert(id, Client { device_id: device_id.to_string(), tx });
        id
    }

    pub fn unregister(&self, conn: u64) {
        self.clients.lock().remove(&conn);
    }

    pub fn connected_devices(&self) -> HashSet<String> {
        self.clients.lock().values().map(|c| c.device_id.clone()).collect()
    }

    pub fn send_to_device(&self, device_id: &str, msg: ServerMsg) {
        for c in self.clients.lock().values().filter(|c| c.device_id == device_id) {
            let _ = c.tx.send(Out::Msg(msg.clone()));
        }
    }

    /// Tells every socket of the device that it was revoked and closes it.
    pub fn kick_device(&self, device_id: &str) {
        for c in self.clients.lock().values().filter(|c| c.device_id == device_id) {
            let _ = c.tx.send(Out::Msg(ServerMsg::Revoked));
            let _ = c.tx.send(Out::Close);
        }
    }
}
