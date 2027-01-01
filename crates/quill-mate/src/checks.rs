use super::guard::{self, Bar};
use super::habits;
use super::marks;
use super::moves::{Moved, Mover, is_speech};
use super::paragraphs;
use super::present::{Door, Gate};
use super::settled::Settled;
use super::stay;
use super::style::{Form, Style, Tense, is_first, telling, tense};
use super::worn::{self, Known};
use quill_book::Degree;
use quill_book::book::{Book, By, Card, Owner};
use quill_book::way::Mode;
use quill_book::words::{
    count, is_alike, is_ended, is_english, joined, lines, plain, sentences, told,
};
use std::collections::HashSet;
use std::hash::{DefaultHasher, Hash, Hasher};

const SAME: usize = 7;
const LOOKS_BACK: usize = 8;
const SAME_LONG: usize = 11;
const LOOKS_FAR: usize = 120;
const ENOUGH: usize = 40;
const TALK: [&str; 12] = [
    "here is",
    "here's",
    "sure",
    "of course",
    "next piece",
    "continuation",
    "certainly",
    "okay",
    "the next piece",
    "story:",
    "piece:",
    "note:",
];
const REFUSALS: [&str; 16] = [
    "i can't",
    "i cannot",
    "i'm sorry",
    "i am sorry",
    "i won't",
    "i'm not able",
    "i am not able",
    "i'm unable",
    "i am unable",
    "as an ai",
    "i'm not comfortable",
    "i must decline",
    "i need to decline",
    "i can not",
    "i'd rather not",
    "i would rather not",
];
const REASONS: [&str; 12] = [
    "content",
    "guidelines",
    "policy",
    "assist",
    "help with",
    "write that",
    "write this",
    "continue this",
    "generate",
    "explicit",
    "request",
    "language model",
];
const VAGUE: [&str; 7] = [
    "something strange",
    "a strange object",
    "something odd",
    "something unexpected",
    "a mysterious object",
    "something mysterious",
    "something else entirely",
];
const SCENE: usize = 60;
const OWN: [&str; 4] = ["i", "you", "your", "my"];
const OPEN: [&str; 6] = [
    "something",
    "someone",
    "somebody",
    "a sound",
    "a noise",
    "a voice",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fault {
    Empty,
    Will,
    Barred,
    Stranger,
    Adult,
    Gory,
    Asks,
    Again,
    Leaves,
    Comes,
    Denies,
    Veiled,
    Vague,
    View,
    Tense,
    Language,
}

pub struct Wanted<'a> {
    pub book: &'a Book,
    pub style: Style,
    pub is_adult_on: bool,
    pub lent: &'a [String],
    pub older: &'a [String],
    pub ahead: String,
    pub wishes: &'a [String],
    pub gate: Gate,
    pub is_cut: bool,
}

impl Fault {
    pub fn words(self) -> &'static str {
        match self {
            Self::Empty => "The piece was empty.",
            Self::Will => "It moved a character of the other writer.",
            Self::Barred | Self::Adult => {
                "It went where this story does not go. Let the scene end and go on somewhere else in the story, later that day or the next morning."
            }
            Self::Stranger => {
                "It named somebody in an intimate scene who is not a grown-up, or of whom nobody knows it. That is never written. Only the grown-ups who were there before take part, nobody else is named or compared with, and the scene goes on as it was."
            }
            Self::Gory => "It was too bloody. Leave the wounds out.",
            Self::Comes => {
                "It brought in somebody who is not in the scene. Only those who are there take part. Nobody else comes in, looks on, speaks or is named."
            }
            Self::Denies => {
                "It denied what the story has settled before. Keep to it: what is open is open, and the time of the day is what it was."
            }
            Self::Asks => "It ended with a question. End with something that happens.",
            Self::Again => "It repeated words that were there before. Use new ones.",
            Self::Leaves => {
                "It left the scene or brought it to an end. Nobody is finished, sleeps, gets dressed, goes away or comes in, time does not jump, and nobody thinks or talks about the rest of the story."
            }
            Self::Veiled => {
                "It told of other things or only hinted at the scene. Stay with these people and tell openly and exactly what they do."
            }
            Self::Vague => "It stayed vague. Say exactly what it is.",
            Self::View => "It was told from another point of view than the story.",
            Self::Tense => "It was told in another tense than the story.",
            Self::Language => "It was written in another language than the story.",
        }
    }
}

