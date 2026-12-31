use super::style::{Form, form};
use quill_book::book::{Card, Pronoun, Stage};
use quill_book::words::{acted, is_english, lines, plain, root, sentences, told};

const PLACES: [&str; 44] = [
    "at", "to", "of", "for", "with", "behind", "beside", "before", "on", "over", "under", "near",
    "past", "around", "round", "toward", "towards", "from", "by", "against", "between", "about",
    "into", "onto", "than", "like", "except", "without", "through", "across", "above", "below",
    "in", "off", "upon", "beyond", "let", "lets", "make", "makes", "both", "help", "helps", "not",
];
const LINKS: [&str; 24] = [
    "and", "but", "as", "while", "when", "then", "after", "until", "because", "if", "that", "so",
    "though", "although", "where", "once", "since", "what", "how", "why", "or", "whether", "now",
    "still",
];
const SMALL: [&str; 16] = [
    "just", "still", "then", "also", "only", "now", "once", "again", "never", "always", "almost",
    "simply", "even", "both", "all", "soon",
];
const HELPS: [&str; 26] = [
    "has", "had", "have", "will", "would", "can", "could", "must", "should", "shall", "does",
    "did", "do", "may", "might", "cannot", "can't", "couldn't", "doesn't", "didn't", "don't",
    "won't", "wouldn't", "hasn't", "hadn't", "haven't",
];
const SEES: [&str; 10] = [
    "watches", "watched", "sees", "saw", "hears", "heard", "watching", "seeing", "hearing", "lets",
];
const WHOSE: [&str; 9] = [
    "his", "her", "their", "a", "the", "an", "this", "that", "no",
];
const BEING: [&str; 7] = ["is", "was", "am", "are", "were", "isn't", "wasn't"];
const FEELINGS: [&str; 34] = [
    "afraid",
    "scared",
    "frightened",
    "angry",
    "furious",
    "happy",
    "glad",
    "sad",
    "nervous",
    "tired",
    "relieved",
    "surprised",
    "shocked",
    "curious",
    "ashamed",
    "proud",
    "jealous",
    "lonely",
    "excited",
    "confused",
    "worried",
    "terrified",
    "hungry",
    "thirsty",
    "cold",
    "sure",
    "certain",
    "ready",
    "determined",
    "calm",
    "embarrassed",
    "disappointed",
    "desperate",
    "numb",
];
const PAST: [&str; 62] = [
    "said",
    "went",
    "took",
    "stood",
    "sat",
    "felt",
    "saw",
    "heard",
    "knew",
    "thought",
    "came",
    "ran",
    "held",
    "kept",
    "left",
    "found",
    "got",
    "gave",
    "told",
    "fell",
    "began",
    "made",
    "put",
    "let",
    "swore",
    "spoke",
    "shook",
    "drew",
    "threw",
    "caught",
    "bent",
    "crept",
    "slid",
    "swung",
    "lay",
    "rose",
    "woke",
    "met",
    "bit",
    "hit",
    "cut",
    "wore",
    "broke",
    "chose",
    "drank",
    "ate",
    "drove",
    "flew",
    "forgot",
    "froze",
    "hid",
    "led",
    "lost",
    "paid",
    "read",
    "rode",
    "sang",
    "sent",
    "shut",
    "slept",
    "wept",
    "whispered",
];
pub const SAYS: [&str; 42] = [
    "sagt",
    "sagte",
    "fragt",
    "fragte",
    "s\u{ea}",
    "vra",
    "fluister",
    "antwoord",
    "says",
    "said",
    "asks",
    "asked",
    "whispers",
    "whispered",
    "answers",
    "answered",
    "replies",
    "replied",
    "shouts",
    "shouted",
    "mutters",
    "muttered",
    "murmurs",
    "murmured",
    "calls",
    "called",
    "cries",
    "cried",
    "adds",
    "added",
    "snaps",
    "snapped",
    "breathes",
    "breathed",
    "hisses",
    "hissed",
    "laughs",
    "laughed",
    "sighs",
    "sighed",
    "yells",
    "yelled",
];
pub const BODY: [&str; 28] = [
    "hand",
    "hands",
    "heart",
    "eyes",
    "eye",
    "breath",
    "fingers",
    "finger",
    "voice",
    "knees",
    "face",
    "stomach",
    "head",
    "feet",
    "foot",
    "legs",
    "arm",
    "arms",
    "lips",
    "mouth",
    "pulse",
    "mind",
    "thoughts",
    "gaze",
    "shoulders",
    "jaw",
    "throat",
    "chest",
];
const WOMEN: [&str; 14] = [
    "woman",
    "girl",
    "lady",
    "mother",
    "sister",
    "daughter",
    "queen",
    "wife",
    "aunt",
    "grandmother",
    "princess",
    "witch",
    "widow",
    "maid",
];
const MEN: [&str; 17] = [
    "man",
    "boy",
    "lord",
    "father",
    "brother",
    "son",
    "king",
    "husband",
    "uncle",
    "grandfather",
    "prince",
    "wizard",
    "monk",
    "priest",
    "soldier",
    "guard",
    "sailor",
];
const ANYONE: [&str; 17] = [
    "figure", "stranger", "captain", "voice", "somebody", "someone", "person", "child", "owner",
    "smith", "doctor", "merchant", "thief", "shadow", "creature", "servant", "driver",
];
const FAR: usize = 4;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Last {
    Own,
    Other,
    #[default]
    Nobody,
}

