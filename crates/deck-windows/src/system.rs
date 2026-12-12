//! Launching and closing programs, opening files, folders and links, custom commands, locking
//! the PC and playing sound files. Nothing here goes through a shell: programs get an argument
//! list, everything else is handed to the Windows shell (ShellExecute).

use crate::blocking;
use deck_core::{param_str, param_str_opt, Action, ActionCtx, ActionError, ActionInfo, FieldSpec, InputKind, Registry};
use futures_util::future::BoxFuture;
use serde_json::Value;
use std::os::windows::process::CommandExt;
use std::path::Path;
use std::process::{Command, Stdio};
use windows::core::{HSTRING, PCWSTR};
use windows::Win32::Media::Audio::{PlaySoundW, SND_ASYNC, SND_FILENAME, SND_NODEFAULT};
use windows::Win32::System::Shutdown::LockWorkStation;
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::{SW_SHOWNORMAL, SW_HIDE};

type Exec = BoxFuture<'static, Result<(), ActionError>>;

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// URL schemes a button may open. Anything else (file:, javascript:, ...) is rejected.
const URL_SCHEMES: &[&str] = &["http", "https", "mailto", "spotify", "twitch", "discord", "steam", "ms-settings"];

fn invalid(detail: impl Into<String>) -> ActionError {
    ActionError::with_detail("invalidParams", detail)
}

fn shell_open(target: &str, args: Option<&str>, hidden: bool) -> Result<(), ActionError> {
    let file = HSTRING::from(target);
    let params = args.map(HSTRING::from);
    let params_ptr = params.as_ref().map(|p| PCWSTR(p.as_ptr())).unwrap_or(PCWSTR::null());
    let show = if hidden { SW_HIDE } else { SW_SHOWNORMAL };
    let result = unsafe {
        ShellExecuteW(None, PCWSTR(HSTRING::from("open").as_ptr()), PCWSTR(file.as_ptr()), params_ptr, PCWSTR::null(), show)
    };
    let code = result.0 as isize;
    match code {
        c if c > 32 => Ok(()),
        2 | 3 => Err(ActionError::with_detail("notFound", target)),
        c => Err(ActionError::with_detail("launchFailed", format!("ShellExecute returned {c} for {target}"))),
    }
}

fn url_scheme_ok(url: &str) -> bool {
    match url.split_once(':') {
        Some((scheme, rest)) => URL_SCHEMES.contains(&scheme.to_ascii_lowercase().as_str()) && !rest.is_empty(),
        None => false,
    }
}

struct LaunchApp;

impl Action for LaunchApp {
    fn id(&self) -> &'static str {
        "app.launch"
    }
    fn info(&self) -> ActionInfo {
        ActionInfo::new("app.launch", "apps", "app")
            .field(FieldSpec::dynamic("path", "installedApps").required().browse("exe").hint(r"C:\Program Files\...\app.exe"))
            .field(FieldSpec::text("args").hint("--flag value"))
    }
    fn validate(&self, params: &Value) -> Result<(), ActionError> {
        param_str(params, "path").map(|_| ())
    }
    fn execute(&self, _ctx: ActionCtx, params: Value, _input: InputKind) -> Exec {
        blocking(move || {
            let path = param_str(&params, "path")?;
            shell_open(&path, param_str_opt(&params, "args").as_deref(), false)
        })
    }
}

struct CloseApp;

/// Accepts a bare process name such as `spotify` or `spotify.exe`, never a path.
fn process_name(raw: &str) -> Result<String, ActionError> {
    let name = raw.trim();
    if name.is_empty() || name.contains(['\\', '/', ':', '"', ' ']) {
        return Err(invalid("use the process name, for example spotify.exe"));
    }
    Ok(if name.to_ascii_lowercase().ends_with(".exe") { name.to_string() } else { format!("{name}.exe") })
}

impl Action for CloseApp {
    fn id(&self) -> &'static str {
        "app.close"
    }
    fn info(&self) -> ActionInfo {
        ActionInfo::new("app.close", "apps", "close")
            .field(FieldSpec::dynamic("process", "runningProcesses").required().hint("spotify.exe"))
            .field(FieldSpec::boolean("force", false))
    }
    fn validate(&self, params: &Value) -> Result<(), ActionError> {
        process_name(&param_str(params, "process")?).map(|_| ())
    }
    fn execute(&self, _ctx: ActionCtx, params: Value, _input: InputKind) -> Exec {
        blocking(move || {
            let name = process_name(&param_str(&params, "process")?)?;
            let force = params.get("force").and_then(Value::as_bool).unwrap_or(false);
            // Without /F, taskkill asks the program's windows to close, like the X button.
            let mut cmd = Command::new("taskkill");
            cmd.args(["/IM", &name, "/T"]);
            if force {
                cmd.arg("/F");
            }
            let status = cmd
                .creation_flags(CREATE_NO_WINDOW)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status()
                .map_err(|e| ActionError::with_detail("launchFailed", e.to_string()))?;
            match status.code() {
                Some(0) => Ok(()),
                Some(128) => Err(ActionError::with_detail("notFound", name)),
                other => Err(ActionError::with_detail("launchFailed", format!("taskkill exited with {other:?}"))),
            }
        })
    }
}

