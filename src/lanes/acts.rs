use super::{Act, Hit};
use crate::app::project::Project;
use crate::app::{App, Message};
use iced::{Size, Task};
use std::time::{Duration, Instant};

const TWICE: Duration = Duration::from_millis(400);
const EDGE: f32 = 60.0;

impl Project {
    fn resize_lanes(&mut self, size: Size, text: f32) {
        let spot = |own: &Self| {
            let at = own.spot_of(own.hit_chosen()?, text)?;
            Some((at.x, own.sight(text).body()))
        };
        let before = spot(self).filter(|(x, body)| *x <= body.x + body.width);
        self.lanes.size = size;
        self.place_lanes(text);
        if before.is_some()
            && let Some((x, body)) = spot(self)
        {
            let most = body.x + (body.width - EDGE).max(body.width / 2.0);
            let mut sight = self.sight(text);
            sight.at.x += (x - most).max(0.0);
            self.lanes.at = sight.clamped().at;
        }
    }
}

impl App {
    fn is_under_side(&self, hit: Hit) -> bool {
        let project = self.project.as_ref().filter(|_| !self.is_side_open());
        let spot = |project: &Project| {
            let at = project.spot_of(hit, self.style.size)?;
            Some(at.x > project.lanes.size.width - self.settings.side.width)
        };
        project.and_then(spot).unwrap_or_default()
    }

    fn go(&mut self, hit: Hit) -> Task<Message> {
        self.popup = None;
        let way = self.project.as_ref().and_then(|own| own.way_to(hit));
        way.map_or(Task::none(), |way| self.follow(way))
    }

    fn click(&mut self, hit: Hit) -> Task<Message> {
        let is_under = self.is_under_side(hit);
        let Some(project) = &mut self.project else {
            return Task::none();
        };
        project.lanes.waiting = None;
        let last = project.lanes.last.take();
        let is_twice = |(since, own): (Instant, Hit)| own == hit && since.elapsed() < TWICE;
        if last.is_some_and(is_twice) {
            return self.go(hit);
        }
        project.lanes.last = Some((Instant::now(), hit));
        if is_under {
            project.lanes.waiting = Some(hit);
            let pause = async { tokio::time::sleep(TWICE).await };
            return Task::perform(pause, move |()| Message::Lanes(Act::Choose(hit)));
        }
        self.choose(hit.chosen());
        Task::none()
    }

    pub fn lanes(&mut self, act: Act) -> Task<Message> {
        let text = self.style.size;
        let Some(project) = &mut self.project else {
            return Task::none();
        };
        match act {
            Act::Draw(is_drawn) => {
                project.lanes.over = None;
                project.keep_lanes(|own| own.is_drawn = Some(is_drawn));
            }
            Act::Size(size) => project.resize_lanes(size, text),
            Act::Over(hit) => project.lanes.over = hit,
            Act::Click(hit) => return self.click(hit),
            Act::Choose(hit) => {
                if project.lanes.waiting.take_if(|own| *own == hit).is_some() {
                    self.choose(hit.chosen());
                }
            }
            Act::Scroll(by) => {
                let mut sight = project.sight(text);
                sight.at += by;
                project.see(sight.clamped());
            }
            Act::Zoom(by, anchor) => {
                let sight = project.sight(text).zoomed(by, anchor);
                project.see(sight);
            }
            Act::Fit => {
                let sight = project.sight(text).fitted();
                project.see(sight);
            }
            Act::Put(what, spot) => self.put_lifted(what, spot),
            Act::Ask(aim) => return self.ask_lanes(aim),
            Act::Do(deed) => return self.follow_deed(deed),
            Act::Go(hit) => return self.go(hit),
        }
        Task::none()
    }
}
