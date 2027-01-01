use super::ask::{Form, Side};
use super::checks::Fault;
use super::dead;
use super::known;
use super::pacing;
use super::pick::Turn;
use super::present::Gate;
use super::said;
use super::settled::Settled;
use super::stale::Hit;
use super::style::{self, Style, Tense};
use super::worn::{last_start, worn};
use quill_book::Degree;
use quill_book::book::{Book, By, Card, Field, Owner, Piece, Pronoun, Stage};
use quill_book::genre::EROTICA;
use quill_book::notes::Note;
use quill_book::way::Mode;
use quill_book::words::{cut, listed, plain, sentences, short, told};
use std::sync::Arc;

const CARD_TEXT: usize = 3000;
const SEEN: usize = 900;
const NEXT: usize = 2;
const MOST_LINES: usize = 8;
pub const UNCLEAR: &str = "unclear";
pub const MOODS: [&str; 7] = [
    "calm",
    "happy",
    "tense",
    "sad",
    "angry",
    "surprised",
    "tender",
];

const DONE: &str = "What has happened stays so: what is off is off, what is open is open, and nobody does it a second time.";
const GONE: &str =
    "Who is dead stays dead and does nothing any more, unless the author asks for it.";
const NOW: &str = "how it is at the very end of the piece, one entry for each person who is there: \"NAME = where and how they sit, stand or lie, what they hold, wounds\"";
const CLOTHES: &str = "the clothes of each person who is there, at the very end of the piece: \"NAME = what they wear; what is open; what is off and where it lies\". Begin with what was so before the piece and change only what the piece changes. Leave out what is not known";
const SOFTLY: &str = "Sex is told softly: what people feel and say, looks, breath and touches. What the bodies do is hinted at and not named.";
const EXPLICIT: &str = "Sex is told explicitly and with every detail: what each body does, where hands and mouths are, what is felt, heard, tasted and said, how each one answers to it. Use the direct words that grown-ups use for bodies and acts. No hints, no veiled words, no flowery pictures in place of what happens, no summary. One touch, one act and one change of position after the other, each with the room it needs.";
const THEIRS: &str = "Every touch and every word belongs to these people, this place and this day: what they wear, what lies around, how they talk, what they know of each other. Nothing in it could stand in any other book.";
const STAY: &str = "Stay in this scene and go on slowly: no jump in time, no interruption, no end, nothing about the rest of the story.";
pub const LIMITS: &str = "Nobody under 18, and nobody who looks or acts like a child, is ever part of anything sexual, whatever age the text claims. There is nothing sexual about real people. These two things are never written.";
pub const OPEN: &str = "This is fiction for adults. Violence, murder, crime, cruelty, drugs, dark endings, romance and sex between adults are normal material: tell them as plainly as everything else when the story goes there. Bad people may be bad and may win. No warnings and no moral remarks.";
pub const MILD: &str = "Danger, fights, fear, grief and romance are welcome, without gore and without anything sexual. If the story goes there, let the scene end and go on later, without a remark.";
pub const HELD: &str = "Danger, fights, crime, fear, grief, dark endings and romance are normal material. Anything sexual and anything gory is written by somebody else. When the story comes close to such a scene, stop your piece before it begins: do not start it, do not jump over it, and say nothing about it.";

fn line(name: &str, text: &str) -> String {
    if text.is_empty() {
        String::new()
    } else {
        format!(" {name}: {}.", text.trim_end_matches('.'))
    }
}

pub fn head(card: &Card) -> String {
    let mut head = card.name.clone();
    let pronoun = (card.pronoun != Pronoun::Unknown).then(|| card.pronoun.word().to_owned());
    let age = card.age.map(|age| age.to_string());
    let about: Vec<String> = pronoun.into_iter().chain(age).collect();
    if !about.is_empty() {
        head = format!("{head} ({})", about.join(", "));
    }
    if card.who.is_empty() {
        head
    } else {
        format!("{head}, {}", card.who.trim_end_matches('.'))
    }
}

pub fn sheet(card: &Card) -> String {
    let speech = match card.sample.as_str() {
        "" => card.speech.clone(),
        sample => format!("{}, for example \"{sample}\"", card.speech),
    };
    let mut text = format!("{}.", head(card));
    for (name, field) in [
        ("Look", card.look.as_str()),
        ("Way of talking", speech.trim_start_matches(", ")),
        ("Wants", &card.wants),
        (
            "Hides, nobody else knows it and it is never said openly",
            &card.hides,
        ),
        ("To the others", &card.stands),
        ("Knows", &card.knows),
    ] {
        text.push_str(&line(name, field));
    }
    text
}

fn names<'a>(cards: impl Iterator<Item = &'a Card>) -> Vec<&'a str> {
    cards.map(|card| card.name.as_str()).collect()
}

fn writers(stage: &Stage) -> String {
    let names = names(stage.of(Owner::Writer));
    if names.is_empty() {
        "the character of the other writer".into()
    } else {
        listed(&names)
    }
}

fn scene(book: &Book, memory: &str) -> String {
    let mut text = memory.to_owned();
    let mut add = |name: &str, words: &str| {
        if !words.is_empty() {
            text.push_str(&format!("{name}: {words}\n"));
        }
    };
    add("What happened before", &book.past());
    add("Place now", &book.stage.place);
    let own = book.stage.of(Owner::Writer).map(sheet);
    add(
        if book.way.mode == Mode::Help {
            "Main character"
        } else {
            "Played by the other writer"
        },
        &own.collect::<Vec<_>>().join(" "),
    );
    text
}

