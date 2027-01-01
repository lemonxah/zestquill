mod place;
#[cfg(test)]
mod real;
#[cfg(test)]
mod tests;

pub use place::{Places, Who};

use crate::games::playing;
use crate::mind::Mind;
use crate::partner::{Heard, Partner, is_declined};
use crate::process::Process;
use crate::request::Request;
use crate::server::{Server, trouble};
use crate::wall::{Pass, pass};
use quill_book::Book;
use quill_files::Ring;
use quill_mate::{Job, Question};
use serde_json::{Value, json};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

const MEMORY: u32 = 16_384;
const REST: &str = "5m";
const PATIENCE: Duration = Duration::from_mins(3);
const UNUSED: Duration = Duration::from_mins(10);
const LOOKS: Duration = Duration::from_secs(2);
const PAUSE: Duration = Duration::from_millis(90);
const MOST_TEXT: usize = 400_000;
const AGAIN: f32 = 1.04;
const LOOKS_BACK: u32 = 1024;
const SILENT: &str = "no answer";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum News {
    Piece(String),
    End(String),
    Waits(String),
    Declined,
    Failed(String),
}

pub(crate) enum Task {
    Own(Mind, Box<Value>),
    Hosted {
        partner: Partner,
        model: Option<String>,
        system: String,
        words: String,
        pass: Pass,
    },
}

pub(crate) enum Order {
    Ask(u32, Task),
    Stop(u32),
    StopAll,
    StopHosted,
    MindGames(bool),
    Line(u32, String),
    Ended(u32, String),
    Quit,
}

enum Link {
    Waits,
    Own { _request: Request },
    Hosted { _process: Process },
}

struct Asked {
    number: u32,
    task: Task,
    link: Link,
    id: u32,
    text: String,
    until: Instant,
    untold: String,
    told: Option<Instant>,
}

struct Ways {
    places: Places,
    ring: Ring,
    playing: Box<dyn Fn() -> Option<String> + Send>,
    patience: Duration,
    unused: Duration,
    looks: Duration,
}

struct Worker {
    ways: Ways,
    own: Sender<Order>,
    news: Sender<(u32, News)>,
    asked: Vec<Asked>,
    server: Option<Server>,
    used: Instant,
    looked: Instant,
    minds_games: bool,
    last: u32,
}

pub struct Desk {
    orders: Sender<Order>,
    news: Receiver<(u32, News)>,
    worker: Option<JoinHandle<()>>,
}

fn body(mind: Mind, question: &Question) -> Value {
    let mut body = json!({
        "model": mind.entry().key,
        "messages": question.messages(),
        "stream": true,
        "think": false,
        "keep_alive": REST,
        "options": {
            "num_ctx": MEMORY,
            "num_predict": question.length,
            "temperature": question.heat,
            "min_p": 0.05,
        },
    });
    if question.job == Job::Tell {
        body["options"]["repeat_penalty"] = json!(AGAIN);
        body["options"]["repeat_last_n"] = json!(LOOKS_BACK);
    }
    if let Some(form) = &question.form {
        body["format"] = form.schema();
    }
    body
}

fn own(line: &str) -> Heard {
    let Ok(value) = serde_json::from_str::<Value>(line) else {
        return Heard::Nothing;
    };
    if let Some(reason) = value["error"].as_str() {
        return Heard::Failed(reason.to_owned());
    }
    let words = value["message"]["content"].as_str().unwrap_or_default();
    match (value["done"] == true, words) {
        (true, _) => Heard::Done,
        (false, "") => Heard::Nothing,
        (false, words) => Heard::Words(words.to_owned()),
    }
}

impl Task {
    fn hear(&self, line: &str) -> Heard {
        match self {
            Self::Own(..) => own(line),
            Self::Hosted { partner, .. } => partner.hear(line),
        }
    }

    fn trouble(&self, reason: &str) -> String {
        match self {
            Self::Own(mind, _) => trouble(mind.entry().name, reason),
            Self::Hosted { partner, .. } => partner.trouble(reason),
        }
    }

