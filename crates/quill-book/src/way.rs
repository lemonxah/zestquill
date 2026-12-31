use crate::genre::Degree;
use crate::pace::{Pace, Plan};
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
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pace: Option<Pace>,
    #[serde(skip_serializing_if = "Plan::is_empty")]
    pub plan: Plan,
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