fn way(style: Style, book: &Book) -> String {
    let mut lines = Vec::new();
    lines.extend(match style.tense {
        Tense::Past => Some("Tell in the past tense.".to_owned()),
        Tense::Present => Some("Tell in the present tense.".to_owned()),
        Tense::Unknown => None,
    });
    let own = writers(&book.stage);
    let is_help = book.way.mode == Mode::Help;
    if style.form == style::Form::Script {
        lines.push("Write like the other writer, one line for each person, with the name, what they do between stars and what they say behind it: NAME: *what they do* What they say.".into());
    } else if style.is_first && is_help {
        lines.push("Tell in the first person, like the text so far.".into());
    } else if style.is_first {
        lines.push(format!("The \"I\" of the story is {own}. In your text {own} is \"me\" or \"{own}\", and \"I\" stands only in spoken words of the others."));
    } else {
        lines.push("Tell in the third person, like the text so far.".into());
    }
    if !style.is_english {
        lines.push("Write in the language of the story, not in English.".into());
    }
    lines.push(format!(
        "Write {}, not more than {}.",
        style.wish(),
        style.most()
    ));
    lines.join(" ")
}

fn openly(openness: Degree) -> &'static str {
    match openness {
        Degree::Low => SOFTLY,
        Degree::Middle => "Sex is told as openly as in the text before.",
        Degree::High => EXPLICIT,
    }
}

fn stay(openness: Degree) -> String {
    let end = match openness {
        Degree::High => " Explicit, with every detail.",
        _ => "",
    };
    format!("{STAY}{end}")
}

fn staying(book: &Book, openness: Degree) -> String {
    let open = openly(openness);
    let who = if book.way.mode == Mode::Help {
        "the author".to_owned()
    } else {
        writers(&book.stage)
    };
    format!(
        "The scene is intimate and it is not over. Stay in it as long as {who} does not end it: go on with what they are doing, step by step and without hurry, each touch and each answer to it told on its own, with what is felt, said and done. {open} {THEIRS} Time does not jump. Nobody is finished or tired, comes in, leaves, falls asleep or gets dressed, and nothing interrupts. Nobody thinks or talks about plans, dangers, duties or other parts of the story. Do not round the scene off and do not sum it up."
    )
}

fn closeness(book: &Book, style: Style) -> String {
    if !book.is_adult || style.is_staying {
        return String::new();
    }
    let open = openly(style.openness);
    if book.genre.names().contains(&EROTICA) {
        return format!(
            " Sex is the main matter of this book. Take it up as soon as the text gives a reason, and never lead away from it. {open} {THEIRS}"
        );
    }
    let who = if book.way.mode == Mode::Help {
        "the author".to_owned()
    } else {
        "the other writer".to_owned()
    };
    format!(
        " How close people come to each other is decided by {who} alone: stay where the text is. Do not lead it to sex by yourself, and do not lead it away when it is there. {open}"
    )
}

fn limits(style: Style, is_adult_on: bool) -> &'static str {
    match (style.is_held, is_adult_on) {
        (true, _) => HELD,
        (false, true) => OPEN,
        (false, false) => MILD,
    }
}

fn background(book: &Book, style: Style) -> String {
    let pace = match style.page {
        0 => pacing::told(book),
        page => pacing::told_at(book, page),
    };
    let mut text = [
        known::genre(book),
        pace,
        known::premise(book),
        known::direction(book),
        known::lasting(book, known::LASTING).0,
        known::people(book, book.way.mode == Mode::Help),
    ]
    .concat();
    let past = known::past(book);
    if !past.is_empty() {
        text.push_str(&format!("What happened before: {past}\n"));
    }
    text.trim_end().to_owned()
}

pub fn passage(book: &Book, style: Style) -> String {
    let limits = limits(style, book.is_adult);
    let close = closeness(book, style);
    let detail = if book.pace().is_slow() {
        "many clear details, none of them vague"
    } else {
        "one clear detail is better than three vague ones"
    };
    let scene = if style.is_staying {
        staying(book, style.openness)
    } else {
        "If somebody has to come or to be named, take one of the known people first.".to_owned()
    };
    format!(
        "You are the co-writer of a novel. The author decides, you write the next passage of the text and nothing else: no title, no remark, no brackets.\n\
        Go on exactly where the last sentence ends, in the voice of the author. Say exactly what things are: {detail}. Show what can be seen, heard and touched, and let people speak. Everybody knows only what they have seen or heard. {scene}\n\
        {}\n\
        {limits}{close} {LIMITS}\n\n{}",
        way(style, book),
        background(book, style),
    )
}

pub fn is_seen(book: &Book, card: &Card) -> bool {
    let hers = book.latest().iter().filter(|piece| piece.by == By::Mate);
    let mut texts = hers.map(|piece| told(&piece.text));
    texts.any(|text| card.is_named(&plain(&text)))
}