    fn is_own(&self) -> bool {
        matches!(self, Self::Own(..))
    }
}

impl Asked {
    fn waits(&self) -> bool {
        matches!(self.link, Link::Waits)
    }

    fn tells(&self) -> Option<Instant> {
        let next = self.told.map_or_else(Instant::now, |told| told + PAUSE);
        (!self.untold.is_empty()).then_some(next)
    }
}

impl Worker {
    fn work(mut self, orders: &Receiver<Order>) {
        loop {
            let order = match self.next() {
                None => orders.recv().map_err(|_| RecvTimeoutError::Disconnected),
                Some(next) => orders.recv_timeout(next.saturating_duration_since(Instant::now())),
            };
            match order {
                Ok(Order::Quit) | Err(RecvTimeoutError::Disconnected) => return,
                Ok(order) => self.see(order),
                Err(RecvTimeoutError::Timeout) => self.tick(),
            }
        }
    }

    fn is_own_asked(&self) -> bool {
        self.asked.iter().any(|asked| asked.task.is_own())
    }

    fn is_own_in_use(&self) -> bool {
        self.server.is_some() || self.is_own_asked()
    }

    fn next(&self) -> Option<Instant> {
        let asked = self.asked.iter().filter(|asked| !asked.waits());
        let ends = asked.map(|asked| asked.until);
        let look = self.is_own_in_use().then(|| self.looked + self.ways.looks);
        let rests = self.server.is_some() && !self.is_own_asked();
        let rest = rests.then(|| self.used + self.ways.unused);
        let tells = self.asked.iter().filter_map(Asked::tells);
        ends.chain(look).chain(rest).chain(tells).min()
    }

    fn see(&mut self, order: Order) {
        match order {
            Order::Ask(number, task) => self.ask(number, task),
            Order::Stop(number) => self.asked.retain(|asked| asked.number != number),
            Order::StopAll => self.asked.clear(),
            Order::StopHosted => self.stop_hosted(),
            Order::MindGames(is_wanted) => {
                self.minds_games = is_wanted;
                self.look();
            }
            Order::Line(id, line) => self.hear(id, &line),
            Order::Ended(id, reason) => self.ended(id, &reason),
            Order::Quit => {}
        }
        if self.looked.elapsed() >= self.ways.looks && self.is_own_in_use() {
            self.look();
        }
    }

    fn tick(&mut self) {
        let now = Instant::now();
        let is_due = |asked: &&Asked| asked.tells().is_some_and(|next| next <= now);
        let due = self.asked.iter().filter(is_due);
        for number in due.map(|asked| asked.number).collect::<Vec<_>>() {
            self.tell_words(number);
        }
        let is_late = |asked: &Asked| !asked.waits() && asked.until <= now;
        let late = self.asked.iter().filter(|asked| is_late(asked));
        for number in late.map(|asked| asked.number).collect::<Vec<_>>() {
            self.fail(number, SILENT);
        }
        if !self.is_own_asked() && self.used + self.ways.unused <= now {
            self.server = None;
        }
        if self.looked + self.ways.looks <= now && self.is_own_in_use() {
            self.look();
        }
    }

    fn tell(&self, number: u32, news: News) {
        let _ = self.news.send((number, news));
        (self.ways.ring)();
    }

    fn tell_words(&mut self, number: u32) {
        let asked = self.asked.iter_mut().find(|asked| asked.number == number);
        let Some(asked) = asked.filter(|asked| !asked.untold.is_empty()) else {
            return;
        };
        asked.told = Some(Instant::now());
        let words = std::mem::take(&mut asked.untold);
        self.tell(number, News::Piece(words));
    }

    fn game(&mut self) -> Option<String> {
        self.looked = Instant::now();
        self.minds_games.then(|| (self.ways.playing)()).flatten()
    }

