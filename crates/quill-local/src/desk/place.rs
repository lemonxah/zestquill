use crate::mind::{Folders, Mind};
use crate::partner::Partner;
use crate::programs::folders;
use quill_mate::Way;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Clone, Debug)]
pub struct Places {
    pub data: PathBuf,
    pub lender: Option<PathBuf>,
    pub programs: Vec<PathBuf>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase", tag = "kind")]
pub enum Who {
    Own {
        mind: Mind,
    },
    Hosted {
        partner: Partner,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        model: Option<String>,
    },
}

impl Places {
    pub fn new(data: &Path) -> Self {
        Self {
            data: data.to_owned(),
            lender: data.parent().map(|folder| folder.join("zestmate")),
            programs: folders(),
        }
    }

    #[cfg(test)]
    pub fn inside(data: &Path) -> Self {
        Self {
            data: data.to_owned(),
            lender: None,
            programs: Vec::new(),
        }
    }

    pub fn minds(&self) -> Folders {
        Folders::new(&self.data, self.lender.as_deref())
    }
}

impl Default for Who {
    fn default() -> Self {
        Self::Own {
            mind: Mind::default(),
        }
    }
}

impl Who {
    pub fn name(&self) -> &'static str {
        match self {
            Self::Own { mind } => mind.entry().name,
            Self::Hosted { partner, .. } => partner.name(),
        }
    }

    pub fn is_hosted(&self) -> bool {
        matches!(self, Self::Hosted { .. })
    }

    pub fn way(&self) -> Way {
        Way {
            is_large: self.is_hosted(),
            ..Way::default()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_choice_is_kept_in_the_settings() {
        let hosted = |model: Option<&str>| Who::Hosted {
            partner: Partner::Gemini,
            model: model.map(str::to_owned),
        };
        let own = Who::Own { mind: Mind::Nemo };
        for who in [Who::default(), own, hosted(None), hosted(Some("a"))] {
            let text = toml::to_string(&who).unwrap();
            assert_eq!(toml::from_str::<Who>(&text).unwrap(), who, "{text}");
        }
        assert!(hosted(None).way().is_large && !Who::default().way().is_large);
    }

    #[test]
    fn zestmate_lies_beside_the_own_folder() {
        let places = Places::new(Path::new("/home/a/.local/share/zestquill"));
        let lender = places.lender.unwrap();
        assert_eq!(lender, Path::new("/home/a/.local/share/zestmate"));
    }
}
