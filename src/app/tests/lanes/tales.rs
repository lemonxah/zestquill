use quill_book::{Book, Kind, Note, Stand, State};

struct Tale {
    book: Book,
    chapters: Vec<u32>,
}

impl Tale {
    fn line(&mut self, kind: Kind, name: &str, text: &str) -> u32 {
        self.book.note(Note::new(kind, name, text))
    }

    fn event(&mut self, kind: Kind, name: &str, when: &str, at: usize, lines: &[u32]) -> u32 {
        let id = self.book.note(Note {
            when: when.into(),
            chapter: self.chapters.get(at).copied(),
            knows: vec!["Jem".into(), "Mara".into()],
            ..Note::new(kind, name, "Nobody at the ford speaks of it.")
        });
        self.book.touch_lines(id, lines);
        id
    }

    fn state(&mut self, line: u32, state: State) {
        let mut notes = self.book.notes.iter_mut();
        notes.find(|own| own.id == line).unwrap().state = state;
    }
}

pub fn small(book: &Book) -> Book {
    let mut book = book.clone();
    for title in ["Thursday", "Two riders", "The ford is closed"] {
        let id = book.new_chapter(title);
        if title == "Thursday" {
            book.rewrite(id, "The bell rang twice before noon.");
        }
    }
    let chapters = book.chapters.iter().map(|own| own.id).collect();
    let mut tale = Tale { book, chapters };
    let letter = tale.line(Kind::Main, "Who wrote the letter?", "Jem carries it.");
    let dog = tale.line(Kind::Side, "The dog under the floor", "Mara hides it.");
    let years = "eleven years ago";
    tale.event(Kind::History, "The last war", "forty years ago", 99, &[]);
    tale.event(Kind::Event, "Mara writes the letter", years, 99, &[letter]);
    let first = tale.event(
        Kind::Event,
        "Jem reaches the inn",
        "12 November",
        0,
        &[letter],
    );
    tale.event(Kind::Minor, "A dog barks", "12 November", 0, &[dog]);
    tale.event(
        Kind::Minor,
        "The note beside the bowl",
        "13 November",
        1,
        &[letter],
    );
    tale.event(
        Kind::Event,
        "Jem finds the cellar",
        "14 November",
        2,
        &[dog],
    );
    let last = tale.event(
        Kind::Event,
        "Two riders come from the north and ask for the letter",
        "15 November",
        3,
        &[letter, dog],
    );
    tale.event(Kind::Minor, "The bridge falls", "", 3, &[]);
    tale.event(Kind::Event, "The letter is read aloud", "", 4, &[letter]);
    tale.book.leave_at(dog, first, None);
    tale.book.join_at(dog, last, Some(letter));
    let point = tale
        .book
        .add_point(None, "Mara says who the dog belongs to")
        .unwrap();
    let chapter = tale.chapters[2];
    let point = tale.book.point_mut(point).unwrap();
    (point.chapter, point.lines) = (Some(chapter), vec![dog]);
    point.stand = Stand::Planned;
    tale.book
}

const LINES: [&str; 12] = [
    "Who wrote the letter?",
    "The dog under the floor",
    "Mara and her daughter",
    "The road to the north",
    "What the riders want",
    "The miller\u{2019}s debt",
    "The closed ford",
    "Tam does not write",
    "The bell that rings alone",
    "Ilse comes home",
    "The horse of Old Berrin",
    "A map with a hole in it",
];

const DEEDS: [&str; 10] = [
    "The riders ask at the door",
    "Mara burns a page",
    "Jem counts her coins",
    "Ilse sends a parcel",
    "The bell rings at night",
    "Nobody opens the gate",
    "The miller wants his money",
    "A light is seen on the hill",
    "Old Berrin sells the horse",
    "The water rises over the stones",
];

pub fn large(book: &Book) -> Book {
    let mut book = book.clone();
    for count in 3..=40 {
        let id = book.new_chapter(&format!("Day {count} on the road"));
        if count < 26 {
            book.rewrite(id, "It rained until the evening.");
        }
    }
    let chapters = book.chapters.iter().map(|own| own.id).collect();
    let mut tale = Tale { book, chapters };
    let lines: Vec<u32> = LINES
        .iter()
        .enumerate()
        .map(|(at, name)| {
            let kind = if at % 3 == 0 { Kind::Main } else { Kind::Side };
            tale.line(kind, name, "")
        })
        .collect();
    let mut events = Vec::new();
    for count in 0..300 {
        let kind = if count % 4 == 0 {
            Kind::Event
        } else {
            Kind::Minor
        };
        let own = (count * 7 + count / 11) % 12;
        let more = (own + 3) % 12;
        let own = if count % 23 == 0 {
            vec![lines[own], lines[more]]
        } else {
            vec![lines[own]]
        };
        let name = format!("{} {}", DEEDS[count % 10], count + 1);
        let when = format!("{} March", 1 + count / 10);
        let id = tale.event(kind, &name, &when, count * 40 / 300, &own);
        events.push((id, own[0]));
    }
    for (at, line) in lines.iter().enumerate().filter(|(at, _)| at % 3 != 0) {
        let other = lines[at / 3 * 3];
        let mut own = events.iter().filter(|(_, own)| *own == other).skip(at);
        let start = own.next().unwrap().0;
        tale.book.leave_at(*line, start, Some(other));
        if at % 2 == 0 {
            let end = own.nth(9).unwrap().0;
            tale.book.join_at(*line, end, Some(other));
        }
    }
    tale.book.set_idea(lines[5], true);
    tale.state(lines[7], State::Closed);
    tale.state(lines[6], State::Closed);
    tale.book
}
