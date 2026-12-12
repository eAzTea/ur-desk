//! Live lists for the editor: installed programs (Start menu shortcuts) and running processes.

use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Debug, Clone, serde::Serialize)]
pub struct Choice {
    pub label: String,
    pub value: String,
}

/// Returns the entries of a named list; unknown names give an empty list.
pub fn list(source: &str) -> Vec<Choice> {
    match source {
        "installedApps" => installed_apps(),
        "runningProcesses" => running_processes(),
        _ => Vec::new(),
    }
}

fn collect_links(dir: &Path, depth: u8, out: &mut Vec<Choice>) {
    let Ok(read) = std::fs::read_dir(dir) else { return };
    for entry in read.flatten() {
        let path = entry.path();
        if path.is_dir() {
            if depth > 0 {
                collect_links(&path, depth - 1, out);
            }
        } else if path.extension().and_then(|e| e.to_str()).is_some_and(|e| e.eq_ignore_ascii_case("lnk")) {
            if let Some(stem) = path.file_stem().and_then(|s| s.to_str()) {
                out.push(Choice { label: stem.to_string(), value: path.to_string_lossy().into_owned() });
            }
        }
    }
}

fn installed_apps() -> Vec<Choice> {
    let mut roots: Vec<PathBuf> = Vec::new();
    for var in ["ProgramData", "APPDATA"] {
        if let Some(base) = std::env::var_os(var) {
            roots.push(Path::new(&base).join(r"Microsoft\Windows\Start Menu\Programs"));
        }
    }
    let mut out = Vec::new();
    for root in roots {
        collect_links(&root, 3, &mut out);
    }
    out.retain(|c| {
        let l = c.label.to_lowercase();
        !l.contains("uninstall") && !l.contains("deinstall")
    });
    out.sort_by_key(|c| c.label.to_lowercase());
    out.dedup_by(|a, b| a.label.eq_ignore_ascii_case(&b.label));
    out
}

fn running_processes() -> Vec<Choice> {
    let Ok(output) = Command::new("tasklist").args(["/FO", "CSV", "/NH"]).creation_flags(0x0800_0000).output() else {
        return Vec::new();
    };
    let text = String::from_utf8_lossy(&output.stdout);
    let mut names: Vec<String> = text
        .lines()
        .filter_map(|l| l.strip_prefix('"')?.split('"').next().map(str::to_string))
        .filter(|n| n.to_lowercase().ends_with(".exe"))
        .collect();
    names.sort_by_key(|n| n.to_lowercase());
    names.dedup_by(|a, b| a.eq_ignore_ascii_case(b));
    names.into_iter().map(|n| Choice { label: n.clone(), value: n }).collect()
}
