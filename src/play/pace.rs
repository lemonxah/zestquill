use std::time::Instant;

const BEHIND: f32 = 180.0;
const SLOWEST: f32 = 0.4;
const FASTEST: f32 = 1.6;
const FIRST: f32 = 200.0;
const WEIGHT: f32 = 0.5;
const SOFT: f32 = 0.15;
const NEAR: f32 = 0.12;
const LEAST: f32 = 20.0;
const TAIL: f32 = 0.5;
const LEAST_TAIL: f32 = 120.0;
const LONGEST: f32 = 0.05;
const AWAY: f32 = 1.0;
const RISE: f32 = 0.06;
const CLOSE: f32 = 0.3;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Pace {
    at: f32,
    open: f32,
    held: f32,
    heard: f32,
    speed: f32,
    tail: f32,
    height: f32,
    first: Option<Instant>,
    last: Option<Instant>,
    due: Option<Instant>,
    is_ended: bool,
}

fn follow(value: f32, goal: f32, passed: f32, time: f32) -> f32 {
    value + (goal - value) * (1.0 - (-passed / time).exp())
}

impl Pace {
    pub fn hear(&mut self, now: Instant, letters: usize, is_held: bool) {
        self.first.get_or_insert(now);
        self.due.get_or_insert(now);
        self.heard += letters as f32;
        self.held = if is_held {
            self.held + letters as f32
        } else {
            0.0
        };
    }

    pub fn end(&mut self, now: Instant) {
        self.is_ended = true;
        self.due.get_or_insert(now);
    }

    pub fn is_ended(&self) -> bool {
        self.is_ended
    }

    pub fn open(&mut self, letters: usize) {
        let is_over = self.is_over();
        self.open = letters as f32;
        if is_over || self.at > self.open {
            self.at = self.open;
        }
    }

    pub fn at(&self) -> f32 {
        self.at
    }

    pub fn is_over(&self) -> bool {
        self.is_ended && self.tail > 0.0 && !self.is_running()
    }

    pub fn is_running(&self) -> bool {
        self.at < self.open
    }

    fn wanted(&self, since: f32) -> f32 {
        let behind = self.open - self.at;
        if self.is_ended {
            return self.tail;
        }
        let rate = (self.heard + FIRST * WEIGHT) / (since + WEIGHT);
        let part = (behind + self.held) / BEHIND;
        let speed = rate * part.clamp(SLOWEST, FASTEST);
        speed.min(behind / NEAR + LEAST)
    }

    pub fn step(&mut self, now: Instant) -> f32 {
        let seconds = |from: Option<Instant>| {
            from.map_or(0.0, |from| {
                now.saturating_duration_since(from).as_secs_f32()
            })
        };
        let (passed, since) = (seconds(self.last), seconds(self.first));
        let is_away = seconds(self.due) > AWAY;
        (self.last, self.due) = (Some(now), Some(now));
        let passed = passed.min(LONGEST);
        if self.is_ended && self.tail == 0.0 {
            let least = self.speed.max(LEAST_TAIL);
            self.tail = ((self.open - self.at) / TAIL).max(least);
        }
        if self.is_running() {
            self.speed = follow(self.speed, self.wanted(since), passed, SOFT);
            self.at = (self.at + self.speed * passed).min(self.open);
        }
        if is_away {
            self.at = self.open;
            return f32::INFINITY;
        }
        passed
    }

    pub fn height(&self) -> f32 {
        self.height
    }

    pub fn set_height(&mut self, height: f32) {
        self.height = height;
    }

    pub fn rise(&mut self, goal: f32, passed: f32) {
        let next = follow(self.height, goal, passed, RISE);
        self.height = if (next - goal).abs() < CLOSE {
            goal
        } else {
            next
        };
    }