pub struct Mover<'a> {
    card: &'a Card,
    others: Vec<&'a Card>,
    pronoun: Pronoun,
    is_first: bool,
    is_english: bool,
    known: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Moved {
    pub line: usize,
    pub place: usize,
    pub is_sure: bool,
}

struct Token {
    word: String,
    is_after_stop: bool,
}

fn tokens(text: &str) -> Vec<Token> {
    let mut all: Vec<Token> = Vec::new();
    let mut is_after_stop = true;
    for part in text.split_whitespace() {
        let starts = part.starts_with(['"', '\u{2014}', '\u{2013}', '(', '-']);
        let is_dash = part.contains(['\u{2014}', '\u{2013}']);
        for (place, word) in plain(part).into_iter().enumerate() {
            all.push(Token {
                word,
                is_after_stop: is_after_stop && place == 0 || starts && place == 0 || is_dash,
            });
            is_after_stop = false;
        }
        is_after_stop |= part.ends_with([',', ';', ':', '.', '!', '?', '"', '\u{2026}'])
            || part.ends_with(['\u{2014}', '\u{2013}', ')', '-']);
    }
    all
}

fn telling(sentence: &str, form: Form) -> String {
    match form {
        Form::Prose => told(sentence),
        Form::Script => acted(sentence),
    }
}

pub fn is_speech(sentence: &str) -> bool {
    let is_ended = told(sentence)
        .chars()
        .all(|letter| !letter.is_alphanumeric());
    is_ended && sentence.contains(char::is_alphanumeric)
}

fn says(words: &[Token]) -> bool {
    let words = words.iter().take(3);
    words.into_iter().any(|token| is_saying(&token.word))
}

fn is_saying(word: &str) -> bool {
    SAYS.contains(&word) || SAYS.contains(&format!("{word}s").as_str())
}

fn is_adverb(word: &str) -> bool {
    SMALL.contains(&word) || word.len() > 4 && word.ends_with("ly")
}

fn is_verb(word: &str) -> bool {
    let has_end = |end: &str, least: usize| word.len() >= least && word.ends_with(end);
    let is_other = ["'s", "ss", "us", "is", "ous"]
        .iter()
        .any(|end| word.ends_with(end));
    PAST.contains(&word) || has_end("ed", 4) || has_end("s", 4) && !is_other && word != "this"
}

