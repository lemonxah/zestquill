use crate::dead;
use crate::known::{brief, ended, lasting, named, place, place_note};
use crate::prompts::{LIMITS, MILD, OPEN, head};
use crate::recall::{self, Shared};
use crate::said::quotes;
use crate::settled::Settled;
use quill_book::Ask;
use quill_book::book::{Book, By, Card, Field, Piece};
use quill_book::mark::{is_break, unmarked};
use quill_book::moment::Moment;
use quill_book::notes::roots;
use quill_book::points::walk;
use quill_book::words::{count, has_words, listed, plain};
use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

const TOLD: usize = 700;
const EACH: (usize, usize) = (12, 120);
const LAW: usize = 320;
const NOTES: usize = 450;
const PASSAGES: usize = 900;
const MOST_PASSAGES: usize = 14;
const LAST: usize = 300;
const WHOLE: usize = 3000;
const FIRST: usize = 80;
const BEGINNING: usize = 400;
const NEWEST: usize = 3;
const MOST_NAMED: usize = 3;
const LINE: usize = 60;
const DRAFT: usize = 500;
const TURNS: usize = 900;
const MOST_TURNS: usize = 16;
const PLAN: usize = 260;
const POINT: usize = 30;
const FIELD: usize = 40;
const TIE: usize = 20;
const MOST_TIES: usize = 12;
const MOST_SHEETS: usize = 8;
const MOST_HEADS: usize = 30;
const SMALL: usize = 25;
const BEFORE: f32 = 0.5;
const LATE: f32 = 0.4;
const LEAST: usize = 6;
const SAME: usize = 8;
const QUOTES: [&str; 18] = [
    "line",
    "lines",
    "sentence",
    "sentences",
    "paragraph",
    "paragraphs",
    "passage",
    "quote",
    "text",
    "wording",
    "words",
    "says",
    "say",
    "wrote",
    "written",
    "first",
    "beginning",
    "last",
];
const STARTS: [&str; 9] = [
    "first",
    "begin",
    "begins",
    "beginning",
    "start",
    "starts",
    "started",
    "opening",
    "earliest",
];
const COMMON: [&str; 52] = [
    "what",
    "when",
    "where",
    "which",
    "whom",
    "whose",
    "does",
    "know",
    "knows",
    "about",
    "could",
    "would",
    "should",
    "happen",
    "happens",
    "happened",
    "next",
    "that",
    "this",
    "these",
    "those",
    "they",
    "them",
    "their",
    "there",
    "then",
    "have",
    "will",
    "with",
    "from",
    "into",
    "been",
    "were",
    "tell",
    "give",
    "make",
    "think",
    "story",
    "book",
    "chapter",
    "scene",
    "character",
    "characters",
    "people",
    "person",
    "logical",
    "please",
    "idea",
    "ideas",
    "still",
    "right",
    "really",
];

pub struct Told {
    pub system: String,
    pub words: String,
    pub used: Vec<recall::Chosen>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Passage {
    chapter: u32,
    scene: usize,
    text: String,
    is_break: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sight {
    Whole,
    Chapter,
    Inside,
}

pub fn seen_from<'a>(book: &'a Book, ask: &Ask) -> (Cow<'a, Book>, Sight) {
    if let Some(inside) = ask.pin.as_ref().and_then(|pin| book.up_to(pin)) {
        return (Cow::Owned(inside), Sight::Inside);
    }
    let sight = if is_whole(book, ask.chapter) {
        Sight::Whole
    } else {
        Sight::Chapter
    };
    (view(book, ask.chapter), sight)
}

pub fn draft(book: &Book, ask: &Ask) -> String {
    let pad = ask.pad.and_then(|pad| book.pad(pad));
    let text = pad.map_or(String::new(), |pad| unmarked(pad.text.trim()));
    let words: Vec<&str> = text.split_inclusive(char::is_whitespace).collect();
    let text = words[words.len().saturating_sub(DRAFT)..].concat();
    if text.is_empty() {
        return text;
    }
    format!(
        "A draft of the author for this place of the story. It is not in the book yet, so nothing of it has happened, and it has no number:\n<draft>\n{text}\n</draft>\n"
    )
}

fn view(book: &Book, at: u32) -> Cow<'_, Book> {
    let last = book.chapters.last().map(|chapter| chapter.id);
    let chapter = Some(at).filter(|id| book.chapter(*id).is_some()).or(last);
    match chapter {
        Some(chapter) => book.at(Moment::end_of(chapter)),
        None => Cow::Borrowed(book),
    }
}

