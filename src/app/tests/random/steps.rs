use super::*;

pub const FIELDS: [Field; 9] = [
    Field::Name,
    Field::Who,
    Field::Look,
    Field::Speech,
    Field::Wants,
    Field::Hides,
    Field::Stands,
    Field::Knows,
    Field::History,
];

type Step = fn(&mut Walk) -> Option<May>;

const STEPS: [(&str, Step); 70] = [
    ("types on the page", Walk::type_on_page),
    ("types on the page", Walk::type_on_page),
    ("erases on the page", Walk::erase_on_page),
    ("sends a turn", Walk::say),
    ("sends a turn", Walk::say),
    ("writes a turn again", Walk::again),
    ("chooses a version", Walk::choose),
    ("chooses a version", Walk::choose),
    ("takes a turn out", Walk::take_out),
    ("takes a turn out", Walk::take_out),
    ("corrects a turn", Walk::correct),
    ("asks in the side chat", Walk::ask),
    ("makes a card", Walk::new_card),
    ("names a card", Walk::name_card),
    ("fills a card", Walk::fill_card),
    ("fills a card", Walk::fill_card),
    ("ties two cards", Walk::tie_card),
    ("deletes a card", Walk::drop_card),
    ("makes a page", Walk::new_note),
    ("fills a page", Walk::fill_note),
    ("fills a page", Walk::fill_note),
    ("deletes a page", Walk::drop_note),
    ("ties an event", Walk::touch_line),
    ("writes on the idea", Walk::idea),
    ("makes a point", Walk::new_point),
    ("fills a point", Walk::fill_point),
    ("moves a point", Walk::move_point),
    ("keeps a thought", Walk::think),
    ("fills the front", Walk::leaf),
    ("adds a word", Walk::know),
    ("makes a chapter", Walk::new_chapter),
    ("names a chapter", Walk::name_chapter),
    ("moves a chapter", Walk::move_chapter),
    ("splits a chapter", Walk::split_chapter),
    ("joins a chapter", Walk::join_chapter),
    ("deletes a chapter", Walk::drop_chapter),
    ("makes a pad", Walk::new_pad),
    ("fills a pad", Walk::fill_pad),
    ("puts a pad into the book", Walk::put_pad),
    ("takes a turn to a pad", Walk::take_to_pad),
    ("deletes a pad", Walk::drop_pad),
    ("replaces everywhere", Walk::replace_all),
    ("replaces everywhere", Walk::replace_all),
    ("pastes over turns", Walk::paste_over),
    ("pastes over turns", Walk::paste_over),
    ("writes in italics", Walk::dress_up),
    ("writes in italics", Walk::dress_up),
    ("sends a turn and does not wait", Walk::send),
    ("hears a part of an answer", Walk::hear_part),
    ("hears the answers", Walk::hear_all),
    ("lets the notes be taken", Walk::rest),
    ("corrects a question", Walk::correct_question),
    ("links a storyline", Walk::link),
    ("drags something", Walk::drag),
    ("deletes a point", Walk::drop_point),
    ("makes a chapter of a point", Walk::chapter_of),
    ("renames the book", Walk::rename_book),
    ("names a pad", Walk::name_pad),
    ("puts a passage back", Walk::back_to_the_chapter),
    ("uses an idea", Walk::use_thought),
    ("deletes an idea", Walk::drop_thought),
    ("changes the kind of a chapter", Walk::shape_chapter),
    ("plans the chapters", Walk::plan),
    ("joins a point", Walk::join_point),
    ("has written a point", Walk::stand_point),
    ("moves the place of a pad", Walk::move_pin),
    ("empties a pad", Walk::empty_pad),
    ("undoes on a pad", Walk::undo_pad),
    ("brings an old version back", Walk::restore),
    ("deletes a side chat", Walk::drop_chat),
];

impl Walk {
    pub fn chapter(&mut self) -> Option<u32> {
        let ids: Vec<u32> = self.rig.book().chapters.iter().map(|own| own.id).collect();
        self.pick(&ids)
    }

    fn turn(&mut self) -> Option<u32> {
        let ids: Vec<u32> = self.rig.book().pieces.iter().map(|own| own.id).collect();
        self.pick(&ids)
    }

