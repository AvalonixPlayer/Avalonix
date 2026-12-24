use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Debug, Clone, Deserialize, Serialize, TS)]
#[ts(export)]
pub struct Theme {
    pub main_color: String,
    pub accent_color: String,
    pub font_size: f32,
    pub font_famaly: String,
}

impl Theme {
    pub fn new() -> Self {
        Self {
            main_color: "#1c1c1c".to_string(),
            accent_color: "#2E8B57".to_string(),
            font_size: 1.0,
            font_famaly: "Arial".to_string(),
        }
    }
}