pub fn pronoun_in(text: &str, card: &Card) -> Pronoun {
    let mut last = false;
    let mut counts = [0_usize; 2];
    for sentence in sentences(text) {
        let words = plain(&telling(&sentence, form(text)));
        let at = card.first_at(&words);
        last |= at.is_some();
        if !last {
            continue;
        }
        for word in words.iter().skip(at.map_or(0, |at| at + 1)) {
            match word.as_str() {
                "she" | "her" | "herself" => counts[0] += 1,
                "he" | "him" | "his" | "himself" => counts[1] += 1,
                _ => {}
            }
        }
        last = at.is_some();
    }
    match counts {
        [she, he] if she > he => Pronoun::She,
        [she, he] if he > she => Pronoun::He,
        _ => Pronoun::Unknown,
    }
}

impl<'a> Mover<'a> {
    pub fn new(card: &'a Card, stage: &'a Stage, known: &str, is_first: bool) -> Self {
        let others = stage.cast.iter().filter(|other| other.name != card.name);
        let pronoun = match card.pronoun {
            Pronoun::Unknown => pronoun_in(known, card),
            known => known,
        };
        Self {
            card,
            others: others.collect(),
            pronoun,
            is_first,
            is_english: is_english(known),
            known: plain(known)
                .iter()
                .map(|word| root(word).to_owned())
                .collect(),
        }
    }

    pub fn in_language_of(mut self, text: &str) -> Self {
        self.is_english = is_english(text);
        self
    }

    fn is_known(&self, word: &str) -> bool {
        self.known.iter().any(|known| known == root(word))
    }

    fn acts(&self, words: &[Token]) -> bool {
        let words: Vec<&str> = words
            .iter()
            .take_while(|token| !token.is_after_stop)
            .map(|token| token.word.as_str())
            .filter(|word| !is_adverb(word))
            .take(FAR)
            .collect();
        match &words[..] {
            [being, rest @ ..] if BEING.contains(being) => {
                let next = rest.iter().find(|word| **word != "not");
                next.is_some_and(|next| {
                    let is_doing = next.len() > 4 && next.ends_with("ing");
                    (is_doing || FEELINGS.contains(next)) && !self.is_known(next)
                })
            }
            [help, rest @ ..] if HELPS.contains(help) => {
                let next = rest.iter().find(|word| **word != "not");
                next.is_none_or(|next| !self.is_known(next))
            }
            [verb, ..] => is_verb(verb) && !self.is_known(verb),
            [] => false,
        }
    }

    fn is_subject(words: &[Token], at: usize) -> bool {
        let Some(before) = at.checked_sub(1) else {
            return true;
        };
        let word = words[before].word.as_str();
        words[at].is_after_stop
            || LINKS.contains(&word)
            || is_adverb(word)
            || !PLACES.contains(&word) && !is_verb(word)
    }

    fn own_at(&self, words: &[Token]) -> Vec<(usize, usize)> {
        let names = self.card.names();
        let long: Vec<Vec<String>> = names.iter().map(|name| plain(name)).collect();
        let mut found: Vec<(usize, usize)> = Vec::new();
        for at in 0..words.len() {
            let is_here = |name: &&Vec<String>| {
                let part = words.get(at..at + name.len());
                part.is_some_and(|part| part.iter().zip(*name).all(|(one, two)| one.word == *two))
            };
            let Some(name) = long.iter().find(is_here) else {
                continue;
            };
            match found.last_mut() {
                Some((_, end)) if *end == at => *end = at + name.len(),
                _ => found.push((at, at + name.len())),
            }
        }
        found
    }

    fn does_with_body(&self, words: &[Token]) -> bool {
        let next = words.first().filter(|next| !next.is_after_stop);
        let next = next.map(|next| next.word.as_str());
        let is_verb = |word: &str| {
            let small: [&[&str]; 4] = [&PLACES, &LINKS, &BEING, &HELPS];
            !small.iter().any(|words| words.contains(&word)) && !self.is_known(word)
        };
        self.acts(words) || next.is_some_and(|word| !is_adverb(word) && is_verb(word))
    }

