import { invoke } from "@tauri-apps/api/tauri";
import { listen } from "@tauri-apps/api/event";

const el = (id) => document.getElementById(id);
const messageEl = el("message");

let config = null;
let currentIndex = 0;

function setMessage(text, kind = "") {
  messageEl.textContent = text || "";
  messageEl.className = "message" + (kind ? " " + kind : "");
}

function isMissingTauriApiError(err) {
  const msg = String(err || "");
  return (
    msg.includes("__TAURI_IPC__") ||
    msg.includes("TAURI") ||
    msg.includes("ipc") ||
    msg.includes("invoke") && msg.includes("not a function")
  );
}

function profileLabel(p, idx) {
  const parts = [];
  if (p.class) parts.push(p.class);
  if (p.bd) parts.push(p.bd);
  parts.push(p.name || `未命名-${idx + 1}`);
  return `${idx + 1}. ${parts.join(" / ")}`;
}

function currentProfile() {
  if (!config || !Array.isArray(config.profiles)) return null;
  return config.profiles[currentIndex] || null;
}

function normalizeProfile(p) {
  return {
    class: p.class ?? "",
    bd: p.bd ?? "",
    name: p.name ?? "",
    notes: p.notes ?? "",
    actions: Array.isArray(p.actions) ? p.actions : [],
  };
}

function ensureActionDefaults(a) {
  if (!a || typeof a !== "object") return { type: "tap", input: "1", interval_ms: 200, delay_ms: 0, enabled: true };
  if (!a.type) a.type = "tap";
  if (a.enabled === undefined) a.enabled = true;
  if (a.input === undefined) a.input = "1";
  if (a.type === "tap") {
    if (a.interval_ms === undefined) a.interval_ms = 200;
    if (a.delay_ms === undefined) a.delay_ms = 0;
  } else if (a.type === "press_once") {
    if (a.delay_ms === undefined) a.delay_ms = 0;
  }
  return a;
}

function render() {
  if (!config) return;
  el("hkToggle").value = config.hotkeys?.toggle ?? "CTRL+ALT+F9";
  el("hkStop").value = config.hotkeys?.stop ?? "CTRL+ALT+F10";
  el("hkNext").value = config.hotkeys?.next_profile ?? "";
  el("useScancode").checked = !!config.general?.use_scancode;

  const select = el("profileSelect");
  select.innerHTML = "";
  (config.profiles || []).forEach((p, idx) => {
    const opt = document.createElement("option");
    opt.value = String(idx);
    opt.textContent = profileLabel(p, idx);
    select.appendChild(opt);
  });
  if (currentIndex >= (config.profiles || []).length) currentIndex = 0;
  select.value = String(currentIndex);

  const p0 = normalizeProfile(currentProfile() || {});
  el("profileClass").value = p0.class;
  el("profileBd").value = p0.bd;
  el("profileName").value = p0.name;
  el("profileNotes").value = p0.notes;

  renderActions();
}

function renderActions() {
  const tbody = el("actionsTable").querySelector("tbody");
  tbody.innerHTML = "";
  const p = currentProfile();
  if (!p) return;
  p.actions = (p.actions || []).map(ensureActionDefaults);

  p.actions.forEach((a, idx) => {
    const tr = document.createElement("tr");

    const tdType = document.createElement("td");
    const sel = document.createElement("select");
    ["hold", "tap", "press_once"].forEach((t) => {
      const o = document.createElement("option");
      o.value = t;
      o.textContent = t;
      sel.appendChild(o);
    });
    sel.value = a.type;
    sel.addEventListener("change", () => {
      a.type = sel.value;
      ensureActionDefaults(a);
      renderActions();
    });
    tdType.appendChild(sel);

    const tdInput = document.createElement("td");
    const input = document.createElement("input");
    input.type = "text";
    input.value = a.input ?? "";
    input.placeholder = "1 / 2 / 3 / 4 / MOUSE_LEFT / MOUSE_RIGHT";
    input.addEventListener("input", () => {
      a.input = input.value.trim();
    });
    tdInput.appendChild(input);

    const tdInterval = document.createElement("td");
    const interval = document.createElement("input");
    interval.type = "number";
    interval.min = "1";
    interval.value = a.interval_ms ?? 200;
    interval.disabled = a.type !== "tap";
    interval.addEventListener("input", () => {
      a.interval_ms = Number(interval.value || 0);
    });
    tdInterval.appendChild(interval);

    const tdDelay = document.createElement("td");
    const delay = document.createElement("input");
    delay.type = "number";
    delay.min = "0";
    delay.value = a.delay_ms ?? 0;
    delay.disabled = a.type === "hold";
    delay.addEventListener("input", () => {
      a.delay_ms = Number(delay.value || 0);
    });
    tdDelay.appendChild(delay);

    const tdEnabled = document.createElement("td");
    const enabled = document.createElement("input");
    enabled.type = "checkbox";
    enabled.checked = a.enabled !== false;
    enabled.addEventListener("change", () => {
      a.enabled = enabled.checked;
    });
    tdEnabled.appendChild(enabled);

    const tdOps = document.createElement("td");
    const btnDel = document.createElement("button");
    btnDel.textContent = "删除";
    btnDel.className = "danger";
    btnDel.addEventListener("click", () => {
      p.actions.splice(idx, 1);
      renderActions();
    });
    tdOps.appendChild(btnDel);

    tr.appendChild(tdType);
    tr.appendChild(tdInput);
    tr.appendChild(tdInterval);
    tr.appendChild(tdDelay);
    tr.appendChild(tdEnabled);
    tr.appendChild(tdOps);
    tbody.appendChild(tr);
  });
}

