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
#[serde(rename_all = "lowercase")]
pub enum Guests {
    #[default]
    Never,
    Seldom,
    Sometimes,
    Often,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Way {
    pub mode: Mode,
    pub is_script: bool,
    pub turns: Degree,
    #[serde(skip_serializing_if = "Guests::is_never")]
    pub guests: Guests,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pace: Option<Pace>,
    #[serde(skip_serializing_if = "Plan::is_empty")]
    pub plan: Plan,
}

impl Guests {
    pub const ALL: [Self; 4] = [Self::Never, Self::Seldom, Self::Sometimes, Self::Often];

    pub fn name(self) -> &'static str {
        match self {
            Self::Never => "Never",
            Self::Seldom => "Seldom",
            Self::Sometimes => "Sometimes",
            Self::Often => "Often",
        }
    }

    pub fn is_never(&self) -> bool {
        *self == Self::Never
    }

    pub fn one_in(self) -> Option<u32> {
        match self {
            Self::Never => None,
            Self::Seldom => Some(20),
            Self::Sometimes => Some(8),
            Self::Often => Some(3),
        }
    }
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