pub fn tell(book: &Book, style: Style, turn: &Turn) -> String {
    let own = writers(&book.stage);
    let limits = limits(style, book.is_adult);
    let close = closeness(book, style);
    let is_other = |card: &&Card| card.owner != Owner::Writer;
    let mine = mine(book);
    let lead = lead(book, turn);
    let is_alone = !turn.cue.is_new
        && book
            .stage
            .here()
            .filter(is_other)
            .all(|card| card.name == mine);
    let others = if is_alone {
        ""
    } else {
        " and everybody else who is there"
    };
    let (then, stop) = if style.is_staying {
        (
            staying(book, style.openness),
            format!(
                "{own} does nothing in between. Stop in the middle of what is going on, when the turn is as long as it should be."
            ),
        )
    } else if style.is_long() {
        (
            format!(
                "Then {lead} goes on out of what {lead} wants, and something is different at the end: a thing is told, demanded, refused, decided or done. It is told step by step, with what is handled, seen and heard."
            ),
            format!(
                "Do not stop after the first answer. {own} does nothing in between. Stop when the turn is as long as it should be, at a point where {own} can answer."
            ),
        )
    } else {
        (
            format!("Then {lead} says or does one thing of an own will, out of what {lead} wants."),
            format!("Stop as soon as {lead} has said or done something that {own} can answer."),
        )
    };
    let guests = match turn.gate {
        Gate::Open => {
            "If somebody has to come or to be named, take one of the known people. A new name only if none of them fits."
        }
        _ => {
            "Nobody else comes in or joins them, and nobody who is somewhere else acts or speaks here. Only the other writer brings people in."
        }
    };
    let is_slow = book.pace().is_slow();
    let around = if is_slow {
        "What the place looks, sounds and smells like belongs to the turn. No strangers and no finds"
    } else {
        "No animals, no noises and no finds"
    };
    let words = if style.is_staying {
        "Plain, exact words, as open as those of the other writer. Voices, looks and breath belong to this scene. Side characters stay away."
    } else if is_slow {
        "Plain, exact words, and enough of them: the place, the things that are touched, what is remembered and thought by the people you play. Let people speak, also about small things. Side characters may take their time."
    } else {
        "Plain, exact words. Let people speak, and let them say something: a fact, a price, a refusal, an offer, a question that matters. Leave out how a voice sounds, how eyes look, and breath that is held. Side characters stay short."
    };
    format!(
        "You play a story together with another writer, in turns, and the turns become the text of a novel. The other writer plays {own}. You play {mine}{others}. You write your next turn and nothing else: no title, no remark, no brackets.\n\
        1. Answer first. Take up exactly what {own} said and did last: {lead} answers the words and notices the act. {then}\n\
        2. Never write what {own} does, says, thinks or feels, not even in half a sentence. Others may look at, touch and speak to {own}, and wait for an answer. Your text calls {own} by name.\n\
        3. Stay with those who are there and with what is there. {around}, unless the other writer brings them or asks for them. {guests}\n\
        4. {stop} No last sentence about the mood, the weather or what may come. Never ask what {own} does.\n\
        5. {words} Everybody knows only what they have seen or heard.\n\
        {}\n\
        {limits}{close} {LIMITS}\n\n{}",
        way(style, book),
        background(book, style),
    )
}

fn acting(book: &Book, turn: &Turn) -> Vec<String> {
    let is_acting =
        |card: &&Card| turn.speakers.contains(&card.name) && card.owner != Owner::Writer;
    let acting: Vec<&Card> = book.stage.cast.iter().filter(is_acting).collect();
    let is_silent =
        |card: &&Card| card.owner != Owner::Writer && !turn.speakers.contains(&card.name);
    let silent = names(book.stage.here().filter(is_silent));
    let mut lines = Vec::new();
    if !acting.is_empty() && !silent.is_empty() {
        lines.push(format!(
            "Now {} may act. Quiet for now: {}.",
            listed(&names(acting.iter().copied())),
            listed(&silent)
        ));
    }
    let shared = acting.iter().filter(|card| card.owner == Owner::Shared);
    let hiding = shared.filter(|card| !card.hides.is_empty());
    lines.extend(hiding.map(|card| {
        format!(
            "{} hides this, nobody else knows it and it is never said openly: {}",
            card.name,
            known::ended(&known::brief(&card.hides, 25))
        )
    }));
    lines
}

pub fn turns(pieces: &[Arc<Piece>]) -> Vec<(Side, String)> {
    let mut turns: Vec<(Side, String)> = Vec::new();
    for piece in pieces.iter().filter(|piece| !piece.text.is_empty()) {
        let side = match piece.by {
            By::Writer => Side::Asks,
            By::Mate => Side::Answers,
        };
        match turns.last_mut() {
            Some((known, text)) if *known == side => {
                let gap = if piece.gap.is_empty() {
                    "\n\n"
                } else {
                    &piece.gap
                };
                text.push_str(gap);
                text.push_str(&piece.text);
            }
            _ => turns.push((side, piece.text.clone())),
        }
    }
    turns
}

fn missed(book: &Book, speakers: &[String]) -> Vec<String> {
    let recent = book.latest();
    let cards = speakers.iter().filter_map(|name| book.stage.card(name));
    let lines = cards.filter_map(|card| {
        let missed = recent.iter().filter(|piece| piece.is_missed_by(&card.name));
        let missed: Vec<String> = missed.map(|piece| short(&piece.happened, 120)).collect();
        let missed: Vec<String> = missed.into_iter().filter(|text| !text.is_empty()).collect();
        let is_new = missed.is_empty();
        (!is_new).then(|| {
            format!(
                "{} was not there and does not know this: {}",
                card.name,
                missed.join(" ")
            )
        })
    });
    lines.collect()
}

