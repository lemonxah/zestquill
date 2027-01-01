use super::field::Field;
use super::seat::{Seat, TOO_LONG, Tab, is_too_long};
use super::slate::TURNS;
use crate::app::project::Project;
use crate::pads::Paper;
use quill_book::mark::unmarked;
use quill_book::pages::Place;
use quill_book::{Book, Desk, Mode, Pin};
use quill_mate::{Job, is_script};

fn place_of(project: &Project, id: Option<u32>) -> Option<Place> {
    let book = &project.book;
    let sheet = project.page.pages.order(book.now)?;
    let own = &project.page.pages.sheets[sheet];
    let at = match id {
        None => {
            let own_place = book.play.as_ref().filter(|_| book.is_inside());
            let at = own_place.and_then(|own| book.spot(&own.pin));
            at.map_or_else(|| own.end(), |at| own.body() + at)
        }
        Some(id) => {
            let seams = book.seams(book.now);
            let seam = seams.into_iter().find(|(_, known, _)| *known == id)?;
            own.body() + seam.0.start
        }
    };
    Some(Place { sheet, at })
}

fn names_in(text: &str) -> impl Iterator<Item = String> {
    let firsts = text.lines().filter_map(|line| line.split(',').next());
    let words = firsts.flat_map(str::split_whitespace);
    let names = words.filter(|word| word.starts_with(char::is_uppercase));
    names.map(str::to_owned)
}

impl Seat {
    pub(crate) fn start_names(&self) -> Vec<String> {
        let fields = self.start.iter();
        fields
            .flat_map(|field| names_in(&field.text()).collect::<Vec<_>>())
            .collect()
    }

    fn begun(&mut self, project: &mut Project) {
        project.page.end_news();
        self.base = Some(Self::base_of(&project.book));
        self.wake();
        self.story.begun();
    }

    pub fn set_draft(&mut self, project: &mut Project, text: &str) {
        self.story.draft = Field::new(text);
        project.set(|book| book.set_draft(Desk::Story, text));
    }

    pub fn give_draft(&mut self, project: &mut Project, pad: u32) {
        project.lay_out(&[pad]);
        project.put_text(Paper::Pad(pad), &self.story.draft.text());
        self.story.draft.clear();
        self.note_draft(project, Tab::Story);
    }

    fn write(&mut self, project: &mut Project, words: &str) -> bool {
        let last = Self::base_of(&project.book).1;
        let own = project.even_quotes(words);
        let is_taken = self.lend_here(project, |play| play.write(&own));
        if !is_taken {
            self.note(Desk::Story);
            return false;
        }
        let new = Self::base_of(&project.book).1;
        let new = new.filter(|_| new != last);
        self.sent = new.map(|(id, _)| (id, words.to_owned()));
        true
    }

    fn begin(&mut self, project: &mut Project) -> bool {
        if self.start[0].is_empty() {
            self.worry(
                Desk::Story,
                "Write in \u{201c}You play\u{201d} who you are.",
            );
            return false;
        }
        let words = self.story.draft.text();
        if is_too_long(&words) {
            self.worry(Desk::Story, TOO_LONG);
            return false;
        }
        let answers = self.start.each_ref().map(Field::text);
        self.play.book = project.book.clone();
        self.play.begin(answers.each_ref().map(String::as_str));
        self.play.take_change();
        let book = self.play.book.clone();
        project.change_things(|own| *own = book);
        let is_written = !words.trim().is_empty();
        if is_written && !self.write(project, &words) {
            self.play.forget_start();
            self.play.stop_at(Desk::Story);
            project.undo();
            return false;
        }
        if is_written {
            self.set_draft(project, "");
        } else {
            self.lend_here(project, |play| play.go_on(""));
        }
        self.begun(project);
        self.note(Desk::Story);
        true
    }

