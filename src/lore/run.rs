use super::{Phase, Reader};
use crate::app::App;
use crate::app::command::Command;
use quill_local::News;
use std::time::{Duration, Instant};

pub(crate) const FIRST: u32 = 1 << 31;
const REST: Duration = Duration::from_secs(45);
const SURE: usize = 3;

#[derive(Default)]
pub struct Pace {
    asked: Option<(Instant, usize)>,
    spent: Duration,
    done: usize,
}

impl Pace {
    fn ask(&mut self, now: Instant, done: usize) {
        self.asked = Some((now, done));
    }

    fn hear(&mut self, now: Instant, done: usize) {
        if let Some((since, before)) = self.asked.take() {
            self.spent += now.saturating_duration_since(since);
            self.done += done.saturating_sub(before);
        }
    }

    pub fn rest(&mut self) {
        self.asked = None;
    }

    pub fn left(&self, open: usize) -> Option<Duration> {
        let each = self.spent.checked_div(u32::try_from(self.done).ok()?)?;
        (self.done >= SURE).then(|| each * u32::try_from(open).unwrap_or(u32::MAX))
    }
}

impl Reader {
    pub fn has_ticks(&self) -> bool {
        self.is_running() && self.asked.is_none() || self.store.is_due()
    }

    pub fn tick(&mut self, now: Instant) {
        self.store.tick(now, self.lore.as_ref(), self.is_taken);
    }

    pub fn lost(&mut self) {
        self.asked = None;
        self.pace.rest();
    }

    pub(super) fn rests(&self, now: Instant) -> bool {
        let since = |own: Instant| now.saturating_duration_since(own);
        self.busy.is_some_and(|own| since(own) < REST)
    }

    fn done(&self) -> usize {
        self.lore.as_ref().map_or(0, |lore| lore.progress().0)
    }
}

impl App {
    pub(crate) fn tend_lore(&mut self) {
        let Some(project) = &self.project else {
            return;
        };
        self.reader.look(project);
        if !self.reader.is_running() {
            return;
        }
        let now = Instant::now();
        if !self.partner.is_free() {
            self.reader.busy = Some(now);
            if let Some(number) = self.reader.asked.take() {
                self.partner.stop_aside(number);
                self.reader.pace.rest();
            }
            return;
        }
        if self.reader.asked.is_some() || self.reader.rests(now) {
            return;
        }
        let Some(mind) = self.partner.judge(&self.settings) else {
            self.reader.is_on = false;
            self.reader.trouble = self.partner.lack(&self.settings);
            return;
        };
        let reader = &mut self.reader;
        reader.last = (reader.last + 1) % FIRST;
        let (number, done) = (FIRST + reader.last, reader.done());
        let lore = reader.lore.as_mut();
        let question = lore.and_then(|lore| lore.question(number, &project.book.stage));
        let Some(question) = question else {
            self.end_lore();
            return;
        };
        reader.waits = None;
        match self.partner.ask_aside(mind, &question, &project.book) {
            Ok(()) => {
                reader.asked = Some(number);
                reader.pace.ask(now, done);
            }
            Err(why) => (reader.is_on, reader.trouble) = (false, Some(why)),
        }
    }

    pub(crate) fn hear_lore(&mut self, number: u32, news: News) {
        let reader = &mut self.reader;
        let Some(lore) = reader
            .lore
            .as_mut()
            .filter(|_| reader.asked == Some(number))
        else {
            return;
        };
        match news {
            News::Piece(_) => {
                reader.waits = None;
                return;
            }
            News::Waits(game) => {
                reader.waits = Some(game);
                reader.pace.rest();
                return;
            }
            News::End(text) => lore.hear(&text),
            News::Declined => lore.miss(),
            News::Failed(why) => (reader.is_on, reader.trouble) = (false, Some(why)),
        }
        (reader.asked, reader.waits) = (None, None);
        reader.pace.hear(Instant::now(), reader.done());
        reader.changed();
        if reader.phase() == Phase::Review {
            self.end_lore();
        }
    }

    fn end_lore(&mut self) {
        let (reader, Some(project)) = (&mut self.reader, &self.project) else {
            return;
        };
        reader.is_on = false;
        if let Some(lore) = &mut reader.lore {
            lore.leave_out_refused(&project.book);
        }
        reader.changed();
        if !reader.is_open {
            let text = "The lore text has been read. Nothing is in the book yet.";
            self.tell(text, Some(Command::Lore));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_time_that_is_left_follows_the_own_pace() {
        let mut pace = Pace::default();
        let now = Instant::now();
        assert_eq!(pace.left(10), None);
        for done in 0..4 {
            pace.ask(now, done);
            pace.hear(now + Duration::from_secs(6), done + 1);
        }
        assert_eq!(pace.left(10), Some(Duration::from_mins(1)));
        pace.ask(now, 4);
        pace.rest();
        pace.hear(now + Duration::from_hours(1), 5);
        assert_eq!(pace.left(10), Some(Duration::from_mins(1)));
    }
}