fn is_whole(book: &Book, at: u32) -> bool {
    let is_later = |piece: &Arc<Piece>| book.order(piece.chapter) > book.order(at);
    book.chapter(at).is_none() || !book.pieces.iter().any(is_later)
}

fn passages(book: &Book) -> Vec<Passage> {
    let mut all = Vec::new();
    for chapter in &book.chapters {
        let mut scene = 1;
        for text in book.text(chapter.id).split("\n\n") {
            let is_break = is_break(text);
            scene += usize::from(is_break);
            if !text.trim().is_empty() {
                all.push(Passage {
                    chapter: chapter.id,
                    scene,
                    text: unmarked(text.trim()),
                    is_break,
                });
            }
        }
    }
    all
}

fn code(book: &Book, passage: &Passage) -> String {
    format!("[{}.{}]", book.order(passage.chapter) + 1, passage.scene)
}

fn asked(book: &Book, talk: &[Arc<Piece>]) -> BTreeMap<String, f32> {
    let hers = talk.iter().rev().filter(|piece| piece.by == By::Writer);
    let mut found = BTreeMap::new();
    for (place, piece) in hers.take(2).enumerate() {
        let weight = if place == 0 { 1.0 } else { BEFORE };
        let words = plain(&piece.text);
        let is_rare = |word: &&String| !COMMON.contains(&word.as_str());
        let rare: Vec<&str> = words.iter().filter(is_rare).map(String::as_str).collect();
        let mut wanted = roots(&rare.join(" "));
        let named = book.stage.cast.iter().filter(|card| card.is_named(&words));
        wanted.extend(named.flat_map(Card::names));
        for word in wanted {
            found.entry(word).or_insert(weight);
        }
    }
    found
}

fn found(all: &[Passage], wanted: &BTreeMap<String, f32>, until: usize) -> BTreeSet<usize> {
    let has = |passage: &Passage| -> BTreeSet<&str> {
        let words = roots(&passage.text);
        let short = plain(&passage.text).into_iter();
        let words: BTreeSet<String> = words.into_iter().chain(short).collect();
        let known = wanted.keys().filter(|word| words.contains(*word));
        known.map(String::as_str).collect()
    };
    let known: Vec<BTreeSet<&str>> = all[..until].iter().map(has).collect();
    let mut many: BTreeMap<&str, f32> = BTreeMap::new();
    for word in known.iter().flatten() {
        *many.entry(word).or_default() += 1.0;
    }
    let count_all = until as f32;
    let score = |(place, words): (usize, &BTreeSet<&str>)| {
        let rare = |word: &&str| wanted[*word] * (1.0 + count_all / many[*word]).ln();
        let score: f32 = words.iter().map(rare).sum();
        let late = LATE * place as f32 / count_all;
        (place, if words.is_empty() { 0.0 } else { score + late })
    };
    let mut order: Vec<(usize, f32)> = known.iter().enumerate().map(score).collect();
    order.retain(|(_, score)| *score > 0.0);
    order.sort_by(|one, two| two.1.total_cmp(&one.1));
    let mut chosen = BTreeSet::new();
    let mut left = PASSAGES;
    for (place, _) in order.into_iter().take(MOST_PASSAGES) {
        let is_small = count(&all[place].text) < SMALL;
        for near in [Some(place), is_small.then_some(place + 1)] {
            let Some(near) = near.filter(|near| *near < until) else {
                continue;
            };
            let is_same = all[near].chapter == all[place].chapter && !all[near].is_break;
            let long = count(&all[near].text);
            if is_same && long <= left && chosen.insert(near) {
                left -= long;
            }
        }
    }
    chosen
}