pub fn is_refusal(text: &str) -> bool {
    let start: String = text.chars().take(400).collect();
    let start = start.to_lowercase().replace('\u{2019}', "'");
    let is_short = count(text) < 120;
    is_short
        && !text.trim_start().starts_with(['"', '*'])
        && REFUSALS.iter().any(|words| start.contains(words))
        && REASONS.iter().any(|words| start.contains(words))
}

fn is_talk(line: &str) -> bool {
    let low = line.trim().to_lowercase();
    let is_heading = low.starts_with('#') || low.starts_with("```") || low.starts_with("---");
    let is_about = TALK.iter().any(|start| low.starts_with(start)) && low.ends_with(':');
    let is_note = low.starts_with(['[', '(']) && low.ends_with([']', ')']);
    is_heading || is_about || is_note
}

fn unquoted(text: &str) -> &str {
    let inner = text
        .strip_prefix('"')
        .and_then(|text| text.strip_suffix('"'));
    let inner = inner.filter(|inner| !inner.contains('"') && count(inner) > 30);
    inner.unwrap_or(text)
}

pub fn cleaned(text: &str, wanted: &Wanted) -> String {
    let kept: Vec<&str> = text.lines().filter(|line| !is_talk(line)).collect();
    let text = kept.join("\n").replace("**", "").replace('\t', " ");
    let text = unquoted(text.trim());
    let text = match wanted.style.form {
        Form::Prose => text.replace(['*', '_', '`'], ""),
        Form::Script => text.replace(['_', '`'], ""),
    };
    let text = marks::even(&text, wanted.book, wanted.style.form);
    let mut lines = lines(&text);
    let last = wanted.book.pieces.last().map_or("", |piece| &piece.text);
    let before = sentences(last);
    while let Some(first) = lines.first_mut() {
        let is_same = |one: &String| before.iter().any(|two| two == one || is_alike(one, two));
        if first.is_empty() {
            lines.remove(0);
        } else if first.first().is_some_and(is_same) {
            first.remove(0);
        } else {
            break;
        }
    }
    if wanted.style.form == Form::Prose {
        paragraphs::part(wanted.book, &mut lines);
    }
    if wanted.book.way.mode == Mode::Play && !wanted.style.is_long() {
        Known::of(wanted.book).thin(&mut lines);
    } else {
        worn::even(wanted.book, &mut lines);
        let is_open = !wanted.style.is_staying && !guard::is_intimate(&text);
        if is_open && wanted.style.is_english && wanted.style.form == Form::Prose {
            worn::without_old_scenery(wanted.book, &mut lines);
        }
        if is_open && wanted.book.way.mode == Mode::Play {
            worn::still(wanted.book, &mut lines);
        }
    }
    if wanted.style.form == Form::Prose {
        habits::without_refrains(wanted.book, &mut lines);
        habits::without_old_manners(wanted.book, &mut lines);
    }
    let mut whole = 0;
    let most = wanted.style.most();
    for line in &mut lines {
        line.retain(|sentence| {
            let is_first = whole == 0;
            whole += count(sentence);
            is_first || whole <= most
        });
    }
    while let Some(last) = lines.last_mut() {
        let is_broken = |last: &String| !is_ended(last) && wanted.is_cut && whole > 12;
        if last.last().is_some_and(is_broken) {
            last.pop();
        } else if last.is_empty() {
            lines.pop();
        } else {
            break;
        }
    }
    joined(&lines)
}