    pub fn rest(&mut self) {
        (self.last, self.due) = (None, None);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    const FRAME: Duration = Duration::from_micros(16_667);

    struct Seen {
        jump: f32,
        still: Duration,
        after: Duration,
    }

    fn seen(rate: f32, held: &[(usize, usize)], all: usize) -> Seen {
        let start = Instant::now();
        let (mut pace, mut now, mut open, mut heard) = (Pace::default(), start, 0, 0);
        let (mut jump, mut still, mut stood) = (0.0_f32, Duration::ZERO, Duration::ZERO);
        let mut end = None;
        loop {
            now += FRAME;
            let raw = ((now - start).as_secs_f32() * rate) as usize;
            let raw = raw.min(all);
            if raw > heard {
                let hold = held
                    .iter()
                    .find(|(from, until)| (*from..*until).contains(&raw));
                let free = hold.map_or(raw, |(from, _)| *from);
                pace.hear(now, raw - heard, free <= open);
                (open, heard) = (open.max(free), raw);
            }
            if raw == all && end.is_none() {
                pace.end(now);
                (open, end) = (all, Some(now));
            }
            pace.open(open);
            let before = pace.at();
            pace.step(now);
            let moved = pace.at() - before;
            assert!(moved >= 0.0 && pace.at() <= open as f32);
            jump = jump.max(moved);
            stood = if moved < 0.2 {
                stood + FRAME
            } else {
                Duration::ZERO
            };
            still = still.max(stood);
            if end.is_some() && !pace.is_running() {
                break;
            }
        }
        assert_eq!(pace.at(), all as f32);
        let after = now - end.unwrap();
        Seen { jump, still, after }
    }

    #[test]
    fn held_sentences_run_in_without_a_jump_or_a_stop() {
        let held = [(150, 300), (420, 560), (700, 790)];
        for rate in [150.0, 300.0, 450.0] {
            let seen = seen(rate, &held, 1000);
            assert!(seen.jump < 14.0, "{rate}: {}", seen.jump);
            let still = Duration::from_millis(if rate < 200.0 { 350 } else { 60 });
            assert!(seen.still <= still, "{rate}: {:?}", seen.still);
            let after = Duration::from_millis(200)..Duration::from_millis(700);
            assert!(after.contains(&seen.after), "{rate}: {:?}", seen.after);
        }
    }

    #[test]
    fn a_whole_answer_at_once_runs_in_quickly() {
        let mut pace = Pace::default();
        let mut now = Instant::now();
        pace.end(now);
        pace.open(900);
        pace.step(now);
        assert_eq!(pace.at(), 0.0);
        let mut frames = 0;
        while pace.is_running() {
            now += FRAME;
            pace.step(now);
            frames += 1;
        }
        assert!((25..60).contains(&frames), "{frames}");
        pace.open(1200);
        assert_eq!(pace.at(), 1200.0);
    }

    #[test]
    fn a_late_picture_makes_no_jump_and_a_hidden_window_does_not_play_it_again() {
        let mut pace = Pace::default();
        let mut now = Instant::now();
        pace.hear(now, 600, false);
        pace.open(600);
        for _ in 0..30 {
            now += FRAME;
            pace.step(now);
        }
        let before = pace.at();
        now += Duration::from_millis(400);
        pace.step(now);
        assert!(pace.at() - before < 40.0, "{}", pace.at() - before);
        now += Duration::from_secs(3);
        pace.step(now);
        assert_eq!(pace.at(), 600.0);
    }

    #[test]
    fn shorter_text_takes_back_only_what_is_gone() {
        let mut pace = Pace::default();
        let now = Instant::now();
        pace.hear(now, 100, false);
        pace.open(100);
        pace.step(now);
        pace.step(now + Duration::from_secs(2));
        assert_eq!(pace.at(), 100.0);
        pace.open(40);
        assert_eq!(pace.at(), 40.0);
        pace.open(80);
        assert_eq!(pace.at(), 40.0);
        assert!(pace.is_running());
    }

    #[test]
    fn the_height_follows_and_arrives() {
        let mut pace = Pace::default();
        pace.set_height(20.0);
        let mut last = 20.0;
        for _ in 0..40 {
            pace.rise(66.0, FRAME.as_secs_f32());
            assert!(pace.height() >= last && pace.height() <= 66.0);
            assert!(pace.height() - last < 14.0);
            last = pace.height();
        }
        assert_eq!(pace.height(), 66.0);
    }
}