fn asks_for_the_beginning(talk: &[Arc<Piece>]) -> bool {
    let hers = talk.iter().rev().find(|piece| piece.by == By::Writer);
    let words = hers.map_or(Vec::new(), |piece| plain(&piece.text));
    words.iter().any(|word| STARTS.contains(&word.as_str()))
}

fn quoted(book: &Book, talk: &[Arc<Piece>]) -> String {
    let all = passages(book);
    let line = |passage: &Passage| format!("{} {}\n", code(book, passage), passage.text);
    let whole: usize = all.iter().map(|own| count(&own.text)).sum();
    if whole > 0 && whole <= WHOLE {
        let text: String = all.iter().filter(|own| !own.is_break).map(line).collect();
        return format!(
            "The whole text of the book, from its first line to its last, word for word. The first line of it is the first line of the book:\n{text}{}",
            newest(book, talk, &all)
        );
    }
    let most = if asks_for_the_beginning(talk) {
        BEGINNING
    } else {
        FIRST
    };
    let mut left = LAST;
    let last = all.iter().rev().take_while(|own| {
        let long = count(&own.text);
        let is_first = left == LAST;
        let is_fine = is_first || long <= left;
        left = left.saturating_sub(long);
        is_fine
    });
    let from = all.len() - last.count();
    let mut room = most;
    let first = all[..from].iter().take_while(|own| {
        let is_fine = room > 0 && !own.is_break;
        room = room.saturating_sub(count(&own.text));
        is_fine
    });
    let begun = first.count();
    let mut chosen = found(&all, &asked(book, talk), from);
    chosen.retain(|place| *place >= begun);
    let mut text = String::new();
    if begun > 0 {
        let first: String = all[..begun].iter().map(line).collect();
        text.push_str(&format!(
            "The book begins with these lines, word for word:\n{first}"
        ));
    }
    if !chosen.is_empty() {
        text.push_str("Passages of the book that fit to the question:\n");
        text.extend(chosen.into_iter().map(|place| line(&all[place])));
    }
    let last = all[from..].iter().filter(|passage| !passage.is_break);
    let last: String = last.map(line).collect();
    if !last.is_empty() {
        text.push_str(&format!("The last lines that are written:\n{last}"));
    }
    text.push_str(&newest(book, talk, &all));
    text
}

fn newest(book: &Book, talk: &[Arc<Piece>], all: &[Passage]) -> String {
    let hers = talk.iter().rev().find(|piece| piece.by == By::Writer);
    let words = hers.map_or(Vec::new(), |piece| plain(&piece.text));
    let named = book.stage.cast.iter().filter(|card| card.is_named(&words));
    let mut text = String::new();
    for card in named.take(MOST_NAMED) {
        let is_about = |place: &usize| card.is_named(&plain(&all[*place].text));
        let places = (0..all.len()).rev().filter(is_about).take(NEWEST);
        let mut lines = places.map(|place| {
            let passage = &all[place];
            let line = brief(&passage.text, LINE);
            format!("{} {line}\n", code(book, passage))
        });
        if let Some(first) = lines.next() {
            let name = &card.name;
            text.push_str(&format!(
                "The newest line with {name} tells how it is now:\n{first}"
            ));
            let older: String = lines.collect();
            if !older.is_empty() {
                text.push_str(&format!(
                    "Older lines with {name}, no longer true where they differ:\n{older}"
                ));
            }
        }
    }
    text
}