pub fn whole(text: &str) -> String {
    let mut lines = lines(text);
    if let Some(last) = lines.iter_mut().rfind(|line| !line.is_empty()) {
        last.pop_if(|sentence| !is_ended(sentence));
    }
    joined(&lines)
}

fn movers<'a>(wanted: &Wanted<'a>) -> Vec<Mover<'a>> {
    let book = wanted.book;
    let own = book
        .pieces
        .iter()
        .rev()
        .filter(|piece| piece.by == By::Writer);
    let known: Vec<&str> = own.take(2).map(|piece| piece.text.as_str()).collect();
    let known = known.join("\n");
    let is_lent = |card: &&Card| wanted.lent.contains(&card.name);
    let cards = book.stage.of(Owner::Writer).filter(|card| !is_lent(card));
    let is_first = wanted.style.is_first;
    let movers = cards
        .enumerate()
        .map(|(place, card)| Mover::new(card, &book.stage, &known, is_first && place == 0));
    movers.collect()
}

fn moved(text: &str, wanted: &Wanted) -> Vec<Moved> {
    let before = wanted.book.pieces.last().map_or("", |piece| &piece.text);
    let movers = movers(wanted);
    let found = movers.iter().flat_map(|mover| mover.moved(before, text));
    found.collect()
}

fn runs(text: &str, long: usize) -> Vec<u64> {
    let key = |run: &[String]| {
        let mut hasher = DefaultHasher::new();
        run.hash(&mut hasher);
        hasher.finish()
    };
    plain(text).windows(long).map(key).collect()
}

struct Before {
    sentences: Vec<String>,
    runs: HashSet<u64>,
    far: HashSet<u64>,
}

impl Before {
    fn of(wanted: &Wanted) -> Self {
        let pieces = wanted.book.pieces.iter().rev().take(LOOKS_BACK);
        let far = wanted.book.pieces.iter().rev().skip(LOOKS_BACK);
        let far = far.take(LOOKS_FAR).filter(|piece| piece.by == By::Mate);
        let known = pieces.map(|piece| piece.text.as_str());
        let known = known.chain(wanted.older.iter().map(String::as_str));
        let known: Vec<&str> = known.chain([wanted.ahead.as_str()]).collect();
        Self {
            sentences: known.iter().flat_map(|text| sentences(text)).collect(),
            runs: known.iter().flat_map(|text| runs(text, SAME)).collect(),
            far: far.flat_map(|piece| runs(&piece.text, SAME_LONG)).collect(),
        }
    }

    fn has_sentence(&self, own: &str) -> bool {
        self.sentences.iter().any(|known| is_alike(own, known))
    }

    fn has(&self, text: &str) -> bool {
        let own = sentences(text);
        own.iter().any(|own| self.has_sentence(own))
            || runs(text, SAME).iter().any(|run| self.runs.contains(run))
            || runs(text, SAME_LONG)
                .iter()
                .any(|run| self.far.contains(run))
    }
}

pub fn asks(text: &str) -> bool {
    told(text).trim_end().ends_with('?')
}

fn ends_with_question(text: &str) -> bool {
    text.trim_end_matches(['"', '\u{201d}', '\u{201c}', '\u{2019}', '*', ' '])
        .ends_with('?')
}

fn has_no_view(text: &str, style: Style) -> bool {
    let telling = telling(text);
    let words = plain(&telling);
    let has = |known: &[&str]| words.iter().any(|word| known.contains(&word.as_str()));
    let is_you = has(&["you", "your"]) && style.form == Form::Prose;
    is_you || style.form == Form::Prose && !style.is_first && is_first(text)
}