    fn look(&mut self) {
        let Some(game) = self.game() else {
            let waiting = self.asked.iter().filter(|asked| asked.waits());
            for number in waiting.map(|asked| asked.number).collect::<Vec<_>>() {
                self.begin(number);
            }
            return;
        };
        self.server = None;
        let mut paused = Vec::new();
        for asked in &mut self.asked {
            if asked.task.is_own() && !asked.waits() {
                asked.link = Link::Waits;
                asked.text.clear();
                asked.untold.clear();
                paused.push(asked.number);
            }
        }
        for number in paused {
            self.tell(number, News::Waits(game.clone()));
        }
    }

    fn ask(&mut self, number: u32, task: Task) {
        self.asked.retain(|asked| asked.number != number);
        let is_own = task.is_own();
        self.asked.push(Asked {
            number,
            task,
            link: Link::Waits,
            id: 0,
            text: String::new(),
            until: Instant::now(),
            untold: String::new(),
            told: None,
        });
        match is_own.then(|| self.game()).flatten() {
            Some(game) => {
                self.server = None;
                self.tell(number, News::Waits(game));
            }
            None => self.begin(number),
        }
    }

    fn begin(&mut self, number: u32) {
        self.last += 1;
        let id = self.last;
        let place = self.asked.iter().position(|asked| asked.number == number);
        let Some(place) = place else {
            return;
        };
        let link = match &self.asked[place].task {
            Task::Own(mind, body) => {
                let (mind, body) = (*mind, body.to_string());
                self.port(mind).map(|port| Link::Own {
                    _request: Request::start(port, id, body, &self.own),
                })
            }
            Task::Hosted {
                partner,
                model,
                system,
                words,
                pass,
            } => {
                let places = &self.ways.places;
                let command = partner.command(pass, system, model.as_deref(), &places.programs);
                let told = partner.told(system, words);
                let folder = places.data.join("hosted");
                let started = command.and_then(|command| {
                    let stays_open = partner.stays_open();
                    Process::start(command, &folder, id, &self.own, told, stays_open)
                });
                started.map(|process| Link::Hosted { _process: process })
            }
        };
        match link {
            Ok(link) => {
                let asked = &mut self.asked[place];
                (asked.link, asked.id) = (link, id);
                asked.until = Instant::now() + self.ways.patience;
            }
            Err(reason) => self.fail(number, &reason),
        }
    }

    fn port(&mut self, mind: Mind) -> Result<u16, String> {
        self.ways.places.minds().prepare(mind)?;
        self.used = Instant::now();
        self.server.take_if(|server| !server.is_running());
        if self.server.is_none() {
            let places = &self.ways.places;
            let server = Server::start(&places.minds().own, &places.programs)?;
            self.server = Some(server);
        }
        self.server
            .as_ref()
            .map(|server| server.port)
            .ok_or_else(|| SILENT.into())
    }

    fn at(&mut self, id: u32) -> Option<&mut Asked> {
        self.asked
            .iter_mut()
            .find(|asked| !asked.waits() && asked.id == id)
    }

    fn hear(&mut self, id: u32, line: &str) {
        let until = Instant::now() + self.ways.patience;
        self.used = Instant::now();
        let Some(asked) = self.at(id) else {
            return;
        };
        asked.until = until;
        let number = asked.number;
        match asked.task.hear(line) {
            Heard::Words(words) => {
                asked.text.push_str(&words);
                asked.untold.push_str(&words);
                let is_enough = asked.text.len() > MOST_TEXT;
                if asked.tells().is_some_and(|next| next <= Instant::now()) {
                    self.tell_words(number);
                }
                if is_enough {
                    self.finish(number);
                }
            }
            Heard::Done => self.finish(number),
            Heard::Declined => self.end(number, News::Declined),
            Heard::Failed(reason) => self.fail(number, &reason),
            Heard::Tool => self.fail(number, "a tool"),
            Heard::Nothing => {}
        }
    }