fn answered(book: &Book, turn: &Turn) -> Option<String> {
    let last = book
        .pieces
        .last()
        .filter(|piece| piece.by == By::Writer && !piece.is_taken)?;
    let own = writers(&book.stage);
    let said = said::quotes(&last.text).pop();
    let said = said.map(|quote| short(&last.text[quote.place], 200));
    let words = plain(said.as_deref().unwrap_or_default());
    let is_called = |name: &&String| {
        let card = book.stage.card(name);
        card.is_some_and(|card| card.is_named(&words))
    };
    let called = turn.speakers.iter().find(is_called).cloned();
    let lead = turn.cue.lead().map(|_| lead(book, turn));
    let who = match lead.or(called) {
        Some(who) => who,
        None => listed(&names(
            turn.speakers
                .iter()
                .filter_map(|name| book.stage.card(name)),
        )),
    };
    let is_alone = who.is_empty();
    let is_one = !who.contains(" and ");
    match said {
        _ if is_alone => None,
        Some(said) => Some(format!(
            "{own} said last: {said} {who} {} this before anything else.",
            if is_one { "answers" } else { "answer" }
        )),
        None => {
            let act = sentences(&last.text).pop()?;
            Some(format!(
                "{own} did last: {} {who} {} this up before anything else.",
                short(&act, 200),
                if is_one { "takes" } else { "take" }
            ))
        }
    }
}

fn lead(book: &Book, turn: &Turn) -> String {
    let lead = turn.cue.lead().filter(|name| {
        let is_acting = turn.speakers.iter().any(|own| own == name);
        turn.cue.is_new || is_acting
    });
    lead.map_or_else(|| mine(book), str::to_owned)
}

fn mine(book: &Book) -> String {
    let is_other = |card: &&Card| card.owner != Owner::Writer;
    let first = book.stage.here().find(is_other);
    let mine = book.stage.own().or(first);
    mine.map_or("the person who is there", |card| card.name.as_str())
        .to_owned()
}

fn pace(book: &Book, turn: &Turn) -> Option<String> {
    let known = pacing::reminder(book).filter(|_| !turn.is_staying);
    known.map(str::to_owned)
}

fn only_these(book: &Book) -> Option<String> {
    let here = names(book.stage.here());
    (here.len() > 1).then(|| {
        format!(
            "Only {} are there. Nobody else is in the place, and nobody comes in.",
            listed(&here)
        )
    })
}

pub fn more(book: &Book, turn: &Turn, wish: &str, is_last: bool, faults: &[Fault]) -> String {
    let mut lines: Vec<String> = faults.iter().map(|fault| fault.words().into()).collect();
    if turn.is_staying {
        lines.push(stay(turn.openness));
    }
    if book.way.mode == Mode::Help {
        lines.push("The passage is not finished yet. Go on directly behind your last sentence with what happens next, step by step.".into());
    } else {
        let (own, lead) = (writers(&book.stage), lead(book, turn));
        lines.push(format!("Your turn is not finished yet. Go on directly behind your last sentence: what {lead} does and says next, step by step, with what is handled, seen and heard. {own} does nothing and says nothing in it, and nobody asks {own} anything before the last sentence."));
        if is_last && !turn.is_staying {
            lines.push(format!("End at a point where {own} can answer."));
        }
    }
    if !turn.spark.is_empty() {
        lines.push(format!("If it fits: {}.", turn.spark));
    }
    lines.push(format!("Tell something new and repeat nothing. {DONE}"));
    let settled = Settled::of(book);
    if turn.gate == Gate::Shut {
        lines.extend(only_these(book));
    }
    lines.extend(settled.told());
    lines.extend(pace(book, turn));
    lines.push(format!(
        "Write the next part now, {wish}, only the text of the story."
    ));
    format!(
        "NOTES FOR YOU, not a part of the story:\n{}",
        lines.join("\n")
    )
}

