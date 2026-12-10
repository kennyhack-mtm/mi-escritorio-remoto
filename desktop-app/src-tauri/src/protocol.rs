use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum InputEvent {
    MouseMove { x: f64, y: f64 },
    MouseDown { button: String },
    MouseUp { button: String },
    KeyPress { key: String },
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SignalMsg {
    pub target_id: Option<String>,
    pub from_id: Option<String>,
    #[serde(rename = "type")]
    pub msg_type: String,
    pub payload: serde_json::Value,
}
