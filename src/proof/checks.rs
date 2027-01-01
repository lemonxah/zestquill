use super::check::{Check, End};
use super::look::{Found, LookUp};
use super::work::Work;
use crate::app::project::Project;
use crate::pads::Paper;
use quill_mate::{Claims, Errand, Stage};
use serde_json::Value;

#[derive(Default)]
pub struct Checks {
    all: Vec<Check>,
    now: Option<Paper>,
}

impl Checks {
    pub fn of(&self, paper: Paper) -> Option<&Check> {
        self.all.iter().find(|own| own.paper == paper)
    }

    pub fn claims(&mut self, paper: Paper) -> Option<(&mut Claims, &mut Option<LookUp>)> {
        let own = self.all.iter_mut().find(|own| own.paper == paper)?;
        match &mut own.work {
            Work::Facts(claims) => Some((claims, &mut own.look)),
            Work::Book(_) => None,
        }
    }

    pub fn looked(&mut self, number: u64, topic: &str, found: &Found) {
        let is_own = |own: &&mut Check| own.look.as_ref().is_some_and(|own| own.number == number);
        let Some(own) = self.all.iter_mut().find(is_own) else {
            return;
        };
        if let Work::Facts(claims) = &mut own.work {
            claims.found(topic, found);
        }
        if !matches!(own.claims().map(Claims::stage), Some(Stage::Looking)) {
            own.look = None;
        }
    }

    pub fn is_asked(&self, paper: Paper) -> bool {
        self.now == Some(paper)
    }

    pub fn start(&mut self, new: Check) {
        self.close(new.paper);
        self.all.push(new);
    }

    pub fn close(&mut self, paper: Paper) {
        self.all.retain(|own| own.paper != paper);
        self.now.take_if(|own| *own == paper);
    }

    pub fn stop(&mut self, paper: Paper, end: End) {
        let own = self.all.iter_mut().find(|own| own.paper == paper);
        if let Some(own) = own.filter(|own| own.is_running()) {
            own.work.stop();
            (own.look, own.end) = (None, end);
        }
        self.now.take_if(|own| *own == paper);
    }

    pub fn stop_all(&mut self, end: &End) {
        let own = self.all.iter().filter(|own| own.work.is_asking());
        let papers: Vec<Paper> = own.map(|own| own.paper).collect();
        for paper in papers {
            self.stop(paper, end.clone());
        }
    }

    pub fn fail(&mut self, why: String) {
        if let Some(paper) = self.now {
            self.stop(paper, End::Failed(why));
        }
    }

    pub fn next(&mut self) -> Option<Errand> {
        let own = self.all.iter().find(|own| own.work.is_asking())?;
        self.now = Some(own.paper);
        own.work.ask()
    }

    pub fn hear(&mut self, value: Option<Value>) {
        let now = self.now.take();
        let own = self.all.iter_mut().find(|own| Some(own.paper) == now);
        if let Some(own) = own {
            own.work.hear(value.as_ref());
        }
    }

    pub fn look(&mut self, project: &Project) {
        self.all.retain(|own| match own.paper {
            Paper::Page => project.book.chapter(own.chapter).is_some(),
            Paper::Pad(id) => project.book.pad(id).is_some(),
        });
        self.all.iter_mut().for_each(|own| own.look_at(project));
    }
}
