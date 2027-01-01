use quill_book::Right;
use quill_mate::{Basis, Claim, Claims, Doubt, Errand, Proof, Stage};
use serde_json::Value;
use std::ops::Range;

pub enum Work {
    Book(Box<Proof>),
    Facts(Box<Claims>),
}

pub fn right(doubt: &Doubt) -> Right {
    let mut own = Right {
        quote: doubt.quote.clone(),
        fact: doubt.compared.clone(),
        ..Right::default()
    };
    match &doubt.page {
        Basis::Card(name, _) => own.card.clone_from(name),
        Basis::Note(id) => own.note = Some(*id),
        Basis::Chapter(id) => own.chapter = Some(*id),
    }
    own
}

pub fn right_claim(claim: &Claim) -> Right {
    Right {
        quote: claim.quote.clone(),
        topic: claim.topic.trim().to_owned(),
        ..Right::default()
    }
}

impl Work {
    pub fn is_asking(&self) -> bool {
        match self {
            Self::Book(own) => !own.is_over(),
            Self::Facts(own) => matches!(own.stage(), Stage::Naming | Stage::Comparing),
        }
    }

    pub fn is_running(&self) -> bool {
        match self {
            Self::Book(own) => !own.is_over(),
            Self::Facts(own) => !matches!(own.stage(), Stage::Choosing | Stage::Over),
        }
    }

    pub fn ask(&self) -> Option<Errand> {
        match self {
            Self::Book(own) => own.ask(),
            Self::Facts(own) => own.ask(),
        }
    }

    pub fn hear(&mut self, value: Option<&Value>) {
        match self {
            Self::Book(own) => own.hear(value),
            Self::Facts(own) => own.hear(value),
        }
    }

    pub fn stop(&mut self) {
        match self {
            Self::Book(own) => own.stop(),
            Self::Facts(own) => own.stop(),
        }
    }

    pub fn many(&self) -> usize {
        match self {
            Self::Book(own) => own.found().len(),
            Self::Facts(own) => own.all().len(),
        }
    }

    pub fn spot(&self, place: usize) -> Option<(Range<usize>, Right)> {
        match self {
            Self::Book(own) => {
                let own = own.found().get(place)?;
                Some((own.at.clone(), right(own)))
            }
            Self::Facts(own) => {
                let own = own.all().get(place)?;
                Some((own.at.clone(), right_claim(own)))
            }
        }
    }
}