    fn go_somewhere(&mut self) -> Option<()> {
        self.rig.project().show_book();
        let page = &self.rig.project().page;
        let texts: Vec<String> = page.pages.sheets.iter().map(|own| own.text()).collect();
        let sheet = self.one(texts.len())?;
        let text = &texts[sheet];
        let gaps = text.match_indices(' ').map(|(at, _)| at);
        let places: Vec<usize> = gaps.chain([0, text.len()]).collect();
        let at = self.pick(&places)?;
        self.rig.project().page.go(Place { sheet, at });
        Some(())
    }

    fn type_on_page(&mut self) -> Option<May> {
        self.go_somewhere()?;
        let word = self.word();
        let touched = self.selected_turns();
        self.rig.write(&format!(" {word} "));
        Some(May::change(&[TEXT, "title "]).at(touched))
    }

    fn select(&mut self) -> Option<May> {
        self.go_somewhere()?;
        for _ in 0..self.one(40)? + 1 {
            self.rig.act(Act::Go(Motion::By(Way::WordRight), true));
        }
        let mut may = May::change(&[TEXT, "title "]).at(self.selected_turns());
        let page = &self.rig.app.project.as_ref()?.page;
        may.lost = marks(&page.selected());
        let sheets = page.pages.sheets.iter();
        let near = [page.from.sheet, page.at.sheet];
        let near = sheets
            .enumerate()
            .filter(|(place, _)| near.contains(place) || near.contains(&(place + 1)));
        let ends = near.flat_map(|(_, own)| marks(&own.text()));
        may.ends = ends.collect();
        let pieces = self.rig.book().pieces.iter();
        let own = pieces.filter(|piece| may.touched.contains(&piece.id));
        let takes: Vec<String> = own.flat_map(|piece| piece.takes.clone()).collect();
        may.lost.extend(takes.iter().flat_map(|take| marks(take)));
        Some(may)
    }

    fn erase_on_page(&mut self) -> Option<May> {
        let may = self.select()?;
        self.rig.act(Act::Erase(Way::Right));
        Some(may)
    }

    fn paste_over(&mut self) -> Option<May> {
        let may = self.select()?;
        let (one, two) = (self.word(), self.word());
        let text = self.pick(&[
            one.clone(),
            format!("{one} waits.\n\n{two} comes."),
            format!("{one}.\n\n{two}.\n\nNobody.\n\nNothing."),
        ])?;
        self.rig.write(&format!(" {text} "));
        Some(may)
    }

    fn dress_up(&mut self) -> Option<May> {
        let mut may = self.select()?;
        (may.lost, may.ends) = (BTreeSet::new(), BTreeSet::new());
        may.is_only_dress = true;
        let look = self.pick(&[Pick::Italic, Pick::Bold])?;
        self.rig.act(Act::Look(look));
        Some(may)
    }

    fn replace_all(&mut self) -> Option<May> {
        self.rig.project().show_book();
        let word = self.pick(&["Mara", "the", "waits", "lamp"])?;
        let new = self.pick(&["", "Q", "QQQQQQQQQQQQQQQQ"])?;
        self.rig.follow(Command::Find);
        self.rig.tell(Message::Type(Line::Find, word.into()));
        self.rig.tell(Message::Type(Line::New, new.into()));
        let small = word.to_lowercase();
        let pieces = self.rig.book().pieces.iter();
        let hit = pieces.filter(|piece| piece.text.to_lowercase().contains(&small));
        let touched = hit.map(|piece| piece.id).collect();
        self.rig.follow(Command::Replace(true));
        self.rig.tell(Message::Escape);
        Some(May {
            swapped: Some(small),
            ..May::change(&[TEXT, "title "]).at(touched)
        })
    }

    fn send(&mut self) -> Option<May> {
        self.rig.tell(own(Own::Tab(Tab::Story)));
        let word = self.word();
        self.rig.say(&format!("Jem waits and says {word}."));
        Some(May::change(&[TEXT]).told())
    }

    fn say(&mut self) -> Option<May> {
        let may = self.send();
        self.end_answers();
        may
    }

    fn hear_part(&mut self) -> Option<May> {
        self.listen();
        let number = self.asked.as_ref()?.number;
        let part = Heard::Piece("Mara lifts the lamp. ".into());
        self.rig.app.play_heard(number, part);
        self.rig.tell(Message::Nothing);
        Some(May::change(&[TEXT]).told())
    }