struct OpenUrl;

impl Action for OpenUrl {
    fn id(&self) -> &'static str {
        "open.url"
    }
    fn info(&self) -> ActionInfo {
        ActionInfo::new("open.url", "files", "globe").field(FieldSpec::text("url").required().hint("https://twitch.tv/yourname"))
    }
    fn validate(&self, params: &Value) -> Result<(), ActionError> {
        let url = param_str(params, "url")?;
        if url_scheme_ok(&url) {
            Ok(())
        } else {
            Err(invalid(format!("only {} links are allowed", URL_SCHEMES.join(", "))))
        }
    }
    fn execute(&self, _ctx: ActionCtx, params: Value, _input: InputKind) -> Exec {
        blocking(move || {
            let url = param_str(&params, "url")?;
            if !url_scheme_ok(&url) {
                return Err(invalid("link type not allowed"));
            }
            shell_open(&url, None, false)
        })
    }
}

struct OpenPath;

impl Action for OpenPath {
    fn id(&self) -> &'static str {
        "open.path"
    }
    fn info(&self) -> ActionInfo {
        ActionInfo::new("open.path", "files", "folder")
            .field(FieldSpec::select("place", &["custom", "downloads", "documents", "desktop", "pictures", "videos", "music", "thisPc", "recycleBin"], "custom"))
            .field(FieldSpec::text("path").browse("file").hint(r"C:\Users\me\Videos or D:\clips\notes.txt"))
    }
    fn validate(&self, params: &Value) -> Result<(), ActionError> {
        let place = param_str_opt(params, "place").unwrap_or_else(|| "custom".into());
        if place == "custom" {
            param_str(params, "path")?;
        } else if known_place(&place).is_none() {
            return Err(invalid("unknown place"));
        }
        Ok(())
    }
    fn execute(&self, _ctx: ActionCtx, params: Value, _input: InputKind) -> Exec {
        blocking(move || {
            let place = param_str_opt(&params, "place").unwrap_or_else(|| "custom".into());
            let target = match known_place(&place) {
                Some(p) => p.to_string(),
                None => param_str(&params, "path")?,
            };
            if !target.starts_with("shell:") && !target.starts_with("::") && !Path::new(&target).exists() {
                return Err(ActionError::with_detail("notFound", target));
            }
            shell_open(&target, None, false)
        })
    }
}

fn known_place(place: &str) -> Option<&'static str> {
    Some(match place {
        "downloads" => "shell:Downloads",
        "documents" => "shell:Personal",
        "desktop" => "shell:Desktop",
        "pictures" => "shell:My Pictures",
        "videos" => "shell:My Video",
        "music" => "shell:My Music",
        "thisPc" => "shell:MyComputerFolder",
        "recycleBin" => "shell:RecycleBinFolder",
        _ => return None,
    })
}

struct RunCommand;

impl Action for RunCommand {
    fn id(&self) -> &'static str {
        "cmd.run"
    }
    fn info(&self) -> ActionInfo {
        ActionInfo::new("cmd.run", "system", "terminal")
            .field(FieldSpec::text("program").required().browse("exe").hint(r"C:\Tools\script.exe"))
            .field(FieldSpec::multiline("args").hint("one argument per line"))
            .field(FieldSpec::text("cwd").browse("folder").hint("optional working folder"))
            .field(FieldSpec::boolean("hidden", true))
    }
    fn validate(&self, params: &Value) -> Result<(), ActionError> {
        param_str(params, "program").map(|_| ())
    }
    fn execute(&self, _ctx: ActionCtx, params: Value, _input: InputKind) -> Exec {
        blocking(move || {
            let program = param_str(&params, "program")?;
            let hidden = params.get("hidden").and_then(Value::as_bool).unwrap_or(true);
            let mut cmd = Command::new(&program);
            if let Some(args) = params.get("args").and_then(Value::as_str) {
                cmd.args(args.lines().map(str::trim).filter(|l| !l.is_empty()));
            }
            if let Some(cwd) = param_str_opt(&params, "cwd") {
                cmd.current_dir(cwd);
            }
            if hidden {
                cmd.creation_flags(CREATE_NO_WINDOW);
            }
            cmd.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
            match cmd.spawn() {
                Ok(_) => Ok(()),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => Err(ActionError::with_detail("notFound", program)),
                Err(e) => Err(ActionError::with_detail("launchFailed", e.to_string())),
            }
        })
    }
}

struct LockPc;

impl Action for LockPc {
    fn id(&self) -> &'static str {
        "system.lock"
    }
    fn info(&self) -> ActionInfo {
        ActionInfo::new("system.lock", "system", "lock")
    }
    fn execute(&self, _ctx: ActionCtx, _params: Value, _input: InputKind) -> Exec {
        blocking(|| unsafe { LockWorkStation() }.map_err(|e| ActionError::with_detail("launchFailed", e.to_string())))
    }
}

