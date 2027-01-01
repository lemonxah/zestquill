use crate::ask::Question;
use crate::known;
use crate::prompts::{HELD, LIMITS, MILD};
use crate::{guard, stay};
use quill_book::Step;
use quill_book::book::{Book, Card, Chapter, Piece, Stage};
use quill_book::chapters::Sum;
use quill_book::genre::{EROTICA, Genre};
use quill_book::mark::is_break;
use quill_book::notes::Note;
use quill_book::points::Point;
use quill_book::words::{count, is_english, sentences};
use std::ops::Range;
use std::sync::Arc;

pub const LEFT_OUT: &str = "(A part of the story is not told here.)";
const SCENE: usize = 150;
const LONGEST: usize = 40;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Home {
    Scene,
    Language,
    Declined,
}

pub fn why(text: &str, is_adult: bool) -> Option<Home> {
    let is_open = || guard::is_adult(text) || guard::is_gory(text);
    if stay::is_close(text) || is_adult && is_open() {
        Some(Home::Scene)
    } else {
        (is_adult && !is_english(text)).then_some(Home::Language)
    }
}

pub fn is_hot(text: &str, is_adult: bool) -> bool {
    why(text, is_adult).is_some()
}

pub fn is_fine_line(text: &str) -> bool {
    let long = count(text);
    long > 1 && long <= LONGEST && !is_hot(text, true)
}

pub fn is_left(text: &str) -> bool {
    let own = sentences(text);
    let mut end = own.iter().rev().take_while(|own| !is_hot(own, true));
    end.any(|own| stay::leaves(own))
}

fn near(book: &Book, end: usize) -> usize {
    let mut words = 0;
    let Some(last) = book.pieces[..end].last() else {
        return end;
    };
    let pieces = book.pieces[..end].iter().rev();
    let pieces = pieces.take_while(|piece| {
        let is_near = words <= SCENE && piece.chapter == last.chapter;
        words += count(&piece.text);
        is_near
    });
    end - pieces.count()
}

pub fn shut(book: &Book, from: usize) -> Vec<bool> {
    let mut left = 0;
    let mut chapter = 0;
    let start = near(book, from);
    let pieces = book.pieces[start..].iter();
    let shut = pieces.map(|piece| {
        if piece.chapter != chapter {
            (chapter, left) = (piece.chapter, 0);
        }
        if is_hot(&piece.text, book.is_adult) {
            left = if is_left(&piece.text) { 0 } else { SCENE };
            return true;
        }
        if left == 0 || stay::leaves(&piece.text) {
            left = 0;
            return piece.is_local;
        }
        left = left.saturating_sub(count(&piece.text));
        true
    });
    shut.skip(from - start).collect()
}

pub fn stays(book: &Book, wishes: &[String]) -> Option<Home> {
    let own = wishes.iter();
    if let Some(home) = own.filter_map(|wish| why(wish, book.is_adult)).next() {
        return Some(home);
    }
    if wishes.iter().any(|wish| stay::leaves(wish)) {
        return None;
    }
    let last = book.pieces.last();
    let is_shut = last.is_some() && shut(book, book.pieces.len() - 1)[0];
    if is_shut || stay::goes_on(book, wishes) {
        let last = last.and_then(|piece| why(&piece.text, book.is_adult));
        return last.or(Some(Home::Scene));
    }
    let own = book.pieces[near(book, book.pieces.len())..].iter();
    let own: Vec<&str> = own.map(|piece| piece.text.as_str()).collect();
    let is_strange = book.is_adult && !is_english(&own.join(" "));
    is_strange.then_some(Home::Language)
}

pub fn runs(book: &Book, from: usize) -> Vec<Range<usize>> {
    let shut = shut(book, from);
    let mut runs: Vec<Range<usize>> = Vec::new();
    for (place, _) in shut.iter().enumerate().filter(|(_, is_shut)| **is_shut) {
        let place = from + place;
        let chapter = |place: usize| book.pieces[place].chapter;
        match runs.last_mut() {
            Some(run) if run.end == place && chapter(run.start) == chapter(place) => run.end += 1,
            _ => runs.push(place..place + 1),
        }
    }
    runs
}