    fn hear_all(&mut self) -> Option<May> {
        self.end_answers();
        Some(May::change(&[TEXT]).told())
    }

    fn rest(&mut self) -> Option<May> {
        let start = Instant::now();
        for seconds in [1, 80, 160, 240] {
            let now = start + Duration::from_secs(seconds);
            self.rig.tell(Message::Tick(now));
            self.end_answers();
        }
        Some(May::change(&[TEXT]).told())
    }

    pub fn listen(&mut self) {
        let new = self.rig.app.play_asked();
        self.asked = new.or_else(|| self.asked.take());
    }

    pub fn end_answers(&mut self) {
        for _ in 0..20 {
            self.listen();
            let Some(question) = self.asked.take() else {
                break;
            };
            let text = match question.form {
                None => self.pick(&[GOOSE, RAIN]).unwrap_or(GOOSE).to_owned(),
                Some(_) => serde_json::json!({
                    "happened": "Mara and Rook wait.", "place": "the mill", "new": ["Rook"],
                    "here": ["Jem", "Mara"], "left": [], "open": "", "mood": "tense",
                    "people": ["Jem", "Mara", "Rook"],
                    "ties": [{"one": "Jem", "other": "Mara", "how": "strangers who have met"}],
                    "changes": [{"name": "Mara", "what": "Mara lets Jem stay at the inn."}],
                    "places": [{"name": "the inn", "inside": "", "about": "The inn is warm."}],
                    "world": [], "goes_on": [], "line": "The lamp = who lights the lamp",
                    "events": [{"name": "The lamp", "weight": "main", "about": "Mara lifts the lamp."}],
                })
                .to_string(),
            };
            self.rig.app.play_heard(question.number, Heard::End(text));
            self.rig.tell(Message::Nothing);
        }
    }

    fn again(&mut self) -> Option<May> {
        let id = self.turn()?;
        self.rig.tell(own(Own::Again(id)));
        self.end_answers();
        Some(May::change(&[TEXT]).at(vec![id]).told())
    }

    fn choose(&mut self) -> Option<May> {
        let id = self.turn()?;
        let place = self.rig.book().place_of(id)?;
        let count = self.rig.book().pieces[place].takes.len();
        let take = self.one(count)?;
        self.rig.tell(own(Own::Choose(id, take)));
        Some(May::change(&[TEXT]).at(vec![id]))
    }

    fn take_out(&mut self) -> Option<May> {
        let id = self.turn()?;
        let place = self.rig.book().place_of(id)?;
        let piece = &self.rig.book().pieces[place];
        let texts = piece.takes.iter().chain([&piece.text]);
        let lost = texts.flat_map(|text| marks(text)).collect();
        self.rig.tell(own(Own::TakeOut(id)));
        Some(May {
            lost,
            ..May::change(&[TEXT]).at(vec![id])
        })
    }

    fn correct(&mut self) -> Option<May> {
        let id = self.turn()?;
        let place = self.rig.book().place_of(id)?;
        let word = self.word();
        let text = format!("{} {word}", self.rig.book().pieces[place].text);
        self.rig.tell(own(Own::Edit(id)));
        self.rig.tell(own(Own::Edited(Action::SelectAll)));
        let paste = Edit::Paste(Arc::new(text));
        self.rig.tell(own(Own::Edited(Action::Edit(paste))));
        self.rig.tell(own(Own::Keep));
        Some(May::change(&[TEXT]).at(vec![id]))
    }

    fn ask(&mut self) -> Option<May> {
        self.listen();
        if self.asked.is_some() || !self.rig.app.seat().is_idle() {
            return None;
        }
        self.rig.talk();
        let word = self.word();
        self.rig.say(&format!("Who is {word}?"));
        self.end_answers();
        self.rig.tell(own(Own::Tab(Tab::Story)));
        Some(May::quiet(&["chat "]).told())
    }

    fn new_card(&mut self) -> Option<May> {
        self.rig.follow(Command::NewCard);
        Some(May::change(&[]))
    }

    fn card(&mut self) -> Option<String> {
        let cast = self.rig.book().stage.cast.iter();
        let names: Vec<String> = cast.map(|card| card.name.clone()).collect();
        self.pick(&names)
    }