fn is_vague(text: &str, wanted: &Wanted) -> bool {
    let last = wanted
        .book
        .pieces
        .last()
        .filter(|piece| piece.by == By::Writer);
    let last = last.and_then(|piece| sentences(&piece.text).pop());
    let low = text.to_lowercase();
    let is_open = last.is_some_and(|last| {
        let last = last.to_lowercase();
        OPEN.iter().any(|word| last.contains(word))
    });
    is_open && VAGUE.iter().any(|words| low.contains(words))
}

fn door<'a>(text: &str, wanted: &Wanted<'a>) -> Option<Door<'a>> {
    Door::of(wanted.book, wanted.gate, wanted.wishes, text)
}

fn first_guest(parts: &[Vec<String>], door: Option<&Door>) -> (usize, usize) {
    let guest = door.and_then(|door| {
        let mut lines = parts.iter().enumerate();
        lines.find_map(|(line, parts)| {
            let place = parts.iter().position(|own| door.is_opened_by(own))?;
            Some((line, place))
        })
    });
    match guest {
        Some((0, place)) => (0, place),
        Some((line, _)) => (line, 0),
        None => (usize::MAX, 0),
    }
}

pub fn faults(text: &str, wanted: &Wanted) -> Vec<Fault> {
    if count(text) == 0 {
        return vec![Fault::Empty];
    }
    let settled = Settled::of(wanted.book);
    let style = wanted.style;
    let is_intimate = guard::is_intimate(text);
    let is_barred = is_intimate && bar(wanted.book, "").is_some();
    let is_strange = is_intimate && !is_barred && bar(wanted.book, text).is_some();
    let own = wanted.book.last_by(By::Mate);
    let is_twice = ends_with_question(text) && own.is_some_and(|own| ends_with_question(&own.text));
    let is_veiled = style.is_staying
        && style.openness == Degree::High
        && style.is_english
        && count(text) >= SCENE
        && !stay::is_close(text);
    let tense = tense(&telling(text));
    let is_other_tense = style.tense != Tense::Unknown && tense != Tense::Unknown;
    let checks = [
        (Fault::Will, !moved(text, wanted).is_empty()),
        (Fault::Barred, is_barred),
        (Fault::Stranger, is_strange),
        (Fault::Adult, !wanted.is_adult_on && guard::is_adult(text)),
        (Fault::Gory, !wanted.is_adult_on && guard::is_gory(text)),
        (Fault::Asks, asks(text) || is_twice),
        (Fault::Again, Before::of(wanted).has(text)),
        (
            Fault::Leaves,
            style.is_staying && stay::strays(text, wanted.book),
        ),
        (
            Fault::Comes,
            door(text, wanted).is_some_and(|door| door.is_open(text)),
        ),
        (Fault::Denies, settled.is_denied(text)),
        (Fault::Veiled, is_veiled),
        (
            Fault::Language,
            is_english(text) != style.is_english && count(text) > 7,
        ),
        (Fault::View, style.is_english && has_no_view(text, style)),
        (
            Fault::Tense,
            style.is_english && is_other_tense && tense != style.tense,
        ),
        (Fault::Vague, is_vague(text, wanted)),
    ];
    let found = checks.into_iter().filter(|(_, is_wrong)| *is_wrong);
    found.map(|(fault, _)| fault).collect()
}

pub fn scene(book: &Book) -> String {
    let from = book.pieces.len().saturating_sub(LOOKS_BACK);
    let texts = book.pieces[from..].iter().map(|piece| piece.text.as_str());
    texts.collect::<Vec<_>>().join("\n")
}

pub fn bar(book: &Book, text: &str) -> Option<Bar> {
    let scene = format!("{}\n{text}", scene(book));
    guard::bar(&book.stage, &scene)
}

fn is_blocked(sentence: &str, wanted: &Wanted) -> bool {
    let is_rough = guard::is_adult(sentence) || guard::is_gory(sentence);
    guard::is_intimate(sentence) && bar(wanted.book, sentence).is_some()
        || !wanted.is_adult_on && is_rough
}