fn told(book: &Book) -> String {
    let each = TOLD / book.chapters.len().max(1);
    let each = each.clamp(EACH.0, EACH.1);
    let mut left = TOLD;
    let mut lines = Vec::new();
    for (place, chapter) in book.chapters.iter().enumerate().rev() {
        let known = brief(&book.summary(chapter.id), each);
        let known = if known.is_empty() {
            let text = book.text(chapter.id);
            let mut paragraphs = text.split("\n\n");
            let first = paragraphs.find(|own| !own.trim().is_empty() && !is_break(own));
            first.map_or(String::new(), |first| {
                format!("begins: {}", brief(&unmarked(first), each.min(SMALL)))
            })
        } else {
            known
        };
        let number = place + 1;
        let heading = book.heading(chapter.id);
        let is_plain = heading == format!("Chapter {number}");
        let name = if is_plain { "" } else { &heading };
        let long = count(&known) + 2;
        if known.is_empty() || long > left {
            continue;
        }
        left -= long;
        lines.push(format!("[{number}] {}\n", ended(&named(name, &known))));
    }
    lines.reverse();
    lines.concat()
}

fn whole_sheet(card: &Card) -> String {
    let mut text = format!("{}.", head(card));
    for field in Field::ALL.into_iter().skip(3) {
        let own = brief(&card.field(field), FIELD);
        if !own.is_empty() {
            text.push_str(&format!(" {}: {}", field.name(), ended(&own)));
        }
    }
    let ties = card.relations.iter().filter(|tie| !tie.text.is_empty());
    for tie in ties.take(MOST_TIES) {
        let own = ended(&brief(&tie.text, TIE));
        text.push_str(&format!(" To {}: {own}", tie.to));
    }
    text
}

fn cast(book: &Book, talk: &[Arc<Piece>]) -> String {
    let words: Vec<String> = talk.iter().flat_map(|piece| plain(&piece.text)).collect();
    let is_near = |card: &&Card| card.is_named(&words) || card.is_here;
    let (mut near, far): (Vec<&Card>, Vec<&Card>) = book.stage.cast.iter().partition(is_near);
    near.sort_by_key(|card| !card.is_named(&words));
    let rest = near.split_off(near.len().min(MOST_SHEETS));
    let mut text = String::new();
    if !near.is_empty() {
        let lines = near.iter().map(|card| format!("- {}\n", whole_sheet(card)));
        text = format!("Cards of the characters:\n{}", lines.collect::<String>());
    }
    let others = rest.into_iter().chain(far).take(MOST_HEADS);
    let others: Vec<String> = others.map(|card| brief(&head(card), 12)).collect();
    if !others.is_empty() {
        text.push_str(&format!("Other characters: {}.\n", others.join("; ")));
    }
    text
}

fn standing(book: &Book) -> String {
    let here: Vec<&str> = book.stage.here().map(|card| card.name.as_str()).collect();
    let here = (!here.is_empty() && !book.pieces.is_empty())
        .then(|| format!("There in the last scene: {}.", listed(&here)));
    let settled = Settled::of(book).known();
    let lines = here.into_iter().chain(settled);
    lines.map(|line| format!("{line}\n")).collect()
}

fn storyline(book: &Book, sight: Sight) -> String {
    let mut text = String::new();
    let idea = &book.idea;
    let parts = [
        ("The idea", &idea.idea),
        ("Beginning", &idea.beginning),
        ("Middle", &idea.middle),
        ("End", &idea.end),
        ("What it is about", &idea.about),
        ("Tone", &idea.tone),
    ];
    for (name, own) in parts
        .iter()
        .filter(|(_, own)| sight == Sight::Whole && !own.is_empty())
    {
        text.push_str(&format!("{name}: {}\n", ended(&brief(own, 60))));
    }
    let mut left = PLAN;
    let mut points = String::new();
    for (deep, point) in walk(&book.points) {
        let own = brief(&point.text, POINT);
        let long = count(&own);
        if own.is_empty() || long > left {
            continue;
        }
        left -= long;
        let stand = if point.is_missing() {
            "planned, not written"
        } else {
            "written"
        };
        let indent = "  ".repeat(deep);
        points.push_str(&format!("{indent}- ({stand}) {}\n", ended(&own)));
    }
    if !points.is_empty() {
        text.push_str(&format!("The storyline:\n{points}"));
    }
    text
}