    fn name_card(&mut self) -> Option<May> {
        let name = self.card()?;
        self.rig.tell(Message::Choose(Chosen::Card(name.clone())));
        let word = self.word();
        self.rig.tell(Message::Type(Line::Name, word.clone()));
        self.rig.follow(Command::TakeCardName);
        let own = format!("card {name} ");
        let new = format!("card {word} ");
        let mut may = May::change(&[&own, &new, "card "]);
        may.spots.pop();
        let to = [format!(" to {name}"), format!(" to {word}")];
        let cast = self.rig.book().stage.cast.iter();
        let ties = cast.flat_map(|card| to.iter().map(|to| format!("card {}{to}", card.name)));
        may.spots.extend(ties);
        Some(may)
    }

    fn fill_card(&mut self) -> Option<May> {
        let name = self.card()?;
        self.rig.tell(Message::Choose(Chosen::Card(name.clone())));
        let field = self.pick(&FIELDS[1..])?;
        let word = self.word();
        self.rig.put(&Key::Card(field), &word);
        Some(May::change(&[&format!("card {name} {field:?}")]))
    }

    fn tie_card(&mut self) -> Option<May> {
        let (one, two) = (self.card()?, self.card()?);
        if one == two {
            return None;
        }
        self.rig.tell(Message::Choose(Chosen::Card(one.clone())));
        self.rig.tell(Message::Relate(two.clone()));
        let card = fields::card(self.rig.book(), &one)?;
        let place = card.relations.iter().position(|own| own.to == two)?;
        let word = self.word();
        self.rig.put(&Key::Relation(place), &word);
        Some(May::change(&[&format!("card {one} to {two}")]))
    }

    fn drop_card(&mut self) -> Option<May> {
        let name = self.card()?;
        self.rig.follow(Command::RemoveCard(name.clone()));
        let cast = self.rig.book().stage.cast.iter();
        let ties = cast.map(|card| format!("card {} to {name}", card.name));
        let mut spots: Vec<String> = ties.collect();
        if fields::card(self.rig.book(), &name).is_some() {
            spots.clear();
        } else {
            spots.push(format!("card {name} "));
        }
        Some(May {
            spots,
            ..May::default()
        })
    }

    fn new_note(&mut self) -> Option<May> {
        let kind = self.pick(&[Kind::Place, Kind::Event, Kind::Side, Kind::Magic])?;
        self.rig.follow(Command::NewNote(kind));
        Some(May::change(&[]))
    }

    fn note(&mut self) -> Option<u32> {
        let notes = self.rig.book().notes.iter();
        let ids: Vec<u32> = notes.map(|note| note.id).collect();
        self.pick(&ids)
    }

    fn fill_note(&mut self) -> Option<May> {
        let id = self.note()?;
        self.rig.tell(Message::Choose(Chosen::Note(id)));
        let (key, name) = self.pick(&[
            (Key::Name, "name"),
            (Key::Text, "text"),
            (Key::Page, "page"),
        ])?;
        let word = self.word();
        self.rig.put(&key, &word);
        Some(May::change(&[&format!("note {id} {name}")]))
    }

    fn drop_note(&mut self) -> Option<May> {
        let id = self.note()?;
        self.rig.follow(Command::RemoveNote(id));
        let is_gone = fields::note(self.rig.book(), id).is_none();
        let own = format!("note {id} ");
        Some(if is_gone {
            May::change(&[&own, "link "])
        } else {
            May::default()
        })
    }

    fn touch_line(&mut self) -> Option<May> {
        let notes = &self.rig.book().notes;
        let of = |kinds: &[Kind]| -> Vec<u32> {
            let own = notes.iter().filter(|note| kinds.contains(&note.kind));
            own.map(|note| note.id).collect()
        };
        let (events, lines) = (of(&[Kind::Event]), of(&[Kind::Side, Kind::Main]));
        let (event, line) = (self.pick(&events)?, self.pick(&lines)?);
        self.rig
            .tell(Message::Lanes(LaneAct::Do(Deed::Touch(event, line, true))));
        Some(May::default())
    }

    fn idea(&mut self) -> Option<May> {
        let part = self.pick(&Part::ALL)?;
        self.rig.tell(Message::Section(Section::Idea));
        let word = self.word();
        self.rig.put(&Key::Idea(part), &word);
        Some(May::change(&[&format!("idea {part:?}")]))
    }

    pub fn point(&mut self) -> Option<u32> {
        let mut ids = Vec::new();
        each_point(&self.rig.book().points, &mut |point| ids.push(point.id));
        self.pick(&ids)
    }