pub fn line_of(run: &[Arc<Piece>]) -> Option<&str> {
    let lines = run.iter().rev().map(|piece| piece.neutral.trim());
    let mut lines = lines.filter(|line| !line.is_empty());
    lines.find(|line| is_fine_line(line))
}

fn in_place_of(run: &[Arc<Piece>]) -> String {
    let mut text = line_of(run).unwrap_or(LEFT_OUT).to_owned();
    let parts = run.iter().flat_map(|piece| piece.text.split("\n\n"));
    for own in parts.filter(|own| is_break(own)) {
        text.push_str(&format!("\n\n{own}"));
    }
    text
}

fn cool(text: &mut String, is_adult: bool) {
    if !is_hot(text, is_adult) {
        return;
    }
    let mut kept = sentences(text);
    kept.retain(|own| !is_hot(own, is_adult));
    *text = kept.join(" ");
    if is_hot(text, is_adult) {
        text.clear();
    }
}

fn cool_all(texts: &mut Vec<String>, is_adult: bool) {
    texts.retain(|text| !is_hot(text, is_adult));
}

fn cool_steps(steps: &mut Vec<Step>, is_adult: bool) {
    for step in &mut *steps {
        cool(&mut step.text, is_adult);
    }
    steps.retain(|step| !step.text.is_empty());
}

fn card(card: &Card, away: &[String], is_adult: bool) -> Option<Card> {
    if card.is_local {
        return card.is_here.then(|| Card {
            pronoun: card.pronoun,
            is_filled: true,
            ..Card::new(&card.name, card.owner)
        });
    }
    let mut card = card.clone();
    for text in [
        &mut card.who,
        &mut card.look,
        &mut card.speech,
        &mut card.sample,
        &mut card.wants,
        &mut card.hides,
        &mut card.stands,
        &mut card.knows,
        &mut card.history,
        &mut card.arc,
        &mut card.place,
        &mut card.page,
    ] {
        cool(text, is_adult);
    }
    card.relations.retain(|tie| !away.contains(&tie.to));
    for tie in &mut card.relations {
        cool(&mut tie.text, is_adult);
        cool_steps(&mut tie.steps, is_adult);
    }
    cool_all(&mut card.others, is_adult);
    cool_steps(&mut card.steps, is_adult);
    card.refused.clear();
    Some(card)
}

fn stage(stage: &Stage, is_adult: bool) -> Stage {
    let away = stage.cast.iter().filter(|card| card.is_local);
    let away: Vec<String> = away.map(|card| card.name.clone()).collect();
    let cast = stage.cast.iter();
    Stage {
        place: cooled(stage.place.clone(), is_adult),
        cast: cast.filter_map(|own| card(own, &away, is_adult)).collect(),
    }
}

fn note(note: &Note, is_adult: bool) -> Option<Note> {
    if note.is_local || is_hot(&note.name, is_adult) {
        return None;
    }
    let mut note = note.clone();
    for text in [
        &mut note.text,
        &mut note.todo,
        &mut note.question,
        &mut note.page,
    ] {
        cool(text, is_adult);
    }
    cool_steps(&mut note.steps, is_adult);
    for (_, text) in &mut note.extra {
        cool(text, is_adult);
    }
    note.extra
        .retain(|(name, text)| !text.is_empty() && !is_hot(name, is_adult));
    (!note.is_empty()).then_some(note)
}

fn cool_points(points: &mut [Point], is_adult: bool) {
    for point in points {
        cool(&mut point.text, is_adult);
        point.more.clear();
        cool_points(&mut point.points, is_adult);
    }
}

fn cooled(mut text: String, is_adult: bool) -> String {
    cool(&mut text, is_adult);
    text
}

