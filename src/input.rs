use anyhow::{anyhow, bail, Result};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    INPUT, INPUT_0, INPUT_KEYBOARD, INPUT_MOUSE, KEYBDINPUT, KEYEVENTF_KEYUP, KEYEVENTF_SCANCODE,
    KEYBD_EVENT_FLAGS, MAPVK_VK_TO_VSC, MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP,
    MOUSEEVENTF_RIGHTDOWN, MOUSEEVENTF_RIGHTUP, MOUSEINPUT, MOUSE_EVENT_FLAGS, MapVirtualKeyW,
    SendInput,
};
use windows::Win32::UI::Input::KeyboardAndMouse::VIRTUAL_KEY;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum InputId {
    Keyboard { vk: u16 },
    MouseLeft,
    MouseRight,
}

pub fn parse_input_id(raw: &str) -> Result<InputId> {
    let s = raw.trim().to_ascii_uppercase();
    match s.as_str() {
        "MOUSE_LEFT" | "LMB" | "LEFT_MOUSE" => Ok(InputId::MouseLeft),
        "MOUSE_RIGHT" | "RMB" | "RIGHT_MOUSE" => Ok(InputId::MouseRight),
        _ => {
            let vk = parse_vk(&s).ok_or_else(|| anyhow!("不支持的按键名: {raw}"))?;
            Ok(InputId::Keyboard { vk })
        }
    }
}

pub fn parse_vk(s: &str) -> Option<u16> {
    let s = s.trim().to_ascii_uppercase();
    if s.len() == 1 {
        let ch = s.as_bytes()[0];
        if (b'0'..=b'9').contains(&ch) || (b'A'..=b'Z').contains(&ch) {
            return Some(ch as u16);
        }
    }
    if let Some(f) = s.strip_prefix('F') {
        if let Ok(n) = f.parse::<u16>() {
            if (1..=24).contains(&n) {
                return Some(0x70 + (n - 1));
            }
        }
    }
    match s.as_str() {
        "ESC" | "ESCAPE" => Some(0x1B),
        "TAB" => Some(0x09),
        "SPACE" => Some(0x20),
        "ENTER" | "RETURN" => Some(0x0D),
        "BACKSPACE" | "BKSP" => Some(0x08),
        _ => None,
    }
}

pub fn key_down(vk: u16, use_scancode: bool) -> Result<()> {
    send_keyboard(vk, false, use_scancode)
}

pub fn key_up(vk: u16, use_scancode: bool) -> Result<()> {
    send_keyboard(vk, true, use_scancode)
}

pub fn mouse_left_down() -> Result<()> {
    send_mouse(MOUSEEVENTF_LEFTDOWN)
}

pub fn mouse_left_up() -> Result<()> {
    send_mouse(MOUSEEVENTF_LEFTUP)
}

pub fn mouse_right_down() -> Result<()> {
    send_mouse(MOUSEEVENTF_RIGHTDOWN)
}

pub fn mouse_right_up() -> Result<()> {
    send_mouse(MOUSEEVENTF_RIGHTUP)
}

pub fn input_down(input: InputId, use_scancode: bool) -> Result<()> {
    match input {
        InputId::Keyboard { vk } => key_down(vk, use_scancode),
        InputId::MouseLeft => mouse_left_down(),
        InputId::MouseRight => mouse_right_down(),
    }
}

pub fn input_up(input: InputId, use_scancode: bool) -> Result<()> {
    match input {
        InputId::Keyboard { vk } => key_up(vk, use_scancode),
        InputId::MouseLeft => mouse_left_up(),
        InputId::MouseRight => mouse_right_up(),
    }
}

pub fn input_tap(input: InputId, use_scancode: bool) -> Result<()> {
    input_down(input, use_scancode)?;
    input_up(input, use_scancode)?;
    Ok(())
}

fn send_mouse(flags: MOUSE_EVENT_FLAGS) -> Result<()> {
    let input = INPUT {
        r#type: INPUT_MOUSE,
        Anonymous: INPUT_0 {
            mi: MOUSEINPUT {
                dx: 0,
                dy: 0,
                mouseData: 0,
                dwFlags: flags,
                time: 0,
                dwExtraInfo: 0,
            },
        },
    };
    let sent = unsafe { SendInput(&[input], std::mem::size_of::<INPUT>() as i32) };
    if sent != 1 {
        bail!("SendInput(mouse) 失败: sent={sent}");
    }
    Ok(())
}

fn send_keyboard(vk: u16, key_up: bool, use_scancode: bool) -> Result<()> {
    let mut flags = KEYBD_EVENT_FLAGS(0);
    let (w_vk, w_scan) = if use_scancode {
        flags |= KEYEVENTF_SCANCODE;
        let sc = unsafe { MapVirtualKeyW(vk as u32, MAPVK_VK_TO_VSC) } as u16;
        (0, sc)
    } else {
        (vk, 0)
    };
    if key_up {
        flags |= KEYEVENTF_KEYUP;
    }

    let input = INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: VIRTUAL_KEY(w_vk),
                wScan: w_scan,
                dwFlags: flags,
                time: 0,
                dwExtraInfo: 0,
            },
        },
    };

    let sent = unsafe { SendInput(&[input], std::mem::size_of::<INPUT>() as i32) };
    if sent != 1 {
        bail!("SendInput(keyboard) 失败: sent={sent}");
    }
    Ok(())
}