    fn new_point(&mut self) -> Option<May> {
        self.rig.tell(Message::Section(Section::Idea));
        let near = self.point();
        let is_under = self.one(2) == Some(0);
        self.rig.follow(match near {
            Some(id) if is_under => Command::PointUnder(id),
            near => Command::NewPoint(near),
        });
        Some(May::change(&[]))
    }

    fn fill_point(&mut self) -> Option<May> {
        self.rig.tell(Message::Section(Section::Idea));
        let id = self.point()?;
        let word = self.word();
        self.rig.put(&Key::Point(id), &word);
        Some(May::change(&[&format!("point {id}")]))
    }

    fn move_point(&mut self) -> Option<May> {
        let id = self.point()?;
        let way = self.pick(&[Shift::Up, Shift::Down, Shift::In, Shift::Out])?;
        self.rig.follow(Command::ShiftPoint(id, way));
        Some(May::default())
    }

    fn think(&mut self) -> Option<May> {
        self.rig.follow(Command::Think);
        let word = self.word();
        self.rig.tell(Message::Type(Line::Thought, word));
        self.rig.follow(Command::KeepThought);
        Some(May::change(&["thought "]))
    }

    fn leaf(&mut self) -> Option<May> {
        let leaf = self.pick(&Leaf::ALL)?;
        let word = self.word();
        let book = self.rig.book().clone();
        let fields = &mut self.rig.project().fields;
        fields.fill(vec![Key::Leaf(leaf)], &book, &Chosen::Nothing);
        self.rig.put(&Key::Leaf(leaf), &word);
        Some(May::change(&[&format!("leaf {leaf:?}")]))
    }

    fn know(&mut self) -> Option<May> {
        let word = self.word();
        self.rig.follow(Command::Spell(Spell::Know(word, false)));
        Some(May::quiet(&["word "]))
    }

    fn new_chapter(&mut self) -> Option<May> {
        let near = self.chapter()?;
        self.rig.follow(Command::NewAfter(near));
        Some(May::change(&[]))
    }

    fn name_chapter(&mut self) -> Option<May> {
        let id = self.chapter()?;
        let word = self.word();
        self.rig.follow(Command::NameChapter(id));
        self.rig.tell(Message::Type(Line::Name, word));
        self.rig.follow(Command::TakeName);
        Some(May::change(&[&format!("title {id}")]))
    }

    fn move_chapter(&mut self) -> Option<May> {
        let id = self.chapter()?;
        let is_down = self.one(2) == Some(0);
        self.rig.follow(Command::MoveChapter(id, is_down));
        Some(May::default())
    }

    fn split_chapter(&mut self) -> Option<May> {
        self.go_somewhere()?;
        let touched = self.selected_turns();
        self.rig.follow(Command::SplitChapter);
        Some(May::change(&[TEXT]).at(touched))
    }

    fn join_chapter(&mut self) -> Option<May> {
        let id = self.chapter()?;
        self.rig.follow(Command::JoinChapter(id));
        Some(May::change(&[TEXT, "title "]))
    }

    fn drop_chapter(&mut self) -> Option<May> {
        let id = self.chapter()?;
        let book = self.rig.book();
        let pieces = book.pieces.iter().filter(|piece| piece.chapter == id);
        let touched = pieces.clone().map(|piece| piece.id).collect();
        let texts = pieces.flat_map(|piece| piece.takes.iter().chain([&piece.text]));
        let lost = texts.flat_map(|text| marks(text)).collect();
        self.rig.follow(Command::RemoveChapter(id));
        Some(May {
            lost,
            ..May::change(&[&format!("{TEXT}{id}"), &format!("title {id}")]).at(touched)
        })
    }

    fn new_pad(&mut self) -> Option<May> {
        if self.one(2) == Some(0) {
            self.go_somewhere()?;
            self.rig.follow(Command::PadHere(true));
        } else {
            self.rig.follow(Command::NewPad);
        }
        let word = self.word();
        self.rig.write(&format!("{word} on a pad."));
        self.rig.project().show_book();
        Some(May::quiet(&["pad "]))
    }

    pub fn pad(&mut self) -> Option<u32> {
        let ids: Vec<u32> = self.rig.book().pads.iter().map(|pad| pad.id).collect();
        self.pick(&ids)
    }