    fn ended(&mut self, id: u32, reason: &str) {
        let Some(asked) = self.at(id) else {
            return;
        };
        let (number, has_text) = (asked.number, !asked.text.trim().is_empty());
        let closes = |partner: Partner| !partner.stays_open();
        let is_end = matches!(&asked.task, Task::Hosted { partner, .. } if closes(*partner));
        if is_end && has_text {
            self.finish(number);
        } else if is_declined(reason) && !asked.task.is_own() {
            self.end(number, News::Declined);
        } else {
            self.fail(number, if reason.is_empty() { SILENT } else { reason });
        }
    }

    fn take(&mut self, number: u32) -> Option<Asked> {
        let place = self.asked.iter().position(|asked| asked.number == number);
        place.map(|place| self.asked.remove(place))
    }

    fn end(&mut self, number: u32, news: News) {
        if self.take(number).is_some() {
            self.tell(number, news);
        }
    }

    fn finish(&mut self, number: u32) {
        self.tell_words(number);
        let Some(asked) = self.take(number) else {
            return;
        };
        let news = if asked.text.trim().is_empty() {
            News::Failed(asked.task.trouble(SILENT))
        } else {
            News::End(asked.text)
        };
        self.tell(number, news);
    }

    fn fail(&mut self, number: u32, reason: &str) {
        let Some(asked) = self.take(number) else {
            return;
        };
        if asked.task.is_own() && !self.is_own_asked() {
            self.server = None;
        }
        eprintln!("quill-local: {reason}");
        self.tell(number, News::Failed(asked.task.trouble(reason)));
    }

    fn stop_hosted(&mut self) {
        let hosted = self.asked.iter().filter(|asked| !asked.task.is_own());
        for number in hosted.map(|asked| asked.number).collect::<Vec<_>>() {
            self.end(number, News::Failed(crate::wall::WALLED.into()));
        }
    }
}

impl Desk {
    pub fn start(places: Places, ring: Ring) -> Self {
        Self::with(Ways {
            places,
            ring,
            playing: Box::new(playing),
            patience: PATIENCE,
            unused: UNUSED,
            looks: LOOKS,
        })
    }

    fn with(ways: Ways) -> Self {
        let (orders, received) = channel();
        let (tell, news) = channel();
        let now = Instant::now();
        let worker = Worker {
            ways,
            own: orders.clone(),
            news: tell,
            asked: Vec::new(),
            server: None,
            used: now,
            looked: now,
            minds_games: true,
            last: 0,
        };
        let worker = std::thread::spawn(move || worker.work(&received));
        Self {
            orders,
            news,
            worker: Some(worker),
        }
    }

    pub fn ask(
        &self,
        who: &Who,
        question: &Question,
        book: &Book,
        is_local: bool,
    ) -> Result<(), String> {
        let task = match who {
            Who::Own { mind } => Task::Own(*mind, Box::new(body(*mind, question))),
            Who::Hosted { partner, model } => Task::Hosted {
                partner: *partner,
                model: model.clone(),
                system: question.system.clone(),
                words: question.whole(),
                pass: pass(book, is_local)?,
            },
        };
        let order = self.orders.send(Order::Ask(question.number, task));
        order.map_err(|_| "The models can not be asked. Start the program again.".into())
    }

    pub fn stop(&self, number: u32) {
        let _ = self.orders.send(Order::Stop(number));
    }

    pub fn stop_all(&self) {
        let _ = self.orders.send(Order::StopAll);
    }

    pub fn keep_to(&self, book: &Book) {
        if book.is_private {
            let _ = self.orders.send(Order::StopHosted);
        }
    }

    pub fn wait_for_games(&self, is_wanted: bool) {
        let _ = self.orders.send(Order::MindGames(is_wanted));
    }

    pub fn take(&self) -> Vec<(u32, News)> {
        self.news.try_iter().collect()
    }
}

impl Drop for Desk {
    fn drop(&mut self) {
        let _ = self.orders.send(Order::Quit);
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}