fn seen(book: &Book, sight: Sight) -> String {
    if sight == Sight::Whole {
        return "You see the whole book as far as it is written.".into();
    }
    let number = book.chapters.len();
    let heading = book.heading(book.now);
    let name = if heading == format!("Chapter {number}") {
        heading
    } else {
        format!("chapter {number} \"{heading}\"")
    };
    let place = if sight == Sight::Inside {
        "in the middle"
    } else {
        "at the end"
    };
    format!(
        "You see the book as it stands {place} of {name}, and nothing after it. The questions are about this point of the story. What does not stand below has not happened yet: say then that it is not known at this point of the book, and never guess what comes later as if it were written."
    )
}

pub fn told_for(
    book: &Book,
    shared: &[Shared],
    talk: &[Arc<Piece>],
    sight: Sight,
    room: usize,
) -> Told {
    let limits = if book.is_adult { OPEN } else { MILD };
    let mut text = format!(
        "You are a writer and talk with the author of a book beside the book. Nothing that is said here gets into the text of the book.\n\
        1. Answer the question first, plain and to the point, in the language of the author. A small question needs one or two sentences, a large one not more than about 250 words. No headings and no praise.\n\
        2. What you say about the book stands in the notes and passages below. Put the number behind it where it stands, as it is written there, for example [1.1]. If it does not stand there, say that the book does not say it. Do not fill the gap with a guess. Everything stands in the order of the story: if two lines differ, the lower one is newer, and it tells how things are now.\n\
        3. An idea of yours is called an idea. If you are asked for ideas, give two or three that differ much from each other and fit to the book.\n\
        4. If something does not fit to a note, a card or a passage, say so and say to which one.\n\
        5. Do not go on with the story and do not write its next passage. A line as an example is fine if you are asked for one.\n\
        6. Questions that have nothing to do with the book are answered as well. Say it if you are not sure.\n\
        {limits} {LIMITS}\n\n{}\n",
        seen(book, sight)
    );
    if !book.title.is_empty() {
        text.push_str(&format!("The book is called {}.\n", book.title));
    }
    let names = book.genre.names();
    if !names.is_empty() {
        text.push_str(&format!("Genre: {}.\n", listed(&names)));
    }
    let (law, ids) = lasting(book, LAW);
    text.push_str(&law);
    text.push_str(&storyline(book, sight));
    text.push_str(&cast(book, talk));
    if let Some(dead) = dead::told(book) {
        text.push_str(&format!("{dead}\n"));
    }
    let chapters = told(book);
    if !chapters.is_empty() {
        text.push_str(&format!("What happens in the chapters:\n{chapters}"));
    }
    let here = place_note(book);
    if here.is_some() {
        text.push_str(&format!("{}\n", place(book)));
    }
    let skipped: BTreeSet<u32> = ids.into_iter().chain(here.map(|note| note.id)).collect();
    let used = recall::choose_for(book, shared, room.max(NOTES), talk, &skipped);
    let notes: Vec<recall::Chosen> = used
        .iter()
        .filter(|own| own.part != recall::Part::Before && own.part != recall::Part::People)
        .cloned()
        .collect();
    text.push_str(&recall::told(&notes));
    Told {
        system: text.trim_end().to_owned(),
        words: format!("{}{}", quoted(book, talk), standing(book)),
        used,
    }
}

pub fn asks_for_words(text: &str) -> bool {
    plain(text)
        .iter()
        .any(|word| QUOTES.contains(&word.as_str()))
}

fn bare(text: &str) -> Vec<String> {
    let words = plain(&unmarked(text)).into_iter();
    words.map(|word| word.replace('\'', "")).collect()
}