    fn fill_pad(&mut self) -> Option<May> {
        let id = self.pad()?;
        self.rig.follow(Command::OpenPad(id));
        let word = self.word();
        self.rig.write(&format!("{word} "));
        Some(May::quiet(&[&format!("pad {id} text")]))
    }

    fn put_pad(&mut self) -> Option<May> {
        let id = self.pad()?;
        self.rig.follow(Command::OpenPad(id));
        let touched = self.turns_near_pin(id);
        self.rig.follow(Command::PutPad(id));
        self.rig.follow(Command::ClosePad(id));
        Some(May::change(&[TEXT]).at(touched))
    }

    fn take_to_pad(&mut self) -> Option<May> {
        let id = self.turn()?;
        self.rig.follow(Command::Take(Take::Turn(id)));
        Some(May::quiet(&["pad "]))
    }

    fn drop_pad(&mut self) -> Option<May> {
        let id = self.pad()?;
        self.rig.follow(Command::RemovePad(id));
        Some(May::change(&[&format!("pad {id} ")]))
    }

    fn selected_turns(&self) -> Vec<u32> {
        let project = self.rig.app.project.as_ref();
        let Some(project) = project else {
            return Vec::new();
        };
        let page = &project.page;
        let (from, until) = (page.from.min(page.at), page.from.max(page.at));
        let mut ids = Vec::new();
        for (place, sheet) in page.pages.sheets.iter().enumerate() {
            if !(from.sheet..=until.sheet).contains(&place) {
                continue;
            }
            let title = project.book.chapter(sheet.id);
            let title = title.map_or(0, |own| own.title.len() + 2);
            let own = |at: usize| at.saturating_sub(title);
            let start = if place == from.sheet { own(from.at) } else { 0 };
            let end = if place == until.sheet {
                own(until.at)
            } else {
                usize::MAX
            };
            let seams = project.book.seams(sheet.id).into_iter();
            let near = seams.filter(|(range, ..)| {
                range.start <= end.saturating_add(8) && start <= range.end + 8
            });
            ids.extend(near.map(|(_, id, _)| id));
        }
        ids
    }

    fn turns_near_pin(&self, id: u32) -> Vec<u32> {
        let book = self.rig.book();
        let pin = book.pad(id).and_then(|pad| pad.pin.clone());
        let chapter = pin.map_or(0, |pin| pin.chapter);
        let pieces = book.pieces.iter();
        let own = pieces.filter(|piece| piece.chapter == chapter && piece.text.contains("\n\n"));
        own.map(|piece| piece.id).collect()
    }

    fn correct_question(&mut self) -> Option<May> {
        self.rig.talk();
        let desk = self.rig.app.seat().talk_desk();
        let pieces = self.rig.book().leaf(desk).iter();
        let own_ones = pieces.filter(|piece| piece.by == By::Writer);
        let ids: Vec<u32> = own_ones.map(|piece| piece.id).collect();
        let Some(id) = self.pick(&ids) else {
            self.rig.tell(own(Own::Tab(Tab::Story)));
            return None;
        };
        let word = self.word();
        self.rig.tell(own(Own::Edit(id)));
        self.rig.tell(own(Own::Edited(Action::SelectAll)));
        let paste = Edit::Paste(Arc::new(word));
        self.rig.tell(own(Own::Edited(Action::Edit(paste))));
        self.rig.tell(own(Own::Keep));
        self.rig.tell(own(Own::Tab(Tab::Story)));
        Some(May::change(&["chat "]))
    }

    fn link(&mut self) -> Option<May> {
        let notes = &self.rig.book().notes;
        let of = |kinds: &[Kind]| -> Vec<u32> {
            let own = notes.iter().filter(|note| kinds.contains(&note.kind));
            own.map(|note| note.id).collect()
        };
        let events = of(&[Kind::Event, Kind::Minor]);
        let lines = of(&[Kind::Side, Kind::Main]);
        let (event, line) = (self.pick(&events)?, self.pick(&lines)?);
        let other = self.pick(&lines).filter(|other| *other != line);
        let deed = self.pick(&[
            Deed::Branch(event),
            Deed::Leave(event, line, other),
            Deed::Join(event, line, other),
        ])?;
        self.rig.tell(Message::Lanes(LaneAct::Do(deed)));
        Some(May::change(&["link "]))
    }

