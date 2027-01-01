use super::seat::Seat;
use crate::pads::Paper;
use crate::proof::{Check, End, Work};
use quill_mate::{Claims, Job, Stage};

fn doing(own: &Claims) -> String {
    let (done, all) = own.count();
    let now = (done + 1).min(all);
    match own.stage() {
        Stage::Looking => format!("Looks up topic {now} of {all}"),
        Stage::Comparing => format!("Compares article {now} of {all}"),
        _ => format!("Looks for facts in part {now} of {all}"),
    }
}

fn done(own: &Claims) -> String {
    let (left, missed) = (own.unread(), own.missed());
    let first = if own.stage() == Stage::Choosing {
        "Choose what to look up"
    } else {
        "Compared"
    };
    match (left, missed) {
        (0, 0) => first.into(),
        (0, missed) => format!("{first}. {missed} parts got no answer"),
        (left, _) => format!("{first}. The last {left} parts were not read"),
    }
}

impl Seat {
    pub fn start_check(&mut self, new: Check) {
        self.drop_check(new.paper);
        self.checks.start(new);
    }

    pub fn end_check(&mut self, paper: Paper, is_closed: bool) {
        self.drop_check(paper);
        if is_closed {
            self.checks.close(paper);
        } else {
            self.checks.stop(paper, End::Stopped);
        }
    }

    fn drop_check(&mut self, paper: Paper) {
        if self.checks.is_asked(paper) {
            self.play.drop_errand();
        }
    }

    pub(super) fn hear_check(&mut self, why: Option<String>) {
        if let Some(why) = why {
            self.play.drop_errand();
            self.checks.fail(why);
        } else if let Some(value) = self.play.take_brought() {
            self.checks.hear(value);
        }
    }

    pub fn check_state(&self, check: &Check) -> String {
        if let Some(own) = check.claims().filter(|own| own.stage() == Stage::Looking) {
            return doing(own);
        }
        if check.is_running() {
            let (job, game) = self.now_asked();
            if let Some(game) = game {
                return format!("Waits until \u{201c}{game}\u{201d} has ended");
            }
            if job != Some(Job::Check) || !self.checks.is_asked(check.paper) {
                return "Waits for its turn".into();
            }
            return match &check.work {
                Work::Book(own) => {
                    let (done, all) = own.count();
                    format!("Compares part {} of {all}", done + 1)
                }
                Work::Facts(own) => doing(own),
            };
        }
        if let Some(own) = check.claims().filter(|_| check.end == End::Whole) {
            return done(own);
        }
        match &check.end {
            End::Whole => match check.proof().map(|own| (own.missed(), own.count().1)) {
                Some((missed, all)) if missed > 0 => {
                    format!("Compared. {missed} of {all} parts got no answer")
                }
                _ => "Compared".into(),
            },
            End::Bare => "Without a model".into(),
            End::Stopped => "Stopped".into(),
            End::Failed(_) => "Not finished".into(),
        }
    }
}
