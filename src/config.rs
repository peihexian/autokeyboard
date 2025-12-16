use serde::{Deserialize, Serialize};

fn default_true() -> bool {
    true
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct Config {
    #[serde(default)]
    pub general: General,
    pub hotkeys: Hotkeys,
    pub profiles: Vec<Profile>,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct General {
    #[serde(default = "default_true")]
    pub use_scancode: bool,
}

impl Default for General {
    fn default() -> Self {
        Self { use_scancode: true }
    }
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct Hotkeys {
    pub toggle: String,
    pub stop: String,
    #[serde(default)]
    pub next_profile: Option<String>,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct Profile {
    #[serde(default)]
    pub class: Option<String>,
    #[serde(default)]
    pub bd: Option<String>,
    pub name: String,
    #[serde(default)]
    pub notes: Option<String>,
    #[serde(default)]
    pub actions: Vec<Action>,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Action {
    Hold {
        input: String,
        #[serde(default = "default_true")]
        enabled: bool,
    },
    Tap {
        input: String,
        interval_ms: u64,
        #[serde(default)]
        delay_ms: u64,
        #[serde(default = "default_true")]
        enabled: bool,
    },
    PressOnce {
        input: String,
        #[serde(default)]
        delay_ms: u64,
        #[serde(default = "default_true")]
        enabled: bool,
    },
}
