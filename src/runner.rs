use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
};
use std::thread::JoinHandle;
use std::time::Duration;

use anyhow::{Context, Result};

use crate::config::{Action, Profile};
use crate::input::{input_down, input_tap, input_up, parse_input_id, InputId};

pub struct MacroRunner {
    use_scancode: bool,
    running: bool,
    stop_flag: Option<Arc<AtomicBool>>,
    held_inputs: Vec<InputId>,
    threads: Vec<JoinHandle<()>>,
}

impl MacroRunner {
    pub fn new(use_scancode: bool) -> Self {
        Self {
            use_scancode,
            running: false,
            stop_flag: None,
            held_inputs: Vec::new(),
            threads: Vec::new(),
        }
    }

    pub fn is_running(&self) -> bool {
        self.running
    }

    pub fn set_use_scancode(&mut self, use_scancode: bool) {
        self.use_scancode = use_scancode;
    }

    pub fn start(&mut self, profile: &Profile) -> Result<()> {
        if self.running {
            return Ok(());
        }
        let stop_flag = Arc::new(AtomicBool::new(false));
        self.stop_flag = Some(stop_flag.clone());
        self.running = true;

        // 先处理 Hold（立刻按下）
        for action in &profile.actions {
            if let Action::Hold { input, enabled } = action {
                if !enabled {
                    continue;
                }
                let input_id = parse_input_id(input)
                    .with_context(|| format!("解析 hold 输入失败: {input}"))?;
                input_down(input_id, self.use_scancode)
                    .with_context(|| format!("按下失败: {input}"))?;
                self.held_inputs.push(input_id);
            }
        }

        // PressOnce 与 Tap 用线程，避免阻塞热键消息循环
        for action in profile.actions.clone() {
            match action {
                Action::PressOnce {
                    input,
                    delay_ms,
                    enabled,
                } => {
                    if !enabled {
                        continue;
                    }
                    let input_id = parse_input_id(&input)
                        .with_context(|| format!("解析 press_once 输入失败: {input}"))?;
                    let stop = stop_flag.clone();
                    let use_scancode = self.use_scancode;
                    self.threads.push(std::thread::spawn(move || {
                        if sleep_cancellable(&stop, Duration::from_millis(delay_ms)) {
                            return;
                        }
                        if stop.load(Ordering::Relaxed) {
                            return;
                        }
                        let _ = input_tap(input_id, use_scancode);
                    }));
                }
                Action::Tap {
                    input,
                    interval_ms,
                    delay_ms,
                    enabled,
                } => {
                    if !enabled {
                        continue;
                    }
                    let input_id =
                        parse_input_id(&input).with_context(|| format!("解析 tap 输入失败: {input}"))?;
                    let stop = stop_flag.clone();
                    let use_scancode = self.use_scancode;
                    let interval = Duration::from_millis(interval_ms.max(1));
                    self.threads.push(std::thread::spawn(move || {
                        if sleep_cancellable(&stop, Duration::from_millis(delay_ms)) {
                            return;
                        }
                        loop {
                            if stop.load(Ordering::Relaxed) {
                                break;
                            }
                            let _ = input_tap(input_id, use_scancode);
                            if sleep_cancellable(&stop, interval) {
                                break;
                            }
                        }
                    }));
                }
                Action::Hold { .. } => {}
            }
        }

        Ok(())
    }

    pub fn stop(&mut self) {
        if !self.running {
            return;
        }
        self.running = false;
        if let Some(stop) = self.stop_flag.take() {
            stop.store(true, Ordering::Relaxed);
        }

        for input_id in self.held_inputs.drain(..) {
            let _ = input_up(input_id, self.use_scancode);
        }

        for handle in self.threads.drain(..) {
            let _ = handle.join();
        }
    }
}

fn sleep_cancellable(stop: &AtomicBool, total: Duration) -> bool {
    let mut remaining = total;
    let slice = Duration::from_millis(20);
    while remaining > Duration::ZERO {
        if stop.load(Ordering::Relaxed) {
            return true;
        }
        let s = if remaining > slice { slice } else { remaining };
        std::thread::sleep(s);
        remaining = remaining.saturating_sub(s);
    }
    stop.load(Ordering::Relaxed)
}
