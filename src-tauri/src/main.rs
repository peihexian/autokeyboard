#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::path::PathBuf;
use std::sync::Mutex;

use anyhow::{Context, Result};
use autokeyboard::config::{Config, Profile};
use autokeyboard::runner::MacroRunner;
use tauri::{AppHandle, GlobalShortcutManager, Manager};

struct AppState {
    config_path: Mutex<PathBuf>,
    config: Mutex<Config>,
    current_profile: Mutex<usize>,
    runner: Mutex<MacroRunner>,
}

#[derive(serde::Serialize, Clone)]
struct MacroStatePayload {
    running: bool,
    current_index: usize,
    current_name: String,
}

fn emit_state(app: &AppHandle) {
    let state = app.state::<AppState>();
    let idx = *state.current_profile.lock().unwrap();
    let name = {
        let cfg = state.config.lock().unwrap();
        cfg.profiles
            .get(idx)
            .map(|p| p.name.clone())
            .unwrap_or_else(|| "".to_string())
    };
    let running = { state.runner.lock().unwrap().is_running() };
    let _ = app.emit_all(
        "macro_state",
        MacroStatePayload {
            running,
            current_index: idx,
            current_name: name,
        },
    );
}

fn default_config_path() -> PathBuf {
    PathBuf::from("autokeyboard.toml")
}

fn ensure_config_exists(path: &PathBuf) -> Result<()> {
    if path.exists() {
        return Ok(());
    }
    std::fs::write(path, include_str!("../../autokeyboard.example.toml"))
        .with_context(|| format!("写入示例配置失败: {}", path.display()))?;
    Ok(())
}

fn read_config(path: &PathBuf) -> Result<Config> {
    ensure_config_exists(path)?;
    let text = std::fs::read_to_string(path).with_context(|| format!("读取失败: {}", path.display()))?;
    let cfg: Config = toml::from_str(&text).context("解析 TOML 配置失败")?;
    Ok(cfg)
}

fn write_config(path: &PathBuf, cfg: &Config) -> Result<()> {
    let text = toml::to_string_pretty(cfg).context("序列化 TOML 失败")?;
    std::fs::write(path, text).with_context(|| format!("写入失败: {}", path.display()))?;
    Ok(())
}

fn apply_hotkeys(app: &AppHandle, cfg: &Config) -> Result<()> {
    let mut gsm = app.global_shortcut_manager();
    gsm.unregister_all().ok();

    let app_toggle = app.clone();
    let toggle = cfg.hotkeys.toggle.clone();
    gsm.register(&toggle, move || {
        let _ = toggle_current(&app_toggle);
    })?;

    let app_stop = app.clone();
    let stop = cfg.hotkeys.stop.clone();
    gsm.register(&stop, move || {
        stop_macro(&app_stop);
    })?;

    if let Some(next) = cfg.hotkeys.next_profile.clone() {
        let app_next = app.clone();
        gsm.register(&next, move || {
            let _ = next_profile_impl(&app_next);
        })?;
    }

    Ok(())
}

fn current_profile(cfg: &Config, idx: usize) -> Option<&Profile> {
    cfg.profiles.get(idx)
}

fn start_with_index(app: &AppHandle, idx: usize) -> Result<()> {
    let state = app.state::<AppState>();
    let profile = {
        let cfg = state.config.lock().unwrap();
        current_profile(&cfg, idx)
            .cloned()
            .ok_or_else(|| anyhow::anyhow!("profile index 超出范围"))?
    };

    {
        let mut runner = state.runner.lock().unwrap();
        runner.start(&profile)?;
    }
    emit_state(app);
    Ok(())
}

fn stop_macro(app: &AppHandle) {
    let state = app.state::<AppState>();
    {
        let mut runner = state.runner.lock().unwrap();
        runner.stop();
    }
    emit_state(app);
}

fn toggle_current(app: &AppHandle) -> Result<()> {
    let state = app.state::<AppState>();
    let idx = *state.current_profile.lock().unwrap();
    let running = { state.runner.lock().unwrap().is_running() };
    if running {
        stop_macro(app);
        return Ok(());
    }
    start_with_index(app, idx)?;
    Ok(())
}

fn next_profile_impl(app: &AppHandle) -> Result<usize> {
    let state = app.state::<AppState>();
    let len = { state.config.lock().unwrap().profiles.len() };
    if len == 0 {
        return Ok(0);
    }
    let next_idx = {
        let mut idx = state.current_profile.lock().unwrap();
        *idx = (*idx + 1) % len;
        *idx
    };
    emit_state(app);

    let running = { state.runner.lock().unwrap().is_running() };
    if running {
        stop_macro(app);
        start_with_index(app, next_idx)?;
    }
    Ok(next_idx)
}