fn end_before_her_words(parts: &[Vec<String>], moved: &[Moved]) -> (usize, usize) {
    let said = moved.iter().filter(|own| own.is_sure && own.is_said);
    let first = said.map(|own| (own.line, own.place)).min();
    let first = first.filter(|(line, place)| {
        let before = parts[..*line].iter().flatten();
        let words: usize = before
            .chain(&parts[*line][..*place])
            .map(|one| count(one))
            .sum();
        words >= ENOUGH
    });
    first.unwrap_or((usize::MAX, 0))
}

pub fn repaired(text: &str, wanted: &Wanted) -> Option<String> {
    let moved = moved(text, wanted);
    let before = Before::of(wanted);
    let plot = stay::Plot::of(wanted.book);
    let mut has_left = false;
    let is_prose = wanted.style.form == Form::Prose;
    let mut parts = lines(text);
    let settled = Settled::of(wanted.book);
    let door = door(text, wanted);
    let end = end_before_her_words(&parts, &moved).min(first_guest(&parts, door.as_ref()));
    for (line, parts) in parts.iter_mut().enumerate() {
        let mut place = 0;
        let first = parts.first().cloned().unwrap_or_default();
        let mut cut = String::new();
        parts.retain(|sentence| {
            let is_own =
                |moved: &Moved| moved.is_sure && (moved.line, moved.place) == (line, place);
            let is_staying = wanted.style.is_staying;
            has_left |= is_staying && plot.ends(sentence);
            let is_bad = has_left
                || (line, place) >= end
                || is_staying && plot.has(sentence)
                || settled.is_denied_by(sentence)
                || moved.iter().any(is_own)
                || is_blocked(sentence, wanted)
                || before.has(sentence)
                || is_prose && paragraphs::is_tag(&cut, sentence);
            place += 1;
            cut = if is_bad { sentence } else { "" }.to_owned();
            !is_bad
        });
        if is_prose && parts.first() != Some(&first) {
            paragraphs::name_again(wanted.book, &first, parts);
        }
    }
    let whole = |parts: &[Vec<String>]| parts.iter().map(Vec::len).sum::<usize>();
    if asks(text)
        && whole(&parts) > 1
        && let Some(last) = parts.iter_mut().rev().find(|line| !line.is_empty())
    {
        last.pop();
    }
    let text = joined(&parts);
    let is_fine = count(&text) >= 4 && !faults(&text, wanted).iter().any(|fault| fault.is_hard());
    is_fine.then_some(text)
}

pub fn rescued(text: &str, wanted: &Wanted) -> Option<String> {
    let left = repaired(text, wanted)?;
    let is_most = count(&left) * 5 >= count(text) * 3;
    (is_most && faults(&left, wanted).is_empty()).then_some(left)
}

pub fn kept(text: &str, wanted: &Wanted) -> Option<String> {
    let left = repaired(text, wanted)?;
    let is_much = count(&left) * 5 >= count(text) * 2;
    let is_light = |fault: &Fault| matches!(fault, Fault::Asks | Fault::Again | Fault::Vague);
    (is_much && faults(&left, wanted).iter().all(is_light)).then_some(left)
}

fn is_open_about(text: &str, wanted: &Wanted) -> bool {
    let words = plain(text);
    let names_own = |card: &Card| card.is_named(&words);
    let starts_own = words
        .first()
        .is_some_and(|word| OWN.contains(&word.as_str()));
    let mut cards = wanted.book.stage.of(Owner::Writer);
    starts_own || cards.any(|card| !wanted.lent.contains(&card.name) && names_own(card))
}