    fn speaks(&self, words: &[Token]) -> bool {
        let says = |token: &Token| is_saying(&token.word);
        let first = self.is_first.then_some("i");
        let starts = words.iter().enumerate();
        let starts = starts.filter(|(_, token)| Some(token.word.as_str()) == first);
        let own = starts.map(|(at, _)| (at, at + 1));
        self.own_at(words).into_iter().chain(own).any(|(from, to)| {
            let next = words[to..].iter().find(|token| !is_adverb(&token.word));
            let is_next = next.is_some_and(|next| !next.is_after_stop && says(next));
            let before = from.checked_sub(1).map(|before| &words[before]);
            let is_before = before.is_some_and(|before| before.is_after_stop && says(before));
            is_next && words[from].is_after_stop || is_before
        })
    }

    fn is_seen_doing(&self, words: &[Token]) -> bool {
        let own = words.iter().enumerate();
        let own = own.filter(|(_, token)| self.is_first && token.word == "me");
        let own = own.map(|(at, _)| (at, at + 1));
        self.own_at(words).into_iter().chain(own).any(|(from, to)| {
            let before = from
                .checked_sub(1)
                .map(|before| words[before].word.as_str());
            let is_seen = before.is_some_and(|before| SEES.contains(&before));
            let next = words[to..].iter().take_while(|token| !token.is_after_stop);
            let mut next = next.map(|token| token.word.as_str());
            let next = next.find(|word| !is_adverb(word));
            is_seen
                && next.is_some_and(|word| {
                    let small: [&[&str]; 3] = [&PLACES, &LINKS, &WHOSE];
                    !small.iter().any(|words| words.contains(&word)) && !self.is_known(word)
                })
        })
    }

    fn moves_body(&self, words: &[Token]) -> bool {
        let names = self.card.names();
        let is_own = |word: &str| {
            let own = word.strip_suffix("'s");
            own.is_some_and(|own| names.iter().any(|name| name == own))
        };
        words.iter().enumerate().any(|(at, token)| {
            let is_own = is_own(&token.word) || self.is_first && token.word == "my";
            let is_body = words
                .get(at + 1)
                .is_some_and(|next| BODY.contains(&next.word.as_str()));
            is_own
                && is_body
                && Self::is_subject(words, at)
                && self.does_with_body(&words[at + 2..])
        })
    }

    fn is_named_subject(&self, words: &[Token]) -> bool {
        self.own_at(words).into_iter().any(|(from, to)| {
            let is_speaking = from > 0 && {
                let before = &words[from - 1];
                SAYS.contains(&before.word.as_str())
                    && before.is_after_stop
                    && words.get(to).is_none_or(|next| next.is_after_stop)
            };
            let acts = if self.is_english {
                self.acts(&words[to..])
            } else {
                from == 0 && words.get(to).is_some_and(|next| !next.is_after_stop)
            };
            is_speaking || Self::is_subject(words, from) && acts
        })
    }

    fn is_first_subject(&self, words: &[Token]) -> bool {
        const FIRST: [&str; 5] = ["i", "i'm", "i've", "i'll", "i'd"];
        self.is_first
            && words.iter().enumerate().any(|(at, token)| {
                let next = words[at + 1..].iter().map(|token| token.word.as_str());
                let next = next.filter(|word| !is_adverb(word));
                let mut next = next.skip_while(|word| {
                    BEING.contains(word) || HELPS.contains(word) || *word == "not"
                });
                FIRST.contains(&token.word.as_str())
                    && next.next().is_some_and(|next| !self.is_known(next))
            })
    }

    fn is_other(&self, sentence: &str) -> bool {
        let words = plain(sentence);
        let nouns: &[&str] = match self.pronoun {
            Pronoun::She => &WOMEN,
            Pronoun::He => &MEN,
            _ => &[],
        };
        let is_noun = |word: &String| {
            let word = word.as_str();
            nouns.contains(&word) || ANYONE.contains(&word)
        };
        let is_like =
            |card: &&&Card| card.pronoun == self.pronoun || card.pronoun == Pronoun::Unknown;
        let mut others = self.others.iter().filter(is_like);
        words.iter().any(is_noun) || others.any(|card| card.is_named(&words))
    }