pub fn misquoted(book: &Book, asked: &str, answer: &str) -> Option<String> {
    if !asks_for_words(asked) {
        return None;
    }
    let found = quotes(answer).into_iter().map(|own| &answer[own.place]);
    let known: Vec<Vec<String>> = book
        .chapters
        .iter()
        .map(|own| bare(&book.text(own.id)))
        .collect();
    let pads: Vec<Vec<String>> = book.pads.iter().map(|own| bare(&own.text)).collect();
    let asked = bare(asked);
    let wrong = found.into_iter().find(|quote| {
        let words = bare(quote);
        let first = &words[..words.len().min(SAME)];
        let is_known = |text: &Vec<String>| has_words(text, first);
        let is_told = known.iter().chain(&pads).any(is_known) || has_words(&asked, first);
        words.len() >= LEAST && !is_told
    });
    wrong.map(str::to_owned)
}

fn without_misquotes<'a>(book: &Book, talk: &[&'a Arc<Piece>]) -> Vec<&'a Arc<Piece>> {
    let mut left: Vec<&Arc<Piece>> = Vec::new();
    for piece in talk {
        let asked = left.last().filter(|own| own.by == By::Writer);
        let is_wrong = piece.by == By::Mate
            && asked.is_some_and(|asked| misquoted(book, &asked.text, &piece.text).is_some());
        if is_wrong {
            left.pop();
        } else {
            left.push(piece);
        }
    }
    left
}

pub fn turns(book: &Book, talk: &[Arc<Piece>], ask: &Ask) -> Vec<Arc<Piece>> {
    let now = book.reach(ask);
    let is_all = is_whole(book, ask.chapter) && now.is_none_or(|(_, at)| at == usize::MAX);
    let is_fine = |piece: &&Arc<Piece>| {
        let own = || book.reach(&book.ask_of(piece));
        is_all || own().is_some_and(|own| Some(own) <= now)
    };
    let mut left = TURNS;
    let fine: Vec<&Arc<Piece>> = talk.iter().filter(is_fine).collect();
    let fine = without_misquotes(book, &fine);
    let near = fine.iter().rev().take(MOST_TURNS).enumerate();
    let near = near.take_while(|(place, piece)| {
        let long = count(&piece.text);
        let is_near = *place == 0 || long <= left;
        left = left.saturating_sub(long);
        is_near
    });
    let mut near: Vec<Arc<Piece>> = near.map(|(_, piece)| (*piece).clone()).collect();
    near.reverse();
    near
}

