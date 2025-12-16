use std::path::PathBuf;

use anyhow::{bail, Context, Result};
use clap::Parser;
use windows::Win32::UI::WindowsAndMessaging::{GetMessageW, MSG, WM_HOTKEY};

use autokeyboard::config::Config;
use autokeyboard::hotkey::{parse_hotkey, HotkeyRegistrar};
use autokeyboard::runner::MacroRunner;

#[derive(Debug, Parser)]
#[command(name = "autokeyboard", about = "Windows 键盘/鼠标自动点击（可配置、多配置、全局热键）")]
struct Args {
    /// 配置文件路径（默认: ./autokeyboard.toml）
    #[arg(long, value_name = "FILE")]
    config: Option<PathBuf>,

    /// 启动时选中的 profile（按 name 匹配）
    #[arg(long, value_name = "NAME")]
    profile: Option<String>,

    /// 列出配置中的 profiles 并退出
    #[arg(long)]
    list: bool,
}

const HK_TOGGLE: i32 = 1;
const HK_STOP: i32 = 2;
const HK_NEXT_PROFILE: i32 = 3;

#[cfg(not(windows))]
fn main() {
    eprintln!("该程序目前仅支持 Windows。");
}

#[cfg(windows)]
fn main() -> Result<()> {
    let args = Args::parse();

    let config_path = args
        .config
        .unwrap_or_else(|| PathBuf::from("autokeyboard.toml"));
    if !config_path.exists() {
        std::fs::write(&config_path, include_str!("../autokeyboard.example.toml"))
            .with_context(|| format!("写入示例配置失败: {}", config_path.display()))?;
        println!(
            "未找到配置文件，已生成示例配置：{}（请按需修改后重新运行）",
            config_path.display()
        );
        return Ok(());
    }

    let config_text = std::fs::read_to_string(&config_path)
        .with_context(|| format!("读取配置失败: {}", config_path.display()))?;
    let config: Config = toml::from_str(&config_text).context("解析 TOML 配置失败")?;

    if config.profiles.is_empty() {
        bail!("配置中没有 profiles");
    }

    if args.list {
        println!("Profiles:");
        for (i, p) in config.profiles.iter().enumerate() {
            println!("  {}. {}", i + 1, p.name);
        }
        return Ok(());
    }

    let mut current_index = if let Some(name) = args.profile.as_deref() {
        config
            .profiles
            .iter()
            .position(|p| p.name == name)
            .ok_or_else(|| anyhow::anyhow!("未找到 profile: {name}"))?
    } else {
        0
    };

    println!("当前 profile: {}", config.profiles[current_index].name);
    if let Some(notes) = &config.profiles[current_index].notes {
        println!("说明: {notes}");
    }

    let mut registrar = HotkeyRegistrar::new();
    registrar.register(HK_TOGGLE, parse_hotkey(&config.hotkeys.toggle)?)?;
    registrar.register(HK_STOP, parse_hotkey(&config.hotkeys.stop)?)?;
    if let Some(next) = &config.hotkeys.next_profile {
        registrar.register(HK_NEXT_PROFILE, parse_hotkey(next)?)?;
    }

    println!(
        "热键：toggle={} stop={} next_profile={}",
        config.hotkeys.toggle,
        config.hotkeys.stop,
        config.hotkeys
            .next_profile
            .as_deref()
            .unwrap_or("(未配置)")
    );
    println!("提示：请遵守游戏/平台服务条款；本工具更适合用于可访问性/减负场景。");

    let mut runner = MacroRunner::new(config.general.use_scancode);

    unsafe {
        let mut msg = MSG::default();
        loop {
            let ret = GetMessageW(&mut msg, None, 0, 0);
            if ret.0 == 0 {
                break;
            }
            if ret.0 == -1 {
                bail!("GetMessageW 返回 -1（错误）");
            }

            if msg.message == WM_HOTKEY {
                let id = msg.wParam.0 as i32;
                match id {
                    HK_TOGGLE => {
                        if runner.is_running() {
                            runner.stop();
                            println!("已停止：{}", config.profiles[current_index].name);
                        } else {
                            let p = &config.profiles[current_index];
                            runner.start(p)?;
                            println!("已启动：{}", p.name);
                        }
                    }
                    HK_STOP => {
                        runner.stop();
                        println!("已停止");
                    }
                    HK_NEXT_PROFILE => {
                        if config.profiles.is_empty() {
                            continue;
                        }
                        current_index = (current_index + 1) % config.profiles.len();
                        let p = &config.profiles[current_index];
                        println!("切换 profile：{}", p.name);
                        if runner.is_running() {
                            runner.stop();
                            runner.start(p)?;
                            println!("已重启：{}", p.name);
                        }
                    }
                    _ => {}
                }
            }
        }
    }

    runner.stop();
    Ok(())
}