#[tauri::command]
fn get_config(app: AppHandle) -> Result<Config, String> {
    let state = app.state::<AppState>();
    let cfg = state.config.lock().unwrap();
    Ok(cfg.clone())
}

#[tauri::command]
fn get_config_path(app: AppHandle) -> Result<String, String> {
    let state = app.state::<AppState>();
    let p = state.config_path.lock().unwrap();
    Ok(p.display().to_string())
}

#[tauri::command]
fn load_config(app: AppHandle, path: Option<String>) -> Result<Config, String> {
    let state = app.state::<AppState>();
    let path = path.map(PathBuf::from).unwrap_or_else(default_config_path);
    let cfg = read_config(&path).map_err(|e| e.to_string())?;

    {
        let mut cfg_state = state.config.lock().unwrap();
        *cfg_state = cfg.clone();
    }
    {
        let mut p = state.config_path.lock().unwrap();
        *p = path;
    }
    {
        let mut idx = state.current_profile.lock().unwrap();
        if *idx >= cfg.profiles.len() {
            *idx = 0;
        }
    }
    {
        let mut runner = state.runner.lock().unwrap();
        runner.set_use_scancode(cfg.general.use_scancode);
    }
    apply_hotkeys(&app, &cfg).map_err(|e| e.to_string())?;
    emit_state(&app);
    Ok(cfg)
}

#[tauri::command]
fn save_config(app: AppHandle, config: Config) -> Result<(), String> {
    let state = app.state::<AppState>();
    let path = { state.config_path.lock().unwrap().clone() };
    write_config(&path, &config).map_err(|e| e.to_string())?;
    {
        let mut cfg_state = state.config.lock().unwrap();
        *cfg_state = config.clone();
    }
    {
        let mut idx = state.current_profile.lock().unwrap();
        if *idx >= config.profiles.len() {
            *idx = 0;
        }
    }
    {
        let mut runner = state.runner.lock().unwrap();
        runner.set_use_scancode(config.general.use_scancode);
    }
    apply_hotkeys(&app, &config).map_err(|e| e.to_string())?;
    emit_state(&app);
    Ok(())
}

#[tauri::command]
fn set_current_profile(app: AppHandle, index: usize) -> Result<(), String> {
    let state = app.state::<AppState>();
    let len = { state.config.lock().unwrap().profiles.len() };
    if index >= len {
        return Err("profile index 超出范围".to_string());
    }
    {
        let mut idx = state.current_profile.lock().unwrap();
        *idx = index;
    }
    emit_state(&app);
    Ok(())
}

#[tauri::command]
fn start_current(app: AppHandle) -> Result<(), String> {
    let state = app.state::<AppState>();
    let running = { state.runner.lock().unwrap().is_running() };
    if running {
        return Ok(());
    }
    toggle_current(&app).map_err(|e| e.to_string())
}

#[tauri::command]
fn toggle(app: AppHandle) -> Result<(), String> {
    toggle_current(&app).map_err(|e| e.to_string())
}

#[tauri::command]
fn stop(app: AppHandle) -> Result<(), String> {
    stop_macro(&app);
    Ok(())
}

#[tauri::command]
fn next_profile(app: AppHandle) -> Result<usize, String> {
    next_profile_impl(&app).map_err(|e| e.to_string())
}

#[tauri::command]
fn is_running(app: AppHandle) -> Result<bool, String> {
    let running = { app.state::<AppState>().runner.lock().unwrap().is_running() };
    Ok(running)
}

fn main() -> Result<()> {
    let initial_path = default_config_path();
    let initial_cfg = read_config(&initial_path)?;
    let runner = MacroRunner::new(initial_cfg.general.use_scancode);

    tauri::Builder::default()
        .manage(AppState {
            config_path: Mutex::new(initial_path),
            config: Mutex::new(initial_cfg.clone()),
            current_profile: Mutex::new(0),
            runner: Mutex::new(runner),
        })
        .invoke_handler(tauri::generate_handler![
            get_config,
            get_config_path,
            load_config,
            save_config,
            set_current_profile,
            start_current,
            toggle,
            stop,
            next_profile,
            is_running
        ])
        .setup(|app| {
            let handle = app.handle();
            let cfg = handle.state::<AppState>().config.lock().unwrap().clone();
            apply_hotkeys(&handle, &cfg)?;
            emit_state(&handle);
            Ok(())
        })
        .run(tauri::generate_context!())
        .context("运行 Tauri 应用失败")?;

    Ok(())
}