    fn drag(&mut self) -> Option<May> {
        let thoughts = self.rig.book().thoughts.iter();
        let thoughts: Vec<u32> = thoughts.map(|own| own.id).collect();
        let thought = self.pick(&thoughts);
        let (note, card) = (self.note(), self.card());
        let (point, chapter) = (self.point(), self.chapter()?);
        let thing = self.pick(&[
            thought.map(Thing::Thought),
            thought.map(Thing::Thought),
            point.map(Thing::Point),
            note.map(Thing::Note),
            card.map(Thing::Card),
            Some(Thing::Chapter(chapter)),
        ])??;
        let (note, chapter) = (self.note(), self.chapter()?);
        let (point, card) = (self.point(), self.card());
        let goal = self.pick(&[
            note.map(Goal::Note),
            card.map(Goal::Card),
            point.map(Goal::Point),
            Some(Goal::Chapter(chapter)),
            Some(Goal::Kind(Kind::World, String::new())),
        ])??;
        let side = self.pick(&[Side::Before, Side::Inside, Side::After])?;
        let words = |rig: &Rig, id: u32| {
            let mut thoughts = rig.book().thoughts.iter();
            thoughts
                .find(|own| own.id == id)
                .map(|own| own.text.clone())
        };
        let text = match &thing {
            Thing::Thought(id) => words(&self.rig, *id),
            _ => None,
        };
        let kind = |rig: &Rig| match &thing {
            Thing::Note(id) => fields::note(rig.book(), *id).map(|own| own.kind),
            _ => None,
        };
        let old = kind(&self.rig);
        self.rig.tell(Message::Lift(Some(thing.clone())));
        self.rig.tell(Message::Drop(goal.clone(), side));
        if kind(&self.rig) != old {
            return Some(May::change(&["link "]));
        }
        let Thing::Thought(id) = thing else {
            return Some(May::default());
        };
        let text = text?;
        let all = typed(self.rig.book());
        if !all.values().any(|own| own.contains(&text)) {
            self.fail(&format!("the idea {text} went to {goal:?} and is lost"));
        }
        let goal = match goal {
            Goal::Card(name) => format!("card {name} page"),
            Goal::Note(id) => format!("note {id} page"),
            _ => format!("thought {id}"),
        };
        Some(May::change(&[&format!("thought {id}"), &goal]))
    }

    fn drop_point(&mut self) -> Option<May> {
        let id = self.point()?;
        let mut spots = Vec::new();
        let point = self.rig.book().point(id)?;
        each_point(std::slice::from_ref(point), &mut |own| {
            spots.push(format!("point {}", own.id));
        });
        self.rig.follow(Command::RemovePoint(id));
        Some(May {
            spots,
            ..May::default()
        })
    }

    fn chapter_of(&mut self) -> Option<May> {
        let id = self.point()?;
        self.rig.follow(Command::ChapterOf(id));
        Some(May::default())
    }

    fn rename_book(&mut self) -> Option<May> {
        let word = self.word();
        let folder = self.rig.project().folder.clone();
        self.rig.app.popup = Some(Popup::Name(Named::Book(folder), word));
        self.rig.follow(Command::TakeName);
        Some(May::quiet(&["book title"]))
    }

    fn name_pad(&mut self) -> Option<May> {
        let id = self.pad()?;
        let word = self.word();
        self.rig.follow(Command::NamePad(id));
        self.rig.tell(Message::Type(Line::Name, word));
        self.rig.follow(Command::TakeName);
        Some(May::quiet(&[&format!("pad {id} name")]))
    }

    fn back_to_the_chapter(&mut self) -> Option<May> {
        let id = self.pad()?;
        self.rig.book().pad(id)?.passage.as_ref()?;
        self.rig.follow(Command::OpenPad(id));
        let before = in_text(self.rig.book());
        let touched = self.rig.book().pieces.iter().map(|own| own.id).collect();
        self.rig.follow(Command::Take(Take::Back(id)));
        let after = in_text(self.rig.book());
        self.rig.follow(Command::ClosePad(id));
        Some(May {
            lost: before.difference(&after).cloned().collect(),
            ..May::change(&[TEXT]).at(touched)
        })
    }

    pub fn step(&mut self) -> Option<May> {
        let (name, step) = self.pick(&STEPS)?;
        self.told.push(name.to_owned());
        step(self)
    }
}
