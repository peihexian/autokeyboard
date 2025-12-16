use anyhow::{anyhow, bail, Context, Result};
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    RegisterHotKey, UnregisterHotKey, HOT_KEY_MODIFIERS, MOD_ALT, MOD_CONTROL, MOD_SHIFT, MOD_WIN,
};

use crate::input::parse_vk;

#[derive(Debug, Clone, Copy)]
pub struct Hotkey {
    pub modifiers: HOT_KEY_MODIFIERS,
    pub vk: u32,
}

pub fn parse_hotkey(raw: &str) -> Result<Hotkey> {
    let parts: Vec<_> = raw
        .split('+')
        .map(|p| p.trim())
        .filter(|p| !p.is_empty())
        .collect();
    if parts.is_empty() {
        bail!("空的热键配置");
    }

    let mut modifiers = HOT_KEY_MODIFIERS(0);
    let mut key_part: Option<&str> = None;
    for part in parts {
        let up = part.to_ascii_uppercase();
        match up.as_str() {
            "CTRL" | "CONTROL" => modifiers |= MOD_CONTROL,
            "ALT" => modifiers |= MOD_ALT,
            "SHIFT" => modifiers |= MOD_SHIFT,
            "WIN" | "WINDOWS" | "CMD" => modifiers |= MOD_WIN,
            _ => {
                if key_part.is_some() {
                    bail!("热键只能有一个主键: {raw}");
                }
                key_part = Some(part);
            }
        }
    }

    let key_part = key_part.ok_or_else(|| anyhow!("热键缺少主键: {raw}"))?;
    let vk = parse_vk(key_part)
        .ok_or_else(|| anyhow!("不支持的热键主键: {key_part} (来自: {raw})"))? as u32;
    Ok(Hotkey { modifiers, vk })
}

pub struct HotkeyRegistrar {
    registered_ids: Vec<i32>,
}

impl HotkeyRegistrar {
    pub fn new() -> Self {
        Self {
            registered_ids: Vec::new(),
        }
    }

    pub fn register(&mut self, id: i32, hotkey: Hotkey) -> Result<()> {
        unsafe {
            RegisterHotKey(HWND(std::ptr::null_mut()), id, hotkey.modifiers, hotkey.vk)
        }
        .ok()
        .with_context(|| format!("RegisterHotKey 失败: id={id}"))?;
        self.registered_ids.push(id);
        Ok(())
    }

    pub fn unregister_all(&mut self) {
        for id in self.registered_ids.drain(..) {
            let _ = unsafe { UnregisterHotKey(HWND(std::ptr::null_mut()), id) };
        }
    }
}

impl Drop for HotkeyRegistrar {
    fn drop(&mut self) {
        self.unregister_all();
    }
}