    fn follow(&self, last: Last, sentence: &str) -> Last {
        let words = tokens(sentence);
        if self.is_other(sentence) {
            Last::Other
        } else if !self.own_at(&words).is_empty() {
            Last::Own
        } else {
            last
        }
    }

    fn is_pronoun_subject(&self, words: &[Token], last: Last) -> bool {
        let is_own = match self.pronoun {
            Pronoun::She => |word: &str| word == "she",
            Pronoun::He => |word: &str| word == "he",
            _ => return false,
        };
        last == Last::Own
            && words.first().is_some_and(|first| is_own(&first.word))
            && self.acts(&words[1..])
    }

    fn is_own_line(&self, line: &[String], form: Form) -> bool {
        let start = line.first().filter(|_| form == Form::Script);
        let name = start.and_then(|start| start.split_once(':'));
        name.is_some_and(|(name, _)| {
            let name = plain(name);
            name.len() <= 3 && self.card.is_named(&name)
        })
    }

    pub fn moved(&self, before: &str, text: &str) -> Vec<Moved> {
        let mut last = Last::Nobody;
        for sentence in sentences(before) {
            last = self.follow(last, &telling(&sentence, form(before)));
        }
        let mut found = Vec::new();
        let form = form(text);
        for (line, parts) in lines(text).iter().enumerate() {
            let is_own = self.is_own_line(parts, form);
            for (place, whole) in parts.iter().enumerate() {
                let sentence = telling(whole, form);
                let words = tokens(&sentence);
                let has_speech = whole.len() > sentence.len() && form == Form::Prose
                    || place > 0 && is_speech(&parts[place - 1]);
                let is_sure = is_own
                    || has_speech && self.speaks(&words)
                    || self.is_named_subject(&words)
                    || self.is_first_subject(&words)
                    || self.moves_body(&words)
                    || self.is_english && self.is_seen_doing(&words);
                if is_sure || self.is_pronoun_subject(&words, last) {
                    let is_said = place > 0 && is_speech(&parts[place - 1]) && says(&words);
                    let from = place - usize::from(is_said);
                    found.extend((from..=place).map(|place| Moved {
                        line,
                        place,
                        is_sure,
                    }));
                }
                last = self.follow(last, &sentence);
            }
        }
        found
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use quill_book::samples::book;

    const BEFORE: &str = "Jem opens the door and she finds something inside.";

    fn moved(text: &str) -> Vec<Moved> {
        let stage = book().stage;
        let card = stage.card("Jem").unwrap();
        Mover::new(card, &stage, BEFORE, false).moved(BEFORE, text)
    }

    #[test]
    fn a_character_of_the_writer_is_not_moved() {
        for text in [
            "Jem steps back.",
            "The lamp goes out and Jem screams.",
            "\"No,\" says Jem.",
            "Slowly, Jem reaches for the knife.",
            "Mara laughs. Jem is afraid.",
            "Jem can feel the cold.",
            "Jem's heart beats faster.",
            "She turns around and runs.",
            "Jem quickly closes the lid.",
            "It is a cat. When it hisses, Jem jumps.",
            "Jem is standing in the dark now.",
            "\"Go. Now!\" Jem steps back.",
            "\"I carry letters,\" Jem says, her voice low. \"All of them.\"",
            "\"Tea,\" Jem quietly says.",
            "Jem's fingers tighten around the cup.",
            "Mara watches Jem sit down.",
        ] {
            assert_eq!(moved(text).len(), 1, "{text}");
        }
    }

    #[test]
    fn words_that_are_said_for_the_writers_character_are_found_with_them() {
        let found = moved("The cat hisses. \"What is it?\" Jem asks. It waits.");
        let places: Vec<usize> = found.iter().map(|moved| moved.place).collect();
        assert_eq!(places, [1, 2]);
        assert_eq!(moved("A.\nIt rains. Jem runs.")[0].line, 1);
    }

    #[test]
    fn others_may_look_at_touch_and_speak_to_her() {
        for text in [
            "A goose sits in the box and looks at Jem.",
            "Mara takes Jem's hand. She does not let go.",
            "\"Jem steps on everything,\" says Tobin.",
            "Behind Jem stands a man with a lamp.",
            "Jem finds a glass eye, and it blinks.",
            "As Jem opens the door, the hinge screams.",
            "Mara laughs. She points at the stairs.",
            "Before Jem can answer, Tobin falls off his chair.",
            "Jem is not alone.",
            "Tobin gives Jem a cup.",
            "An old woman sits inside. She smiles.",
            "Jem is pulled back by the collar.",
        ] {
            assert_eq!(moved(text), [], "{text}");
        }
    }

    #[test]
    fn a_story_in_the_first_person_is_not_told_for_the_writer() {
        let stage = book().stage;
        let card = stage.card("Jem").unwrap();
        let before = "I push the door open and hold my breath.";
        let mover = Mover::new(card, &stage, before, true);
        let count = |text: &str| mover.moved(before, text).len();
        assert_eq!(count("I scream."), 1);
        assert_eq!(count("The man looks up. \"I know you,\" he says to me."), 0);
        assert_eq!(count("My hand shakes."), 1);
        assert_eq!(count("As I push the door further, something falls."), 0);
        assert_eq!(count("I am afraid."), 1);
        assert_eq!(count("He takes my hand."), 0);
        assert_eq!(count("She watches me cross the room."), 1);
        assert_eq!(
            count("She watches me closely. She hears me from the stairs."),
            0
        );
        assert_eq!(count("She watches me, her hand on the lamp."), 0);
    }

    #[test]
    fn words_are_never_said_for_her_even_when_she_has_said_something() {
        let stage = book().stage;
        let card = stage.card("Jem").unwrap();
        let before = "\"You have not asked what I carry,\" I say. \"Most people do.\"";
        let mover = Mover::new(card, &stage, before, true);
        let count = |text: &str| mover.moved(before, text).len();
        assert_eq!(count("\"I carry letters,\" Jem says, her voice low."), 1);
        assert_eq!(count("Mara nods. \"Letters,\" I say."), 1);
        assert_eq!(count("\"Letters.\" I say it twice."), 2);
        assert_eq!(count("Mara nods at what Jem says."), 0);
        assert_eq!(count("\"Letters,\" says Mara to Jem."), 0);
    }

    #[test]
    fn a_script_has_no_line_of_the_writers_character() {
        let found = moved("Mara: *looks up* You again.\nJem: *sits down* Me.");
        assert_eq!(found[0].line, 1);
        assert_eq!(moved("Mara: *looks at Jem* You again."), []);
        assert_eq!(moved("Mara: *waits until Jem sits* Tea?").len(), 1);
    }

    #[test]
    fn other_languages_are_checked_at_the_start_of_a_sentence() {
        let stage = book().stage;
        let card = stage.card("Jem").unwrap();
        let before = "Jem maak die deur oop en sy kry iets wat daar binne op die vloer lê.";
        let mover = Mover::new(card, &stage, before, false);
        assert_eq!(mover.moved(before, "Jem skrik. Dit is ’n gans.").len(), 1);
        assert_eq!(mover.moved(before, "’n Gans kyk vir Jem.").len(), 0);
    }

    #[test]
    fn the_pronoun_is_read_from_the_text() {
        let card = book().stage.cast[0].clone();
        assert_eq!(pronoun_in(BEFORE, &card), Pronoun::She);
        assert_eq!(pronoun_in("Jem takes his hat.", &card), Pronoun::He);
        assert_eq!(pronoun_in("Jem waits. It rains.", &card), Pronoun::Unknown);
    }
}
