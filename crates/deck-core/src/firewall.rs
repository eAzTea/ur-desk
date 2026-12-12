//! Windows Firewall helpers. Failures are reported, never hidden: the firewall cannot be verified from the PC itself.

use std::net::IpAddr;
use std::os::windows::process::CommandExt;
use std::process::Command;

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

pub fn rule_name(port: u16) -> String {
    format!("{}-{}", crate::brand::FIREWALL_RULE, port)
}

fn hidden(program: &str) -> Command {
    let mut c = Command::new(program);
    c.creation_flags(CREATE_NO_WINDOW);
    c
}

pub async fn rule_exists(port: u16) -> bool {
    let name = rule_name(port);
    tokio::task::spawn_blocking(move || {
        hidden("netsh")
            .args(["advfirewall", "firewall", "show", "rule", &format!("name={name}")])
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
    })
    .await
    .unwrap_or(false)
}

/// Adds an inbound allow rule for private networks only. Triggers a UAC prompt.
pub async fn add_rule(port: u16) -> Result<(), String> {
    let name = rule_name(port);
    let script = format!(
        "try {{ $p = Start-Process -FilePath netsh -ArgumentList 'advfirewall firewall add rule name={name} dir=in action=allow protocol=TCP localport={port} profile=private' -Verb RunAs -Wait -PassThru -WindowStyle Hidden; exit $p.ExitCode }} catch {{ exit 1 }}"
    );
    let status = tokio::task::spawn_blocking(move || {
        hidden("powershell").args(["-NoProfile", "-NonInteractive", "-Command", &script]).status()
    })
    .await
    .map_err(|e| e.to_string())?
    .map_err(|e| e.to_string())?;
    if status.success() && rule_exists(port).await {
        Ok(())
    } else {
        Err("firewall rule was not created (UAC cancelled or no permission)".into())
    }
}

/// Network category (`Private`, `Public`, ...) of the adapter that owns `ip`.
pub async fn network_category(ip: IpAddr) -> Option<String> {
    // `ip` is a parsed address, so interpolating it cannot inject script text.
    let script = format!(
        "$i=(Get-NetIPAddress -IPAddress '{ip}' -ErrorAction Stop).InterfaceIndex; (Get-NetConnectionProfile -InterfaceIndex $i -ErrorAction Stop).NetworkCategory"
    );
    let out = tokio::task::spawn_blocking(move || {
        hidden("powershell").args(["-NoProfile", "-NonInteractive", "-Command", &script]).output()
    })
    .await
    .ok()?
    .ok()?;
    if !out.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&out.stdout).trim().to_string();
    (!text.is_empty()).then_some(text)
}
