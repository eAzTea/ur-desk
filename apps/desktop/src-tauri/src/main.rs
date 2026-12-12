// Never show a console window (the log goes to a file in the data folder).
#![windows_subsystem = "windows"]

mod about;

use deck_core::paths::DataDir;
use deck_core::views::*;
use deck_core::{Core, CoreEvent, CoreOptions, Registry};
use deck_obs::{Filter, ObsHandle, ObsInfo, SceneItem, SceneList};
use deck_protocol::model::ObsSettings;
use tauri::{AppHandle, Emitter, Manager, State};
use tracing_appender::non_blocking::WorkerGuard;

type CmdResult<T> = Result<T, String>;

fn err<E: std::fmt::Display>(e: E) -> String {
    e.to_string()
}

#[tauri::command]
async fn server_status(core: State<'_, Core>) -> CmdResult<ServerStatus> {
    Ok(core.server_status().await)
}

#[tauri::command]
async fn get_settings(core: State<'_, Core>) -> CmdResult<SettingsView> {
    Ok(core.settings())
}

#[tauri::command]
async fn get_adapters(core: State<'_, Core>) -> CmdResult<Vec<AdapterView>> {
    Ok(core.adapters())
}

#[tauri::command]
async fn pairing_view(core: State<'_, Core>) -> CmdResult<Option<PairingView>> {
    Ok(core.pairing_view().await)
}

#[tauri::command]
async fn pending_pairings(core: State<'_, Core>) -> CmdResult<serde_json::Value> {
    serde_json::to_value(core.pending_pairings()).map_err(err)
}

#[tauri::command]
async fn devices(core: State<'_, Core>) -> CmdResult<Vec<DeviceView>> {
    Ok(core.devices())
}

#[tauri::command]
async fn config_get(core: State<'_, Core>) -> CmdResult<deck_protocol::model::Config> {
    Ok(core.config_snapshot())
}

#[tauri::command]
async fn config_save(core: State<'_, Core>, config: deck_protocol::model::Config) -> CmdResult<()> {
    core.replace_layout(config)
}

#[tauri::command]
async fn action_catalog(core: State<'_, Core>) -> CmdResult<Vec<deck_core::ActionInfo>> {
    Ok(core.action_catalog())
}

#[tauri::command]
async fn action_test(core: State<'_, Core>, action_type: String, params: serde_json::Value) -> CmdResult<()> {
    core.test_action(&action_type, params).await
}

#[tauri::command]
async fn source_list(source: String) -> CmdResult<Vec<deck_windows::Choice>> {
    tokio::task::spawn_blocking(move || deck_windows::list_source(&source)).await.map_err(|e| e.to_string())
}

/// Native file or folder picker for the editor's browse buttons. Returns `None` when cancelled.
#[tauri::command]
async fn pick_path(what: String) -> CmdResult<Option<String>> {
    tokio::task::spawn_blocking(move || {
        let dialog = rfd::FileDialog::new();
        let picked = match what.as_str() {
            "folder" => dialog.pick_folder(),
            "wav" => dialog.add_filter("WAV", &["wav"]).pick_file(),
            "exe" => dialog.add_filter("Programs", &["exe", "lnk", "bat", "cmd"]).pick_file(),
            _ => dialog.pick_file(),
        };
        picked.map(|p| p.to_string_lossy().into_owned())
    })
    .await
    .map_err(|e| e.to_string())
}

#[tauri::command]
async fn action_ids(core: State<'_, Core>) -> CmdResult<Vec<String>> {
    Ok(core.action_ids())
}

#[tauri::command]
async fn get_firewall(core: State<'_, Core>) -> CmdResult<FirewallView> {
    Ok(core.firewall_status().await)
}

#[tauri::command]
async fn get_report(core: State<'_, Core>) -> CmdResult<StartupReport> {
    Ok(core.report().clone())
}

#[tauri::command]
async fn confirm_pairing(core: State<'_, Core>, id: String) -> CmdResult<bool> {
    Ok(core.confirm_pairing(&id))
}

#[tauri::command]
async fn deny_pairing(core: State<'_, Core>, id: String) -> CmdResult<bool> {
    Ok(core.deny_pairing(&id))
}

#[tauri::command]
async fn remove_device(core: State<'_, Core>, id: String) -> CmdResult<bool> {
    Ok(core.remove_device(&id))
}

#[tauri::command]
async fn rename_device(core: State<'_, Core>, id: String, name: String) -> CmdResult<bool> {
    Ok(core.rename_device(&id, &name))
}

#[tauri::command]
async fn set_network(core: State<'_, Core>, bind_ip: Option<String>, port: u16) -> CmdResult<ServerStatus> {
    core.set_network(bind_ip, port).await.map_err(err)
}

#[tauri::command]
async fn run_selftest(core: State<'_, Core>) -> CmdResult<Vec<CheckResult>> {
    Ok(core.selftest().await)
}