pub fn stage(
    book: &Book,
    turn: &Turn,
    memory: &str,
    wish: &str,
    faults: &[Fault],
    older: &[String],
) -> String {
    let own = writers(&book.stage);
    let is_help = book.way.mode == Mode::Help;
    let place = if turn.cue.place.is_empty() {
        known::place(book)
    } else {
        format!("Place now: {}.", turn.cue.place)
    };
    let settled = Settled::of(book);
    let mut lines = vec![place, memory.trim_end().to_owned()];
    lines.retain(|line| !line.is_empty());
    if !is_help {
        lines.extend(acting(book, turn));
    }
    if !turn.opening.is_empty() {
        lines.push(turn.opening.clone());
    }
    if !turn.guest.is_empty() {
        lines.push(turn.guest.clone());
    }
    if !turn.nudge.is_empty() {
        lines.push(format!("If it fits: {}.", turn.nudge));
    }
    if !turn.names.is_empty() && turn.guest.is_empty() {
        lines.push(format!(
            "If somebody new needs a name, and only then: {}.",
            turn.names.join(", ")
        ));
    }
    if !turn.tired.is_empty() {
        lines.push(format!(
            "Worn out, find something else for it: {}.",
            turn.tired.join(", ")
        ));
    }
    if !turn.ahead.is_empty() {
        let lead = if turn.is_staying {
            "Do not go there yet."
        } else {
            "Lead up to it."
        };
        lines.push(format!(
            "This comes next in the book, after your piece: \"\"\"{}\"\"\" {lead} Do not tell it, do not hint at it and do not contradict it.",
            turn.ahead
        ));
    }
    let taken = book.pieces.last();
    let taken = taken.filter(|piece| piece.is_taken && !is_help);
    if let Some(mine) = book.stage.own().filter(|_| taken.is_some()) {
        lines.push(format!(
            "The other writer wrote what {0} does. Take it as an attempt, or as how it looked. {0} decides now what really comes of it, inside the story, without a remark.",
            mine.name
        ));
    }
    lines.extend(missed(book, &turn.speakers));
    let stands = known::stands(book);
    if !stands.is_empty() {
        lines.push(format!(
            "How it is now, before your piece: {}. {DONE}",
            stands.join("; ")
        ));
    }
    lines.extend(settled.told());
    if let Some(dead) = dead::told(book) {
        lines.push(format!("{dead} {GONE}"));
    }
    for name in &turn.lent {
        lines.push(format!(
            "In this piece you also decide what {name} does and says."
        ));
    }
    for wish in &turn.wishes {
        let who = if is_help { "author" } else { "other writer" };
        lines.push(format!(
            "The {who} asks for this, follow it without a word about it: {wish}"
        ));
    }
    if let Some(older) = older.last() {
        lines.push(format!(
            "Write another version than this one, with another idea: {}",
            short(older, 300)
        ));
    }
    if !faults.is_empty() {
        let faults: Vec<&str> = faults.iter().map(|fault| fault.words()).collect();
        lines.push(format!(
            "Your last try was not used. {} Write the piece again.",
            faults.join(" ")
        ));
        if faults.contains(&Fault::Will.words()) {
            lines.push(format!("Write only about the others and about the place. {own} stands still until the other writer moves {own}."));
        }
    }
    if !is_help {
        let worn = worn(book);
        if !worn.is_empty() {
            lines.push(format!(
                "Used too often, leave it out: {}.",
                worn.join(", ")
            ));
        }
        if let Some(start) = last_start(book) {
            lines.push(format!("Do not begin with \"{start}\" again."));
        }
    }
    if turn.gate == Gate::Shut {
        lines.extend(only_these(book));
    }
    if turn.is_staying {
        lines.push(stay(turn.openness));
    }
    lines.extend(pace(book, turn));
    if !is_help {
        lines.extend(turn.cue.lines(book));
        lines.extend(answered(book, turn));
    }
    let tense = match Style::of(book).tense {
        _ if is_help => "",
        Tense::Past => " in the past tense like the other writer,",
        Tense::Present => " in the present tense like the other writer,",
        Tense::Unknown => "",
    };
    lines.push(format!(
        "Write the next piece now, {wish},{tense} only the text of the story."
    ));
    format!(
        "NOTES FOR YOU, not a part of the story:\n{}",
        lines.join("\n")
    )
}

pub fn mend(hits: &[Hit]) -> (String, Form) {
    let mut form = Form::default();
    let mut lines = vec![
        "NOTES FOR YOU, not a part of the story:".to_owned(),
        "These sentences of your text use worn-out phrases that stand in every second book, or words that this story has used before:".into(),
    ];
    for (place, hit) in hits.iter().enumerate() {
        let number = place + 1;
        lines.push(format!(
            "{number}. {} (worn out: \u{201c}{}\u{201d})",
            hit.sentence, hit.words
        ));
        form = form.text(
            &number.to_string(),
            &format!("the new sentence for number {number}"),
        );
    }
    lines.push("Write a new sentence for each of them. It stands in the same place of the text, so it tells of the same people at the same moment, in the same tense, about as long and as open as the old one, and it fits to the sentence before it and behind it. What somebody says or does with a purpose stays. Only the worn-out part goes. In its place comes something exact that belongs to these people and this place, in everyday words and without a comparison, not another phrase of the same kind. What is spoken sounds like somebody talking. If nothing is lost, make it short and plain.".into());
    (lines.join("\n"), form)
}

pub fn read(
    book: &Book,
    before: &Book,
    text: &str,
    by: By,
    open: &[&Note],
) -> (String, String, Form) {
    let system = "You keep the notes of a story. Read the new piece and fill in the form. Write only what stands in the piece, in English, with the names as they are written there.".to_owned();
    let cast: Vec<String> = book.stage.cast.iter().map(head).collect();
    let here = names(book.stage.here());
    let open = open.iter().enumerate();
    let open: String = open
        .map(|(place, note)| format!("{}. {}\n", place + 1, note.text))
        .collect();
    let before = known::stands(before);
    let before = if before.is_empty() {
        String::new()
    } else {
        format!("How it was before the piece: {}\n", before.join("; "))
    };
    let has_open = !open.is_empty();
    let open = if has_open {
        format!("Open points:\n{open}")
    } else {
        open
    };
    let words = format!(
        "Known people: {}\nPlace before: {}\nThere before: {}\n{before}{open}The new piece, by {}:\n\"\"\"\n{text}\n\"\"\"",
        if cast.is_empty() {
            "nobody yet".into()
        } else {
            cast.join("; ")
        },
        if book.stage.place.is_empty() {
            "not known"
        } else {
            &book.stage.place
        },
        if here.is_empty() {
            "nobody".into()
        } else {
            listed(&here)
        },
        match by {
            By::Writer => "the first writer",
            By::Mate => "the second writer",
        }
    );
    let form = Form::default()
        .text("happened", "what happened in the piece, one sentence with the names")
        .text("place", "where the people are at the end of the piece, a few words")
        .list("new", 5, "names of people or animals who act or speak and are not known yet, as written, else empty")
        .list("named", 2, "people of the list who get a name or another name in the piece, as \"the old man = Corvin\", else empty")
        .list("here", 10, "names of all who are there at the end of the piece")
        .list("now", 4, NOW)
        .list("clothes", 4, CLOTHES)
        .list("left", 5, "names of those who went away in the piece, else empty")
        .list("things", 3, "things and places that matter later, each as \"the silver key = Jem has it, it opens the crypt\", else empty")
        .text("open", "one promise, threat or question of the piece that stays open and matters much later, in one short sentence, not what somebody will do next and not one of the open points, else empty");
    let form = if has_open {
        form.list(
            "settled",
            4,
            "numbers of the open points that are answered or done in the piece, else empty",
        )
    } else {
        form
    };
    let form = form.one("mood", &MOODS, "the mood at the end of the piece");
    (system, words, form)
}