function applyEditsToConfig() {
  if (!config) return;
  config.general = config.general || {};
  config.hotkeys = config.hotkeys || {};

  config.general.use_scancode = !!el("useScancode").checked;
  config.hotkeys.toggle = el("hkToggle").value.trim();
  config.hotkeys.stop = el("hkStop").value.trim();
  const next = el("hkNext").value.trim();
  config.hotkeys.next_profile = next ? next : null;

  const p = currentProfile();
  if (!p) return;
  p.class = el("profileClass").value.trim() || null;
  p.bd = el("profileBd").value.trim() || null;
  p.name = el("profileName").value.trim();
  p.notes = el("profileNotes").value.trim() || null;
}

async function refreshRunningState() {
  if (!invoke) return;
  try {
    const running = await invoke("is_running");
    el("runState").textContent = running ? "运行中" : "未运行";
    el("runState").style.borderColor = running ? "rgba(22,163,74,0.6)" : "rgba(255,255,255,0.12)";
    el("runState").style.background = running ? "rgba(22,163,74,0.16)" : "rgba(255,255,255,0.05)";
  } catch (_) {}
}

function wire() {
  el("btnLoad").addEventListener("click", async () => {
    if (!invoke) return setMessage("Tauri API 不可用（请用 Tauri 运行）。", "error");
    try {
      const path = el("configPath").value.trim() || null;
      config = await invoke("load_config", { path });
      setMessage("已加载配置。", "ok");
      render();
    } catch (e) {
      setMessage(String(e), "error");
    }
  });

  el("btnSave").addEventListener("click", async () => {
    if (!invoke) return setMessage("Tauri API 不可用（请用 Tauri 运行）。", "error");
    try {
      applyEditsToConfig();
      config.profiles = (config.profiles || []).map((p) => {
        p.actions = (p.actions || []).map(ensureActionDefaults);
        return p;
      });
      await invoke("save_config", { config });
      setMessage("已保存并重新注册热键。", "ok");
      render();
    } catch (e) {
      setMessage(String(e), "error");
    }
  });

  el("btnStart").addEventListener("click", async () => {
    if (!invoke) return;
    try {
      applyEditsToConfig();
      await invoke("start_current");
      setMessage("已启动。", "ok");
      refreshRunningState();
    } catch (e) {
      setMessage(String(e), "error");
    }
  });

  el("btnStop").addEventListener("click", async () => {
    if (!invoke) return;
    try {
      await invoke("stop");
      setMessage("已停止。", "ok");
      refreshRunningState();
    } catch (e) {
      setMessage(String(e), "error");
    }
  });

  el("btnNext").addEventListener("click", async () => {
    if (!invoke) return;
    try {
      const idx = await invoke("next_profile");
      currentIndex = Number(idx || 0);
      render();
      setMessage("已切换配置。", "ok");
    } catch (e) {
      setMessage(String(e), "error");
    }
  });

  el("profileSelect").addEventListener("change", onSelectProfile);

  el("btnAddProfile").addEventListener("click", async () => {
    if (!config) return;
    config.profiles = config.profiles || [];
    config.profiles.push({
      class: "",
      bd: "",
      name: "新配置",
      notes: "",
      actions: [],
    });
    currentIndex = config.profiles.length - 1;
    render();
    await onSelectProfile();
  });

  el("btnDelProfile").addEventListener("click", async () => {
    if (!config || !(config.profiles || []).length) return;
    const p = currentProfile();
    if (!confirm(`删除配置：${p?.name || ""} ?`)) return;
    config.profiles.splice(currentIndex, 1);
    currentIndex = Math.max(0, currentIndex - 1);
    render();
    await onSelectProfile();
  });

  el("btnAddAction").addEventListener("click", () => {
    const p = currentProfile();
    if (!p) return;
    p.actions = p.actions || [];
    p.actions.push({ type: "tap", input: "2", interval_ms: 200, delay_ms: 0, enabled: true });
    renderActions();
  });

  ["profileClass", "profileBd", "profileName", "profileNotes", "hkToggle", "hkStop", "hkNext"].forEach((id) => {
    el(id).addEventListener("input", () => setMessage("未保存更改。"));
  });
  el("useScancode").addEventListener("change", () => setMessage("未保存更改。"));

  if (listen) {
    listen("macro_state", (event) => {
      const p = event?.payload;
      if (!p) return;
      el("profileState").textContent = p.current_name ? `当前：${p.current_name}` : "";
      refreshRunningState();
    });
  }

  setInterval(refreshRunningState, 800);
}

async function onSelectProfile() {
  const idx = Number(el("profileSelect").value || 0);
  currentIndex = idx;
  if (invoke) {
    try {
      await invoke("set_current_profile", { index: currentIndex });
    } catch (_) {}
  }
  render();
}

async function bootstrap() {
  // 若页面不在 Tauri WebView 中（例如浏览器直接打开），调用 invoke 会报错，下面会捕获并提示。
  try {
    const path = await invoke("get_config_path");
    el("configPath").value = path || "autokeyboard.toml";
  } catch (_) {}

  try {
    config = await invoke("get_config");
    render();
    setMessage("已加载配置（在右侧编辑后点“保存”）。");
  } catch (_) {
    try {
      config = await invoke("load_config", { path: null });
      render();
      setMessage("已生成并加载默认配置。", "ok");
    } catch (e) {
      if (isMissingTauriApiError(e)) {
        setMessage("未检测到 Tauri API（请通过 GUI 可执行文件启动）。", "error");
      } else {
        setMessage(String(e), "error");
      }
    }
  }
  wire();
}

bootstrap();