    pub fn send(&mut self, project: &mut Project) -> bool {
        if self.is_busy_at(Desk::Story) {
            return false;
        }
        if self.is_start(&project.book) {
            return self.begin(project);
        }
        let words = self.story.draft.text();
        if is_too_long(&words) {
            self.worry(Desk::Story, TOO_LONG);
            return false;
        }
        if project.book.way.mode == Mode::Help || words.trim().is_empty() {
            self.lend_here(project, |play| play.go_on(&words));
        } else if !self.write(project, &words) {
            return false;
        }
        if !words.is_empty() {
            self.set_draft(project, "");
        }
        self.begun(project);
        self.note(Desk::Story);
        true
    }

    pub(super) fn hear_story(&mut self, project: &mut Project, number: u32, whole: &str) {
        let end = place_of(project, None);
        let is_seen = end.is_some_and(|end| project.page.is_in_sight(end));
        self.lend_now(project, |play| play.answer(number, whole));
        if let Some(text) = self.play.take_returned() {
            self.set_draft(project, &text);
            self.sent = None;
        }
        let fresh = self.play.take_fresh();
        self.flows_out(fresh);
        if let Some(fresh) = fresh {
            project.page.add_news(&project.book, fresh);
        }
        if is_seen && fresh.is_some() {
            for place in [place_of(project, None), place_of(project, fresh)] {
                place.into_iter().for_each(|place| project.page.show(place));
            }
        }
    }

    pub fn stop_story(&mut self, project: &mut Project) {
        let is_telling = self.is_telling(Job::Tell, Desk::Story);
        if is_telling && self.is_answering(Desk::Story) && self.is_unchanged(project) {
            let shown = std::mem::take(&mut self.shown);
            self.lend_here(project, |play| play.end_here(&shown));
            if let Some(fresh) = self.play.take_fresh() {
                project.page.add_news(&project.book, fresh);
            }
            self.still();
        } else {
            self.lend(project, |play| {
                play.end_start();
                play.stop_at(Desk::Story);
            });
        }
    }

    pub fn undone(&mut self, project: &mut Project) {
        if self.is_busy_at(Desk::Story) {
            self.play.forget_start();
            self.play.stop_at(Desk::Story);
        }
        self.undone_talk(project);
        let Some((id, _)) = &self.sent else {
            return;
        };
        if project.book.place_of(*id).is_none()
            && let Some((_, text)) = self.sent.take()
            && self.story.draft.is_empty()
        {
            self.set_draft(project, &text);
        }
    }

    pub fn go_to(&mut self, project: &mut Project, chapter: u32) {
        self.play.stop_at(Desk::Story);
        let (now, place) = (project.book.now, project.book.stage.place.clone());
        let is_end = project.book.play.is_none();
        if now != chapter && is_end && !place.is_empty() {
            self.places.insert(now, place);
        }
        let known = self.places.get(&chapter).cloned().unwrap_or_default();
        project.quietly(|book| {
            if book.play_in(chapter) {
                book.stage.place = known;
            }
        });
        self.show_place(project);
    }

    fn show_place(&mut self, project: &mut Project) {
        if let Some(end) = place_of(project, None) {
            project.page.show(end);
        }
        (self.story.many, self.story.is_at_end) = (TURNS, true);
    }

    pub fn play_at(&mut self, project: &mut Project, pin: &Pin, pad: Option<u32>) -> bool {
        self.play.stop_at(Desk::Story);
        let mut is_there = false;
        project.quietly(|book| is_there = book.play_at(pin, pad));
        self.show_place(project);
        is_there
    }