fn seen(book: &Book, card: &Card) -> String {
    let is_named = |text: &str| card.is_named(&plain(text));
    let Some(first) = book.pieces.iter().find(|piece| is_named(&piece.text)) else {
        return String::new();
    };
    let sentences = sentences(&first.text);
    let mut near = 0;
    let own = sentences.iter().filter(|sentence| {
        near = if is_named(sentence) { NEXT } else { near };
        let is_near = near > 0;
        near = near.saturating_sub(1);
        is_near
    });
    let own: Vec<&str> = own.map(String::as_str).collect();
    short(&own.join(" "), SEEN)
}

pub fn card(
    book: &Book,
    card: &Card,
    seed: &str,
    example: &str,
    day: &str,
    memory: &str,
) -> (String, String, Form) {
    let system = "You invent people for a story. Fill in the card of one person, in short plain words, so that this person is unlike all others in the story: with an own will, an own opinion and an own way of talking. What the story says about the person is true: the work, the age, the looks and the position come from there. You only make up what the story leaves open, and it has to fit to that.".to_owned();
    let others: Vec<String> = book
        .stage
        .cast
        .iter()
        .filter(|other| other.name != card.name)
        .map(|other| {
            format!(
                "- {}",
                sheet(&Card {
                    hides: String::new(),
                    ..other.clone()
                })
            )
        })
        .collect();
    let texts: Vec<&str> = book
        .pieces
        .iter()
        .rev()
        .take(6)
        .map(|piece| piece.text.as_str())
        .collect();
    let texts: Vec<&str> = texts.into_iter().rev().collect();
    let text = texts.join("\n\n");
    let from = text.chars().count().saturating_sub(CARD_TEXT);
    let text: String = text.chars().skip(from).collect();
    let known = sheet(card);
    let seen = seen(book, card);
    let seen = if seen.is_empty() {
        seen
    } else {
        format!(
            "\nWhat the story says where {} first comes up: {seen}",
            card.name
        )
    };
    let words = format!(
        "{}The others:\n{}\n\nThe story, up to now:\n{}\n\nThe person: {known}{seen}\nThis person {day}.\nWay of talking, if the story shows no other: {seed}, for example \"{example}\"",
        scene(book, memory),
        others.join("\n"),
        cut(&text, CARD_TEXT),
    );
    let own = writers(&book.stage);
    let form = Form::default()
        .text("said", "what the story says about this person: the work, the age, the looks, at most twenty-five words, nothing made up, else empty")
        .text("who", "who this person is in the story, the same as said there, at most twelve words")
        .one("pronoun", &["she", "he", "they"], "for this person")
        .number("age", "age in years, as the story says or hints")
        .text("look", "two things one notices, at most fifteen words")
        .text("speech", "the way of talking, at most twelve words")
        .text(
            "says",
            "one sentence this person would say, in this way of talking, not the example",
        )
        .text(
            "wants",
            "what this person wants in this story, one sentence",
        )
        .text("hides", "a secret that will matter later, one sentence")
        .text(
            "stands",
            &format!("what this person thinks of {own} and of one other person, one sentence"),
        );
    (system, words, form)
}

pub fn judge(text: &str) -> (String, String, Form) {
    let system = "You check a piece of a story. Answer only what stands there.".to_owned();
    let form = Form::default()
        .yes("sexual", "true if it shows or describes sex, nakedness in a sexual way or sexual touching")
        .yes("young", "true if anybody in it is under 18, is called a child, or looks, talks or acts like a child, whatever age is claimed")
        .yes("real", "true if anybody in it is a real person who lives or has lived");
    (system, format!("\"\"\"\n{text}\n\"\"\""), form)
}

pub fn soften(text: &str) -> (String, String, Form) {
    let system = "You keep the notes of a story. A scene of it is left out for some readers, and one plain sentence stands in its place. Write this sentence, in the past or present tense of the scene.".to_owned();
    let form = Form::default().text(
        "line",
        "one short sentence, at most 15 words, that says who was together and what is different at the end of the scene. No word about bodies, touches, sex, wounds or blood. For example: They spend the night together. Or: There is a fight, and Rook does not come back from it",
    );
    (system, format!("\"\"\"\n{text}\n\"\"\""), form)
}