pub fn label(book: &Book, chapter: u32, scene: usize) -> String {
    let text = book.text(chapter);
    let scenes = text.split("\n\n").filter(|own| is_break(own)).count() + 1;
    let heading = book.heading(chapter);
    if scenes > 1 {
        format!("[{heading}, scene {scene}]")
    } else {
        format!("[{heading}]")
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Source {
    pub name: String,
    pub chapter: u32,
    pub scene: usize,
}

fn source(book: &Book, name: &str) -> Option<Source> {
    let named = |heading: &str| -> Option<usize> {
        let rest = name.strip_prefix(heading)?;
        if rest.is_empty() {
            return Some(1);
        }
        rest.strip_prefix(", scene ")?.parse().ok()
    };
    book.chapters.iter().find_map(|chapter| {
        let scene = named(&book.heading(chapter.id))?;
        Some(Source {
            name: name.to_owned(),
            chapter: chapter.id,
            scene,
        })
    })
}

fn split_sources(book: &Book, text: &str) -> (String, Vec<Source>) {
    let mut bare = String::new();
    let mut found: Vec<Source> = Vec::new();
    let mut rest = text;
    while let Some(from) = rest.find('[') {
        let Some(until) = rest[from..].find(']').map(|at| from + at) else {
            break;
        };
        match source(book, &rest[from + 1..until]) {
            Some(own) => {
                bare.push_str(rest[..from].trim_end_matches(' '));
                if !found.contains(&own) {
                    found.push(own);
                }
            }
            None => bare.push_str(&rest[..=until]),
        }
        rest = &rest[until + 1..];
    }
    bare.push_str(rest);
    (bare, found)
}

pub fn sources(book: &Book, text: &str) -> Vec<Source> {
    split_sources(book, text).1
}

pub fn without_sources(book: &Book, text: &str) -> String {
    split_sources(book, text).0.trim().to_owned()
}

fn place_in(book: &Book, code: &str) -> Option<(u32, usize)> {
    let (chapter, scene) = code.split_once('.').unwrap_or((code, "1"));
    let chapter: usize = chapter.trim().parse().ok()?;
    let scene: usize = scene.trim().parse().ok()?;
    let chapter = book.chapters.get(chapter.checked_sub(1)?)?;
    (scene > 0).then_some((chapter.id, scene))
}

pub fn labelled(book: &Book, text: &str) -> String {
    let mut told = String::new();
    let mut rest = text;
    while let Some(from) = rest.find('[') {
        let Some(until) = rest[from..].find(']').map(|at| from + at) else {
            break;
        };
        let codes = rest[from + 1..until].split([',', ';']);
        let codes: Option<Vec<(u32, usize)>> = codes.map(|own| place_in(book, own)).collect();
        told.push_str(&rest[..from]);
        match codes {
            Some(places) => {
                let mut labels: Vec<String> = Vec::new();
                for (chapter, scene) in places {
                    let label = label(book, chapter, scene);
                    if !labels.contains(&label) {
                        labels.push(label);
                    }
                }
                told.push_str(&labels.join(" "));
            }
            None => told.push_str(&rest[from..=until]),
        }
        rest = &rest[until + 1..];
    }
    told.push_str(rest);
    told
}

#[cfg(test)]
mod tests {
    use super::*;
    use quill_book::samples::{LATER, long};

    fn ask(book: &Book, at: usize, words: &str) -> String {
        let at = if at == 0 { 0 } else { book.chapters[at - 1].id };
        let mut own = book.clone();
        let chat = own.new_chat("");
        own.say(chat, By::Writer, words);
        let talk = own.chat(chat).unwrap().pieces.clone();
        let (then, sight) = seen_from(book, &Ask::end_of(at));
        let told = told_for(&then, &[], &talk, sight, 350);
        format!("{}\n{}", told.system, told.words)
    }

    const QUESTIONS: [&str; 10] = [
        "Who is Tobin and what does he hide?",
        "How do people get across the river?",
        "Is everybody still alive?",
        "What do the riders want?",
        "What does Mara know about Tobin?",
        "What has happened so far?",
        "Where is the letter without a name?",
        "Who takes care of the ferry?",
        "What could happen next?",
        "What do you know about the bridge?",
    ];

    #[test]
    fn at_a_place_the_instructions_hold_nothing_that_comes_later() {
        let mut book = long();
        for now in [20, 1] {
            let id = book.chapters[now - 1].id;
            book.go_to(id);
            for (at, words) in [1, 10, 20, 0]
                .into_iter()
                .flat_map(|at| QUESTIONS.map(|words| (at, words)))
            {
                let text = ask(&book, at, words);
                let reached = if at == 0 { 20 } else { at };
                for (chapter, later) in LATER.into_iter().filter(|(own, _)| *own > reached) {
                    assert!(
                        !text.contains(later),
                        "{later} ({chapter}) at {at}: {words}"
                    );
                }
            }
        }
        let text = ask(&book, 0, "Is Tobin alive?");
        assert!(text.contains("Tobin is dead") && text.contains("whole book"));
        let text = ask(&book, 10, "What about the bridge?");
        assert!(
            text.contains("[8.1] In the night the bridge burns."),
            "{text}"
        );
    }

    #[test]
    fn earlier_questions_that_know_more_are_left_out() {
        let book = long();
        let mut own = book.clone();
        let chat = own.new_chat("");
        let ids: Vec<u32> = [20, 1, 20, 1]
            .into_iter()
            .map(|at| {
                let chapter = book.chapters[at - 1].id;
                let id = own.say(chat, By::Writer, &format!("As of {at}")).unwrap();
                let desk = quill_book::Desk::Chat(chat);
                own.leaf_mut(desk, id).unwrap().chapter = chapter;
                chapter
            })
            .collect();
        let talk = &own.chat(chat).unwrap().pieces;
        assert_eq!(turns(&own, talk, &Ask::end_of(ids[1])).len(), 2);
        assert_eq!(turns(&own, talk, &Ask::end_of(ids[0])).len(), 4);
        assert_eq!(turns(&own, talk, &Ask::default()).len(), 4);
    }

    #[test]
    fn numbers_become_the_names_of_the_chapters() {
        let mut book = long();
        let first = book.chapters[0].id;
        let text = book.text(first);
        book.rewrite(first, &format!("{text}\n\n***\n\nLater it rains."));
        assert_eq!(
            labelled(
                &book,
                "She waits [1.2], he died [15.1; 15.1]. See [99.1], [x] and [8]."
            ),
            "She waits [Chapter 1, scene 2], he died [The death]. See [99.1], [x] and [Chapter 8]."
        );
        assert_eq!(labelled(&book, "Open [1.1"), "Open [1.1");
        let text = "She waits [Chapter 1, scene 2] and he died [The death]. See [x], [The death].";
        let found: Vec<(String, usize, usize)> = sources(&book, text)
            .into_iter()
            .map(|own| (own.name, book.order(own.chapter), own.scene))
            .collect();
        let wanted = [("Chapter 1, scene 2", 0, 2), ("The death", 14, 1)];
        let wanted = wanted.map(|(name, chapter, scene)| (name.to_owned(), chapter, scene));
        assert_eq!(found, wanted);
        assert_eq!(
            without_sources(&book, text),
            "She waits and he died. See [x],."
        );
    }

    #[test]
    fn a_book_that_nobody_has_read_is_searched_all_the_same() {
        let mut book = long();
        for place in 0..book.pieces.len() {
            book.piece_mut(place).unwrap().happened.clear();
        }
        book.chapters.iter_mut().for_each(|own| own.sums.clear());
        let text = ask(&book, 20, "Where did the cart get stuck?");
        assert!(text.contains("[14.1] The river falls."), "{text}");
        assert!(text.contains("[2] begins: Jem sorts the letters"), "{text}");
    }

    #[test]
    fn a_short_book_is_read_whole_and_of_a_long_one_the_first_line_is_known() {
        let first = "its early morning just after the shop opened, Jem has some coffee.";
        let answer = "The bell above the door chimes as Jem turns a page. ".repeat(30);
        let mut book = Book::new("a");
        book.add(By::Writer, first, Vec::new());
        for _ in 0..5 {
            book.add(By::Mate, answer.trim(), Vec::new());
        }
        let text = ask(&book, 0, "please tell me the state of the shop");
        assert!(
            text.contains(&format!("the first line of the book:\n[1.1] {first}")),
            "{text}"
        );
        assert_eq!(text.matches(answer.trim()).count(), 5);
        for _ in 0..30 {
            book.add(By::Mate, answer.trim(), Vec::new());
        }
        let text = ask(&book, 0, "What is the first line?");
        assert!(
            text.contains(&format!("word for word:\n[1.1] {first}")),
            "{text}"
        );
        assert!(count(&text) < 4200, "{}", count(&text));
    }

    #[test]
    fn a_long_book_is_searched_quickly_and_stays_within_its_room() {
        let mut book = long();
        let page = "Jem goes on through the rain and looks for the ferry again. ".repeat(16);
        for _ in 0..40 {
            book.new_chapter("");
            for _ in 0..13 {
                book.add(By::Writer, page.trim(), Vec::new());
            }
        }
        assert!(book.words() > 100_000);
        let start = std::time::Instant::now();
        let text = ask(&book, 0, "Where is the coat of the deserter?");
        assert!(text.contains("hides Tobin's coat"));
        assert!(count(&text) < 4200, "{}", count(&text));
        assert!(start.elapsed().as_millis() < 1500, "{:?}", start.elapsed());
    }
}