    pub fn play_from(
        &mut self,
        project: &mut Project,
        pin: Option<&Pin>,
        pad: Option<u32>,
        text: &str,
    ) -> bool {
        if is_too_long(text) {
            self.worry(Desk::Story, TOO_LONG);
            return false;
        }
        match pin {
            Some(pin) => {
                if !self.play_at(project, pin, pad) {
                    return false;
                }
            }
            None => {
                if let Some(last) = project.book.last_chapter() {
                    self.go_to(project, last);
                }
            }
        }
        if self.is_start(&project.book) {
            self.set_draft(project, text);
            return true;
        }
        if !self.write(project, text) {
            return false;
        }
        if let Some(pad) = pad.and_then(|id| project.book.pad_mut(id)) {
            pad.is_used = true;
        }
        self.begun(project);
        self.note(Desk::Story);
        true
    }

    pub fn edit(&mut self, project: &Project, tab: Tab, id: u32) {
        let desk = self.desk(tab);
        let piece = project.book.leaf(desk).iter().find(|piece| piece.id == id);
        let edited = piece.map(|piece| (id, Field::new(&piece.text)));
        self.slate_mut(tab).edited = edited;
    }

    pub fn keep_edit(&mut self, project: &mut Project, tab: Tab) -> bool {
        let desk = self.desk(tab);
        let slate = self.slate_mut(tab);
        let Some((id, text)) = slate.edited.as_ref().map(|(id, own)| (*id, own.text())) else {
            return false;
        };
        let known = project.book.leaf(desk).iter().find(|piece| piece.id == id);
        let Some(known) = known.map(|piece| piece.text.clone()) else {
            slate.edited = None;
            return false;
        };
        if is_too_long(&text) {
            slate.trouble = Some(TOO_LONG.into());
            return false;
        }
        if text.trim().is_empty() {
            slate.edited = None;
            return self.take_out(project, desk, id);
        }
        let is_kept = known == text
            || match desk {
                Desk::Story => project.book.place_of(id).is_some_and(|place| {
                    let text = project.even_quotes(&text);
                    self.lend(project, |play| play.edit(place, &text))
                }),
                Desk::Chat(chat) => self.edit_talk(project, chat, id, &text),
            };
        if is_kept {
            let slate = self.slate_mut(tab);
            (slate.edited, slate.trouble) = (None, None);
        } else {
            self.note(desk);
        }
        false
    }

    pub fn take_out(&mut self, project: &mut Project, desk: Desk, id: u32) -> bool {
        match desk {
            Desk::Story => {
                let is_last = project.book.last_here() == Some((id, 0));
                self.lend_book(project, is_last, |play| play.take_out(id))
            }
            Desk::Chat(chat) => {
                let mut is_out = false;
                project.change_leaf(chat, id, |book| is_out = book.take_from_chat(chat, id));
                is_out
            }
        }
    }

    pub fn run_again(&mut self, project: &mut Project, tab: Tab, ids: &[u32], wish: &str) {
        let desk = self.desk(tab);
        if self.lend(project, |play| play.run_again(desk, ids, wish)) {
            self.wake();
            let base = Self::base_of(&project.book);
            let slate = self.slate_mut(tab);
            let is_at_end = slate.is_at_end;
            slate.begun();
            slate.is_at_end = is_at_end;
            if desk == Desk::Story {
                project.page.end_news();
                self.base = Some(base);
            }
        }
    }

    pub fn copied(&self, book: &Book, tab: Tab, id: u32) -> String {
        if tab == Tab::Talk {
            return unmarked(&self.taken(book, id));
        }
        let piece = book.pieces.iter().find(|piece| piece.id == id);
        let text = piece.map_or("", |piece| &piece.text);
        if is_script(text) {
            text.to_owned()
        } else {
            unmarked(text)
        }
    }

    pub fn answers_from(&mut self, project: &Project, id: u32) -> Vec<u32> {
        self.play.book = project.book.clone();
        let mut answers = vec![id];
        answers.extend(self.play.answers_after(Desk::Story, id));
        answers
    }

    pub fn choose(&mut self, project: &mut Project, desk: Desk, id: u32, take: usize) {
        if !self.is_busy_at(desk) {
            self.lend(project, |play| play.choose(desk, id, take));
        }
    }
}