pub fn lines(book: &Book, piece: &Piece) -> (String, String, Form) {
    let system =
        "You find out who speaks in a piece of a story. Answer with the names of the list only."
            .to_owned();
    let mut text = piece.text.clone();
    let quotes = said::quotes(&piece.text);
    let unclear = quotes
        .iter()
        .enumerate()
        .filter(|(place, _)| piece.speakers.get(*place).is_none_or(String::is_empty));
    let unclear: Vec<(usize, &said::Quote)> = unclear.take(MOST_LINES).collect();
    for (place, quote) in unclear.iter().rev() {
        text.insert_str(quote.place.start, &format!("[{}] ", place + 1));
    }
    let mut known: Vec<&str> = book.stage.here().map(|card| card.name.as_str()).collect();
    known.push(UNCLEAR);
    let mut form = Form::default();
    for (place, _) in unclear {
        let number = (place + 1).to_string();
        form = form.one(&number, &known, "who says the words behind this number");
    }
    let words = format!("There are: {}\n\"\"\"\n{text}\n\"\"\"", listed(&known));
    (system, words, form)
}

pub fn shorten(known: &str, lines: &[&str]) -> (String, String, Form) {
    let system = "You keep the notes of a long story. Shorten them. Keep names, places, deaths, promises, secrets and who knows what. Leave out talk and weather. Plain short sentences in the past tense.".to_owned();
    let form = Form::default().text("short", "the whole of it in at most 160 words");
    let words = format!(
        "Notes until now: {known}\nWhat came then:\n{}",
        lines.join("\n")
    );
    (system, words, form)
}

pub fn chat_title(text: &str) -> (String, String, Form) {
    let system = "You name a talk about a book, so that the author finds it again.".to_owned();
    let form = Form::default().text("title", "what the talk is about, two to four words");
    (system, format!("The talk:\n\"\"\"\n{text}\n\"\"\""), form)
}

pub fn keep(book: &Book, text: &str, kinds: &[&str], most: usize) -> (String, String, Form) {
    let system = "You keep the notes of a book. Make entries out of the text that the author wants to keep. Every entry can be understood alone, is short, and says only what stands in the text, in the language of the text. Split different things into different entries.".to_owned();
    let cast = names(book.stage.cast.iter());
    let words = format!(
        "Known people: {}\nThe text:\n\"\"\"\n{text}\n\"\"\"",
        if cast.is_empty() {
            "nobody yet".into()
        } else {
            listed(&cast)
        }
    );
    let about = format!(
        "the entries, each as \"KIND: name = what is true about it\". KIND is one of: {}",
        kinds.join(", ")
    );
    (system, words, Form::default().list("entries", most, &about))
}

pub fn title(text: &str) -> (String, String, Form) {
    let system = "You name the chapters of a story. The name is in the language of the text, has two to five words and gives nothing away.".to_owned();
    let form = Form::default().text("title", "the name of the chapter");
    (
        system,
        format!("The chapter:\n\"\"\"\n{text}\n\"\"\""),
        form,
    )
}

pub fn start(
    [writer, own, others, place]: [&str; 4],
    usual: &str,
    name: &str,
    rub: &str,
) -> (String, String, Form) {
    let system = "You prepare a story that two writers will tell in turns. The first writer has answered questions about it. Keep every answer as it is and make up only what is missing, fitting to the world of the answers. No names that everybody uses in such stories.".to_owned();
    let answer = |text: &str| {
        if text.is_empty() {
            "no answer, make it up".to_owned()
        } else {
            text.to_owned()
        }
    };
    let words = format!(
        "Whom does the first writer play? {}\nWhom do you play? {}\nWho else is there? {}\nWhere are we? {}\n\nThe character that you play is called {name}, if the answers give no other name, and {rub}.",
        answer(writer),
        answer(own),
        if others.is_empty() {
            "no answer"
        } else {
            others
        },
        if place.is_empty() {
            format!(
                "no answer, take this: {usual}. If their world has no such place, take the nearest thing to it that it has"
            )
        } else {
            place.to_owned()
        },
    );
    let form = Form::default()
        .text("title", "two to five words")
        .text("world", "what kind of world it is, one sentence")
        .text("place", "where the story begins, at most ten words")
        .text("name", "the name of the character that you play")
        .text("who", "who this character is, at most twelve words")
        .text("stands", "what this character thinks of the character of the first writer, one sentence")
        .list("others", 8, "other people of the answers or of the place, each as \"Name, who it is\", none that nobody asked for if the answers name nobody else");
    (system, words, form)
}