struct PlaySound;

impl Action for PlaySound {
    fn id(&self) -> &'static str {
        "sound.play"
    }
    fn info(&self) -> ActionInfo {
        ActionInfo::new("sound.play", "streamer", "music").field(FieldSpec::text("path").required().browse("wav").hint(r"C:\Sounds\airhorn.wav"))
    }
    fn validate(&self, params: &Value) -> Result<(), ActionError> {
        let path = param_str(params, "path")?;
        if path.to_ascii_lowercase().ends_with(".wav") {
            Ok(())
        } else {
            Err(invalid("only .wav files can be played"))
        }
    }
    fn execute(&self, _ctx: ActionCtx, params: Value, _input: InputKind) -> Exec {
        blocking(move || {
            let path = param_str(&params, "path")?;
            if !path.to_ascii_lowercase().ends_with(".wav") {
                return Err(invalid("only .wav files can be played"));
            }
            if !Path::new(&path).is_file() {
                return Err(ActionError::with_detail("notFound", path));
            }
            let wide = HSTRING::from(path.as_str());
            let ok = unsafe { PlaySoundW(PCWSTR(wide.as_ptr()), None, SND_FILENAME | SND_ASYNC | SND_NODEFAULT) };
            if ok.as_bool() {
                Ok(())
            } else {
                Err(ActionError::with_detail("launchFailed", "Windows could not play the file"))
            }
        })
    }
}

/// Spotify playlists, albums, artists and tracks are opened through the `spotify:` link, which
/// the desktop app handles directly.
struct SpotifyOpen;

fn spotify_uri(raw: &str) -> Result<String, ActionError> {
    let raw = raw.trim();
    if let Some(rest) = raw.strip_prefix("spotify:") {
        if !rest.is_empty() && rest.chars().all(|c| c.is_ascii_alphanumeric() || c == ':') {
            return Ok(raw.to_string());
        }
    }
    if let Some(rest) = raw.strip_prefix("https://open.spotify.com/") {
        let path = rest.split(['?', '#']).next().unwrap_or("");
        let mut parts = path.split('/').filter(|p| !p.is_empty());
        let kind = parts.next();
        let id = parts.next();
        if let (Some(kind), Some(id)) = (kind, id) {
            if ["playlist", "album", "artist", "track", "show", "episode"].contains(&kind)
                && id.chars().all(|c| c.is_ascii_alphanumeric())
            {
                return Ok(format!("spotify:{kind}:{id}"));
            }
        }
    }
    Err(invalid("paste a Spotify link (Share > Copy link) or a spotify: URI"))
}

impl Action for SpotifyOpen {
    fn id(&self) -> &'static str {
        "spotify.open"
    }
    fn info(&self) -> ActionInfo {
        ActionInfo::new("spotify.open", "media", "music")
            .field(FieldSpec::text("link").required().hint("https://open.spotify.com/playlist/..."))
    }
    fn validate(&self, params: &Value) -> Result<(), ActionError> {
        spotify_uri(&param_str(params, "link")?).map(|_| ())
    }
    fn execute(&self, _ctx: ActionCtx, params: Value, _input: InputKind) -> Exec {
        blocking(move || shell_open(&spotify_uri(&param_str(&params, "link")?)?, None, false))
    }
}

pub fn register(registry: &mut Registry) {
    registry.register(LaunchApp);
    registry.register(CloseApp);
    registry.register(OpenUrl);
    registry.register(OpenPath);
    registry.register(RunCommand);
    registry.register(LockPc);
    registry.register(PlaySound);
    registry.register(SpotifyOpen);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn url_schemes() {
        assert!(url_scheme_ok("https://twitch.tv/x"));
        assert!(url_scheme_ok("spotify:playlist:abc"));
        assert!(!url_scheme_ok("file:///C:/Windows/System32/cmd.exe"));
        assert!(!url_scheme_ok("javascript:alert(1)"));
        assert!(!url_scheme_ok("C:\\Windows\\notepad.exe"));
    }

    #[test]
    fn process_names() {
        assert_eq!(process_name("spotify").unwrap(), "spotify.exe");
        assert_eq!(process_name("OBS64.exe").unwrap(), "OBS64.exe");
        assert!(process_name(r"C:\x\a.exe").is_err());
        assert!(process_name("a b").is_err());
    }

    #[test]
    fn spotify_links() {
        assert_eq!(
            spotify_uri("https://open.spotify.com/playlist/37i9dQZF1DXcBWIGoYBM5M?si=abc").unwrap(),
            "spotify:playlist:37i9dQZF1DXcBWIGoYBM5M"
        );
        assert_eq!(spotify_uri("spotify:album:xyz").unwrap(), "spotify:album:xyz");
        assert!(spotify_uri("https://evil.example/playlist/x").is_err());
    }
}
