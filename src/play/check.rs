use super::seat::Seat;
use crate::pads::Paper;
use crate::proof::{Check, End};
use quill_mate::Job;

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
        if check.is_running() {
            let (job, game) = self.now_asked();
            if let Some(game) = game {
                return format!("Waits until \u{201c}{game}\u{201d} has ended");
            }
            if job != Some(Job::Check) || !self.checks.is_asked(check.paper) {
                return "Waits for its turn".into();
            }
            let (done, all) = check.proof.count();
            return format!("Compares part {} of {all}", done + 1);
        }
        match &check.end {
            End::Whole if check.proof.missed() > 0 => {
                let (_, all) = check.proof.count();
                let missed = check.proof.missed();
                format!("Compared. {missed} of {all} parts got no answer")
            }
            End::Whole => "Compared".into(),
            End::Bare => "Without a model".into(),
            End::Stopped => "Stopped".into(),
            End::Failed(_) => "Not finished".into(),
        }
    }
}