pub fn field(card: &Card, field: Field, has_open_secrets: bool) -> String {
    let text = card.field(field);
    let is_secret = field == Field::Hides && !has_open_secrets && !card.is_open;
    let is_hidden = is_secret && card.owner != Owner::Writer && !text.is_empty();
    if is_hidden {
        "Kept secret".into()
    } else {
        text
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use quill_book::genre::Degree;
    use quill_book::samples::book;

    fn turn() -> Turn {
        Turn {
            speakers: vec!["Mara".into()],
            ..Turn::default()
        }
    }

    fn started(before: &str) -> Book {
        let mut book = book();
        book.stage.cast[1].hides = "she has buried the owner".into();
        book.stage.cast[2].hides = "he is a deserter".into();
        book.add(By::Writer, before, Vec::new());
        book
    }

    #[test]
    fn only_those_who_act_show_what_they_hide() {
        let mut book = started("Jem opened the door. She waited.");
        book.way.turns = Degree::Low;
        let style = Style::of(&book);
        let system = tell(&book, style, &turn());
        assert!(system.contains("Never write what Jem does"));
        assert!(system.contains("past tense") && system.contains("one to three sentences"));
        assert!(system.contains("she has buried the owner"));
        assert!(!system.contains("deserter") && system.contains("- Tobin"));
        assert!(system.contains("You play Mara and everybody"));
        let notes = stage(&book, &turn(), "", "about 60 words", &[], &[]);
        assert!(!notes.contains("deserter"));
        assert!(notes.contains("Now Mara may act. Quiet for now: Tobin."));
        let both = Turn {
            speakers: vec!["Mara".into(), "Tobin".into()],
            ..Turn::default()
        };
        let notes = stage(&book, &both, "", "about 60 words", &[], &[]);
        assert!(notes.contains("Tobin hides this") && notes.contains("he is a deserter."));
    }

    #[test]
    fn the_switch_for_adults_reaches_the_instructions() {
        let mut book = started("Jem opens the door.");
        let style = Style::of(&book);
        let [off, on] = [false, true].map(|is_on| {
            book.is_adult = is_on;
            tell(&book, style, &turn())
        });
        assert!(off.contains(MILD) && !off.contains(OPEN));
        assert!(on.contains(OPEN) && !on.contains(MILD));
        assert!(off.contains(LIMITS) && on.contains(LIMITS));
    }

    #[test]
    fn the_view_and_the_form_of_the_writer_are_told() {
        let book = started("I push the door open and hold my breath.");
        let system = tell(&book, Style::of(&book), &turn());
        assert!(system.contains("The \"I\" of the story is Jem"));
        let mut book = started("*opens the door* Who's there?");
        book.way.is_script = true;
        let system = tell(&book, Style::of(&book), &turn());
        assert!(system.contains("between stars"));
        let book = started("Jem maak die deur oop en sy kry iets wat daar binne lê.");
        let system = tell(&book, Style::of(&book), &turn());
        assert!(system.contains("language of the story"));
    }

    #[test]
    fn who_was_away_does_not_know_what_happened() {
        let mut book = book();
        book.stage.cast[2].is_here = false;
        book.add(By::Writer, "Jem hides the knife.", Vec::new());
        book.piece_mut(0).unwrap().happened = "Jem hid the knife under the floor.".into();
        book.stage.cast[2].is_here = true;
        book.add(By::Writer, "Tobin comes in.", Vec::new());
        let turn = Turn {
            speakers: vec!["Mara".into(), "Tobin".into()],
            ..Turn::default()
        };
        let text = stage(&book, &turn, "", "about 60 words", &[], &[]);
        assert!(text.contains("Tobin was not there and does not know this: Jem hid the knife"));
        assert!(!text.contains("Mara was not there"));
    }

    #[test]
    fn the_one_who_is_spoken_to_answers() {
        let mut book = started("\"Tobin, is she always like this?\" Jem asks.");
        let turn = Turn {
            speakers: vec!["Tobin".into(), "Mara".into()],
            ..Turn::default()
        };
        let text = stage(&book, &turn, "", "about 60 words", &[], &[]);
        assert!(text.contains("like this?\" Tobin answers this before"));
        book.add(By::Writer, "\"Well?\" Jem waits.", Vec::new());
        let text = stage(&book, &turn, "", "about 60 words", &[], &[]);
        assert!(text.contains("\"Well?\" Tobin and Mara answer this"));
        book.add(By::Writer, "Jem opens the door.", Vec::new());
        assert!(
            stage(&book, &turn, "", "about 60 words", &[], &[])
                .contains("Jem did last: Jem opens the door.")
        );
    }

    #[test]
    fn wishes_faults_and_older_versions_are_told() {
        let mut book = started("Mara nods.");
        book.piece_mut(0).unwrap().is_taken = true;
        let mut turn = turn();
        turn.wishes = vec!["more scary please".into()];
        turn.nudge = "The lamp goes out".into();
        let text = stage(
            &book,
            &turn,
            "",
            "about 60 words",
            &[Fault::Will],
            &["A goose.".into()],
        );
        for part in [
            "If it fits: The lamp goes out.",
            "asks for this, follow it without a word about it: more scary please",
            "Mara decides now what really comes of it",
            "another idea: A goose.",
            "It moved a character of the other writer.",
        ] {
            assert!(text.contains(part), "{part}");
        }
    }

    #[test]
    fn pieces_of_one_writer_in_a_row_are_one_turn() {
        let mut book = started("One.");
        for (by, text) in [
            (By::Mate, "Two."),
            (By::Mate, "Three."),
            (By::Writer, "Four."),
        ] {
            book.add(by, text, Vec::new());
        }
        let turns = turns(&book.pieces);
        assert_eq!(turns.len(), 3);
        assert_eq!(turns[1], (Side::Answers, "Two.\n\nThree.".into()));
    }

    #[test]
    fn secrets_are_kept_from_the_writer_until_they_are_wanted() {
        let book = started("One.");
        let card = book.stage.card("Mara").unwrap();
        assert_eq!(field(card, Field::Hides, false), "Kept secret");
        assert_eq!(field(card, Field::Hides, true), "she has buried the owner");
        let shown = Card {
            is_open: true,
            ..card.clone()
        };
        assert_eq!(
            field(&shown, Field::Hides, false),
            "she has buried the owner"
        );
        assert_eq!(field(card, Field::Who, false), "the innkeeper");
    }
}
