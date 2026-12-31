use crate::genre::Degree;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    #[default]
    Play,
    Help,
    Alone,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Way {
    pub mode: Mode,
    pub is_script: bool,
    pub turns: Degree,
}

impl Mode {
    pub const ALL: [Self; 3] = [Self::Play, Self::Help, Self::Alone];

    pub fn name(self) -> &'static str {
        match self {
            Self::Play => "Role play",
            Self::Help => "Co-writer",
            Self::Alone => "Only me",
        }
    }
}
