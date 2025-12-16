# autokeyboard（Windows）

一个可配置的键盘/鼠标自动点击工具：支持为不同角色/BD配置不同的“按住不放（hold）/周期点击（tap）/启动时点一下（press_once）”，并通过全局快捷键启动与停止。

> 注意：请遵守游戏/平台服务条款与规则；本项目更适合用于减负/可访问性场景，不提供任何绕过检测或对抗手段。

## 快速开始

1. 构建：
   - `cargo build --release`
2. 生成/准备配置：
   - 首次运行会在当前目录生成 `autokeyboard.toml`（来自 `autokeyboard.example.toml`）
3. 运行：
   - `.\target\release\autokeyboard.exe`

可选参数：
- 列出配置：`.\target\release\autokeyboard.exe --list`
- 指定配置：`.\target\release\autokeyboard.exe --config D:\path\autokeyboard.toml`
- 指定默认 profile：`.\target\release\autokeyboard.exe --profile "示例-野蛮人-旋风"`

## GUI 版（Tauri）

项目内提供了一个可视化配置界面（`src-tauri`），用于更方便地编辑职业/BD、动作列表与热键。

- 前端打包：`cd ui && npm install && npm run build`
- 构建：`cargo build -p autokeyboard-gui --release`
- 运行：`.\target\release\autokeyboard-gui.exe`

> 说明：Windows 上需要 WebView2 Runtime（系统一般自带/可通过微软安装器安装）。

## 配置文件（TOML）

默认读取当前目录的 `autokeyboard.toml`。

### 热键

`[hotkeys]` 支持：
- `toggle`：启动/停止切换
- `stop`：强制停止
- `next_profile`：切换到下一个 profile（运行中会自动重启）

热键格式示例：`CTRL+ALT+F9`、`CTRL+SHIFT+F1`、`ALT+F8`。

### 动作（actions）

每个 `profile` 由若干 `actions` 组成：
- `hold`：按下并保持（停止时自动抬起）
- `tap`：周期点击（按下+抬起）
- `press_once`：启动后延迟 `delay_ms`，点击一次

`tap`/`press_once` 支持 `delay_ms`（启动后延迟多少毫秒再开始）。

`profile` 额外支持可选字段：`class`（职业）与 `bd`（配装/流派），主要给 GUI 分组/展示用。

### 支持的按键名

- 键盘：`0-9`、`A-Z`、`F1-F24`、`ESC`、`TAB`、`SPACE`、`ENTER`、`BACKSPACE`
- 鼠标：`MOUSE_LEFT`、`MOUSE_RIGHT`（也可写 `LMB`/`RMB`）

### 示例

参考 `autokeyboard.example.toml`，复制/改名为 `autokeyboard.toml` 后按你的角色与 BD 自定义：

- 把需要“常驻按下”的键写成 `{ type = "hold", input = "1" }`
- 把需要“周期触发”的键写成 `{ type = "tap", input = "2", interval_ms = 120 }`
- 不需要触发就删掉对应 action（或把 `enabled = false`）

## 常见问题

- 全局热键无效：尝试以管理员运行，或检查是否被其它软件占用。
- 游戏里不生效：将 `autokeyboard.toml` 的 `[general].use_scancode` 保持为 `true`（默认），兼容性通常更好。