#[tauri::command]
async fn add_firewall_rule(core: State<'_, Core>) -> CmdResult<()> {
    core.add_firewall_rule().await
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct ObsSettingsView {
    host: String,
    port: u16,
    has_password: bool,
}

#[tauri::command]
async fn obs_get_settings(obs: State<'_, ObsHandle>) -> CmdResult<ObsSettingsView> {
    let s = obs.settings();
    Ok(ObsSettingsView { host: s.host, port: s.port, has_password: !s.password.is_empty() })
}

/// `password: None` keeps the stored password; `Some("")` clears it.
#[tauri::command]
async fn obs_save_settings(
    core: State<'_, Core>,
    obs: State<'_, ObsHandle>,
    host: String,
    port: u16,
    password: Option<String>,
) -> CmdResult<()> {
    let password = password.unwrap_or_else(|| obs.settings().password);
    let settings = ObsSettings { host: host.trim().to_string(), port, password };
    core.set_obs_settings(settings.clone())?;
    obs.set_settings(settings);
    Ok(())
}

#[tauri::command]
async fn obs_info(obs: State<'_, ObsHandle>) -> CmdResult<ObsInfo> {
    obs.info().await.map_err(err)
}

#[tauri::command]
async fn obs_scenes(obs: State<'_, ObsHandle>) -> CmdResult<SceneList> {
    obs.scenes().await.map_err(err)
}

#[tauri::command]
async fn obs_scene_items(obs: State<'_, ObsHandle>, scene: Option<String>) -> CmdResult<Vec<SceneItem>> {
    let scene = match scene.filter(|s| !s.is_empty()) {
        Some(s) => s,
        None => obs.scenes().await.map_err(err)?.current.ok_or("obsNotFound: no current scene")?,
    };
    obs.scene_items(&scene).await.map_err(err)
}

#[tauri::command]
async fn obs_inputs(obs: State<'_, ObsHandle>) -> CmdResult<Vec<String>> {
    obs.inputs().await.map_err(err)
}

#[tauri::command]
async fn obs_filters(obs: State<'_, ObsHandle>, source: String) -> CmdResult<Vec<Filter>> {
    obs.filters(&source).await.map_err(err)
}

#[tauri::command]
async fn obs_hotkeys(obs: State<'_, ObsHandle>) -> CmdResult<Vec<String>> {
    obs.hotkeys().await.map_err(err)
}

#[tauri::command]
async fn app_info(core: State<'_, Core>) -> CmdResult<about::AppInfo> {
    Ok(about::info(core.data_dir()))
}

#[tauri::command]
async fn check_update() -> CmdResult<about::UpdateInfo> {
    tokio::task::spawn_blocking(about::check_update).await.map_err(err)?
}

/// `which` is "logs", "data" or "releases"; the UI never passes a path or URL.
#[tauri::command]
async fn open_folder(core: State<'_, Core>, which: String) -> CmdResult<()> {
    let data = core.data_dir();
    let path = match which.as_str() {
        "logs" => data.logs_dir(),
        "data" => data.root().clone(),
        "releases" => return about::open_releases(),
        _ => return Err("unknown folder".into()),
    };
    about::open_folder(&path)
}

fn init_logging(data: &DataDir) -> Option<WorkerGuard> {
    std::fs::create_dir_all(data.logs_dir()).ok()?;
    let appender = tracing_appender::rolling::RollingFileAppender::builder()
        .rotation(tracing_appender::rolling::Rotation::DAILY)
        .filename_prefix(deck_core::brand::ID)
        .filename_suffix("log")
        .max_log_files(7)
        .build(data.logs_dir())
        .ok()?;
    let (writer, guard) = tracing_appender::non_blocking(appender);
    tracing_subscriber::fmt()
        .with_writer(writer)
        .with_ansi(false)
        .with_env_filter(tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()))
        .init();
    Some(guard)
}

fn focus_main(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.unminimize();
        let _ = w.show();
        let _ = w.set_focus();
    }
}

fn main() {
    let data = match DataDir::default_location() {
        Ok(d) => d,
        Err(e) => {
            eprintln!("cannot create data directory: {e}");
            std::process::exit(1);
        }
    };
    let _log_guard = init_logging(&data);

    let obs = ObsHandle::new(ObsSettings::default());
    let mut registry = Registry::new();
    deck_windows::register_all(&mut registry);
    deck_obs::register_all(&mut registry, &obs);
    let core = match Core::new(data, registry, CoreOptions::default()) {
        Ok(c) => c,
        Err(e) => {
            tracing::error!(error = %e, "startup failed");
            eprintln!("startup failed: {e}");
            std::process::exit(1);
        }
    };
    obs.set_settings(core.obs_settings());

    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| focus_main(app)))
        .manage(core.clone())
        .manage(obs)
        .setup(move |app| {
            let handle = app.handle().clone();
            let core = core.clone();
            tauri::async_runtime::spawn(async move {
                core.start_server().await;
                core.spawn_network_watch();
                let mut events = core.subscribe();
                loop {
                    match events.recv().await {
                        Ok(e) => {
                            let _ = handle.emit("core-event", &e);
                        }
                        Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => {
                            let _ = handle.emit("core-event", &CoreEvent::DevicesChanged);
                        }
                        Err(_) => break,
                    }
                }
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            server_status,
            get_settings,
            get_adapters,
            pairing_view,
            pending_pairings,
            devices,
            config_get,
            config_save,
            action_catalog,
            action_test,
            source_list,
            pick_path,
            action_ids,
            get_firewall,
            get_report,
            confirm_pairing,
            deny_pairing,
            remove_device,
            rename_device,
            set_network,
            run_selftest,
            add_firewall_rule,
            obs_get_settings,
            obs_save_settings,
            obs_info,
            obs_scenes,
            obs_scene_items,
            obs_inputs,
            obs_filters,
            obs_hotkeys,
            app_info,
            check_update,
            open_folder,
        ])
        .run(tauri::generate_context!())
        .expect("error while running the application");
}