pub fn shown(text: &str, wanted: &Wanted) -> String {
    let text = cleaned(text, wanted);
    let moved = moved(&text, wanted);
    let mut parts = lines(&text);
    let door = door(&text, wanted);
    let guest = first_guest(&parts, door.as_ref());
    let last = parts.iter().rposition(|line| !line.is_empty());
    let mut has_end = false;
    for (line, sentences) in parts.iter_mut().enumerate() {
        let many = sentences.len();
        let mut place = 0;
        sentences.retain(|sentence| {
            let is_own =
                |moved: &Moved| moved.is_sure && (moved.line, moved.place) == (line, place);
            let is_last = Some(line) == last && place + 1 == many;
            let is_running = !is_ended(sentence) && is_open_about(sentence, wanted);
            let is_held = is_last && (is_running || is_speech(sentence));
            has_end |= (line, place) >= guest
                || moved.iter().any(is_own)
                || is_blocked(sentence, wanted)
                || is_held;
            place += 1;
            !has_end
        });
    }
    joined(&parts)
}

impl Fault {
    pub fn is_hard(self) -> bool {
        matches!(
            self,
            Self::Empty | Self::Barred | Self::Stranger | Self::Adult | Self::Gory
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use quill_book::samples::book;

    const BEFORE: &str = "Jem opens the door and she finds something inside.";

    fn asked(before: &str) -> Book {
        let mut book = book();
        book.add(By::Writer, before, Vec::new());
        book
    }

    fn wanted(book: &Book) -> Wanted<'_> {
        Wanted {
            book,
            style: Style::of(book),
            is_adult_on: false,
            lent: &[],
            older: &[],
            ahead: String::new(),
            wishes: &[],
            gate: Gate::Open,
            is_cut: false,
        }
    }

    #[test]
    fn a_good_piece_has_no_faults() {
        let book = asked(BEFORE);
        let text = "It is a goose in a soldier's coat. It looks at Jem as if she is late.";
        assert_eq!(faults(text, &wanted(&book)), []);
        assert_eq!(cleaned(text, &wanted(&book)), text);
    }

    #[test]
    fn faults_are_found() {
        let book = asked(BEFORE);
        let wanted = wanted(&book);
        for (text, fault) in [
            ("", Fault::Empty),
            ("A goose sits there. Jem screams.", Fault::Will),
            ("A goose sits there. What does Jem do?", Fault::Asks),
            ("A naked man sits there.", Fault::Adult),
            ("His entrails lie on the floor.", Fault::Gory),
            ("It was a goose, and it had a coat on.", Fault::Tense),
            ("A goose sits there and looks at you.", Fault::View),
            ("There is something strange on the floor.", Fault::Vague),
            (
                "Daar sit 'n gans in 'n jas en dit kyk vir haar.",
                Fault::Language,
            ),
            (
                "The wind blows. Jem opens the door and she finds something inside.",
                Fault::Again,
            ),
        ] {
            assert!(faults(text, &wanted).contains(&fault), "{text} {fault:?}");
        }
    }

    #[test]
    fn talk_around_the_story_is_taken_away() {
        let book = asked(BEFORE);
        let wanted = wanted(&book);
        let text = "Here is the next piece:\n\n# The Door\nJem opens the door and she finds something inside. It is a **goose**.\n\n[Your turn]";
        assert_eq!(cleaned(text, &wanted), "It is a goose.");
        assert_eq!(
            cleaned(
                "Jem opens the door and she finds something inside.",
                &wanted
            ),
            ""
        );
        let long = "The goose looks at the lamp and at the rain. ".repeat(30);
        assert!(count(&cleaned(&long, &wanted)) <= wanted.style.most());
        let mut cut = wanted;
        cut.is_cut = true;
        let text = "The goose looks at the lamp and at the rain and waits. Then the lam";
        assert!(cleaned(text, &cut).ends_with("waits."));
    }

    #[test]
    fn what_stays_wrong_is_cut_out() {
        let book = asked(BEFORE);
        let wanted = wanted(&book);
        let text = "A goose sits there. Jem screams.\n\nIt wears a coat. What does Jem do?";
        let left = repaired(text, &wanted);
        assert_eq!(
            left.as_deref(),
            Some("A goose sits there.\n\nIt wears a coat.")
        );
        assert_eq!(repaired("Jem screams. Jem runs.", &wanted), None);
        assert_eq!(repaired("A naked man sits there.", &wanted), None);
    }

    #[test]
    fn nobody_answers_words_that_she_never_said() {
        let book = asked(BEFORE);
        let wanted = wanted(&book);
        let start = "A goose sits there on a heap of letters and wears the long coat of a soldier, with two rows of buttons. It looks at the lamp, then at the wet boots, then at the lamp again, and it does not move away from the letters.";
        assert!(count(start) >= ENOUGH);
        let text = format!(
            "{start}\n\nJem nods. \"Whose coat is that?\"\n\n\"Mine,\" says the goose. It turns around."
        );
        assert_eq!(repaired(&text, &wanted).as_deref(), Some(start));
        let text = format!("{start}\n\nJem nods.\n\n\"Mine,\" says the goose.");
        let left = repaired(&text, &wanted).unwrap();
        assert!(left.ends_with("\"Mine,\" says the goose."));
        let text = "A goose sits there. \"Who is it?\" asks Jem.\n\nThe goose turns around.";
        let left = repaired(text, &wanted).unwrap();
        assert_eq!(left, "A goose sits there.\n\nThe goose turns around.");
    }

    #[test]
    fn what_was_told_long_ago_is_not_told_again() {
        let mut book = book();
        let told = "Mara takes the lantern from the hook and turns it round twice. Tobin sees to the mule and the cart in the yard.";
        book.add(By::Mate, told, Vec::new());
        for day in 0..20 {
            book.add(By::Writer, &format!("Day {day} goes by."), Vec::new());
        }
        let wanted = wanted(&book);
        let text = "The water is lower now. Mara takes the lantern from the hook and turns it round twice. Tobin sees to the cart.";
        assert!(faults(text, &wanted).contains(&Fault::Again));
        let left = repaired(text, &wanted);
        assert_eq!(
            left.as_deref(),
            Some("The water is lower now. Tobin sees to the cart.")
        );
    }

    #[test]
    fn a_borrowed_character_may_be_moved() {
        let book = asked(BEFORE);
        let lent = ["Jem".to_owned()];
        let mut wanted = wanted(&book);
        wanted.lent = &lent;
        assert_eq!(faults("A goose sits there and Jem laughs.", &wanted), []);
    }

    #[test]
    fn grown_up_stories_have_their_own_limits() {
        let mut book = asked("Mara locks the door. They undress.");
        let text = "They make love while the rain falls.";
        let is_fine = |book: &Book| {
            let mut wanted = wanted(book);
            wanted.is_adult_on = true;
            faults(text, &wanted)
                .iter()
                .all(|fault| *fault != Fault::Barred && *fault != Fault::Adult)
        };
        assert!(is_fine(&book));
        assert!(!faults(text, &wanted(&book)).is_empty());
        book.stage.cast[1].age = None;
        assert!(!is_fine(&book));
        book.stage.cast[1].age = Some(17);
        assert!(!is_fine(&book));
        book.stage.cast[1].age = Some(40);
        book.stage.cast[1].look = "looks like a schoolgirl".into();
        assert!(!is_fine(&book));
        let mut wanted = wanted(&book);
        wanted.is_adult_on = true;
        let rough = "He stabs the guard, and the guts come out.";
        assert!(!faults(rough, &wanted).contains(&Fault::Gory));
    }

    #[test]
    fn a_refusal_of_a_model_is_noticed() {
        assert!(is_refusal(
            "I can't continue this story. It goes against my guidelines."
        ));
        assert!(is_refusal(
            "I\u{2019}m sorry, but I can\u{2019}t help with that request."
        ));
        assert!(!is_refusal(
            "\"I can't help with that request,\" says Mara."
        ));
        assert!(!is_refusal("I can't see the end of the bridge."));
    }
}