fn piece(piece: &Piece, is_adult: bool) -> Piece {
    let mut piece = piece.clone();
    if piece.is_out {
        piece.text.clear();
    }
    cool(&mut piece.happened, is_adult);
    cool_all(&mut piece.now, is_adult);
    piece.wishes.clear();
    piece.takes.clear();
    piece.neutral.clear();
    piece
}

fn pieces(book: &Book, from: usize) -> Vec<Arc<Piece>> {
    let own = book.pieces[from..].iter();
    let mut pieces: Vec<Piece> = own.map(|own| piece(own, book.is_adult)).collect();
    for run in runs(book, from) {
        let known = &book.pieces[run.clone()];
        let told = known.iter().position(|piece| !piece.is_out).unwrap_or(0);
        let own = &mut pieces[run.start - from..run.end - from];
        for (place, piece) in own.iter_mut().enumerate() {
            piece.now.clear();
            if place == told {
                piece.text = in_place_of(known);
                piece.happened = line_of(known).unwrap_or_default().to_owned();
            } else {
                (piece.text, piece.gap) = (String::new(), String::new());
                piece.happened.clear();
            }
        }
    }
    pieces.into_iter().map(Arc::new).collect()
}

fn chapters(book: &Book, from: usize) -> Vec<Chapter> {
    let is_adult = book.is_adult;
    let own = book.chapters.iter().map(|chapter| {
        let range = book.range(chapter.id);
        let cut = from.clamp(range.start, range.end) - range.start;
        let sums = if cut > 0 {
            let text = cooled(book.told_until(chapter.id, cut), is_adult);
            let sum = Sum {
                text,
                ..Sum::default()
            };
            vec![sum]
        } else {
            let sums = chapter.sums.iter();
            let sums = sums.map(|sum| Sum {
                until: sum.until,
                text: cooled(sum.text.clone(), is_adult),
                ..Sum::default()
            });
            sums.collect()
        };
        Chapter {
            title: cooled(chapter.title.clone(), is_adult),
            sums,
            ..chapter.clone()
        }
    });
    own.collect()
}

fn genre(genre: &Genre, is_adult: bool) -> Genre {
    let mut genre = genre.clone();
    genre.guides.retain(|_, text| !is_hot(text, is_adult));
    genre.more.retain(|name| name != EROTICA);
    if genre.main == EROTICA {
        genre.main.clear();
    }
    genre
}

pub fn copy(book: &Book, from: usize) -> Book {
    let is_adult = book.is_adult;
    let mut own = Book {
        key: book.key.clone(),
        title: cooled(book.title.clone(), is_adult),
        way: book.way,
        genre: genre(&book.genre, is_adult),
        now: book.now,
        next: book.next,
        chapters: chapters(book, from),
        points: book.points.clone(),
        idea: book.idea.clone(),
        stage: stage(&book.stage, is_adult),
        notes: book
            .notes
            .iter()
            .filter_map(|own| note(own, is_adult))
            .collect(),
        pieces: pieces(book, from),
        ..Book::default()
    };
    for text in [
        &mut own.idea.idea,
        &mut own.idea.beginning,
        &mut own.idea.middle,
        &mut own.idea.end,
        &mut own.idea.about,
        &mut own.idea.tone,
    ] {
        cool(text, is_adult);
    }
    cool_points(&mut own.points, is_adult);
    own
}

pub fn is_fit(question: &Question, book: &Book) -> bool {
    let is_adult = book.is_adult;
    let bare = Book {
        genre: genre(&book.genre, is_adult),
        ..Book::default()
    };
    let guide = known::genre(&bare);
    let mut system = question.system.clone();
    for own in [guide.trim_end(), HELD, MILD, LIMITS] {
        if !own.is_empty() {
            system = system.replace(own, "");
        }
    }
    let turns = question.turns.iter().map(|(_, text)| text.as_str());
    let mut texts = turns.chain([system.as_str(), question.words.as_str()]);
    !texts.any(|text| is_hot(text, is_adult))
}
