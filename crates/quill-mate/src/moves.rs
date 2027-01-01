use super::said::is_called;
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
const TIED: [&str; 4] = ["it", "this", "that", "they"];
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
pub const PAST: [&str; 62] = [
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
pub const SAYS: [&str; 62] = [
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
    "agrees",
    "agreed",
    "responds",
    "responded",
    "continues",
    "continued",
    "explains",
    "explained",
    "insists",
    "insisted",
    "warns",
    "warned",
    "admits",
    "admitted",
    "repeats",
    "repeated",
    "demands",
    "demanded",
    "promises",
    "promised",
];
pub const BODY: [&str; 36] = [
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
    "grip",
    "knuckles",
    "brow",
    "brows",
    "cheeks",
    "palms",
    "lip",
    "shoulder",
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
const PARTS: [&str; 24] = [
    "with", "who", "whose", "which", "that", "from", "of", "in", "at", "on", "and", "for", "to",
    "by", "without", "under", "near", "behind", "is", "was", "has", "had", "hiding", "known",
];
const STARTS: [&str; 3] = ["a", "an", "the"];
const FAR: usize = 4;
const CHUNK: usize = 5;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Last {
    Own,
    Other,
    #[default]
    Nobody,
}

pub struct Mover<'a> {
    card: &'a Card,
    nouns: Vec<String>,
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
    pub is_said: bool,
}

pub struct Token {
    pub word: String,
    pub is_after_stop: bool,
}

pub fn tokens(text: &str) -> Vec<Token> {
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

pub fn is_adverb(word: &str) -> bool {
    SMALL.contains(&word) || word.len() > 4 && word.ends_with("ly")
}

pub fn is_verb(word: &str) -> bool {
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

fn nouns(who: &str) -> Vec<String> {
    let chunks = who.split([',', ';', '.', ':', '(', '\u{2014}', '\u{2013}']);
    let noun = |chunk: &str| {
        let words = plain(chunk);
        let (start, rest) = words.split_first()?;
        let own = rest
            .iter()
            .take_while(|word| !PARTS.contains(&word.as_str()));
        let own: Vec<&String> = own.take(CHUNK).collect();
        let last = own.last().filter(|_| own.len() < CHUNK)?;
        let is_noun = STARTS.contains(&start.as_str()) && last.len() > 3;
        is_noun.then(|| (*last).clone())
    };
    chunks.filter_map(noun).collect()
}

fn named_at(names: &[Vec<String>], words: &[Token]) -> Vec<(usize, usize)> {
    let mut found: Vec<(usize, usize)> = Vec::new();
    for at in 0..words.len() {
        let is_here = |name: &&Vec<String>| {
            let part = words.get(at..at + name.len());
            part.is_some_and(|part| part.iter().zip(*name).all(|(one, two)| one.word == *two))
        };
        let Some(name) = names.iter().find(is_here) else {
            continue;
        };
        match found.last_mut() {
            Some((_, end)) if *end == at => *end = at + name.len(),
            _ => found.push((at, at + name.len())),
        }
    }
    found
}

fn long_names(card: &Card) -> Vec<Vec<String>> {
    card.names().iter().map(|name| plain(name)).collect()
}

impl<'a> Mover<'a> {
    pub fn new(card: &'a Card, stage: &'a Stage, known: &str, is_first: bool) -> Self {
        let others = stage.cast.iter().filter(|other| other.name != card.name);
        let others: Vec<&Card> = others.collect();
        let is_free = |noun: &String| {
            let is_in = |text: &str| plain(text).contains(noun);
            !others
                .iter()
                .any(|other| is_in(&other.who) || is_in(&other.name))
        };
        let nouns = nouns(&card.who).into_iter().filter(is_free).collect();
        let pronoun = match card.pronoun {
            Pronoun::Unknown => pronoun_in(known, card),
            known => known,
        };
        Self {
            card,
            nouns,
            others,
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
        let nouns = self.nouns.iter();
        let nouns = nouns.map(|noun| vec!["the".to_owned(), noun.clone()]);
        let names: Vec<Vec<String>> = long_names(self.card).into_iter().chain(nouns).collect();
        named_at(&names, words)
    }

    fn is_by_other(&self, words: &[Token]) -> bool {
        let is_pronoun = |token: &Token| {
            let word = token.word.as_str();
            match self.pronoun {
                Pronoun::She => word == "he",
                Pronoun::He => word == "she",
                _ => false,
            }
        };
        let names = self.others.iter().map(|card| long_names(card));
        let names: Vec<Vec<String>> = names.flatten().collect();
        let is_acting = |(from, to): &(usize, usize)| {
            let next = words[*to..].iter().find(|token| !is_adverb(&token.word));
            let acts = next.is_some_and(|next| !next.is_after_stop && is_verb(&next.word));
            let before = from.checked_sub(1).map(|before| &words[before]);
            before.is_some_and(|before| is_saying(&before.word))
                || Self::is_subject(words, *from) && acts
        };
        words.first().is_some_and(is_pronoun) || named_at(&names, words).iter().any(is_acting)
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
        let is_own = |word: &str| {
            let own = word.strip_suffix("'s");
            own.is_some_and(|own| self.is_called(own))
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

    fn acts_after_aside(&self, words: &[Token]) -> bool {
        let Some((first, rest)) = words.split_first() else {
            return false;
        };
        let word = first.word.as_str();
        let is_aside = WHOSE.contains(&word) || word.len() > 4 && word.ends_with("ing");
        let next = rest.iter().find(|token| token.is_after_stop);
        first.is_after_stop
            && is_aside
            && next.is_some_and(|next| is_verb(&next.word) && !self.is_known(&next.word))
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
                self.acts(&words[to..]) || self.acts_after_aside(&words[to..])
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
            let is_own = self.nouns.contains(word);
            let word = word.as_str();
            !is_own && (nouns.contains(&word) || ANYONE.contains(&word))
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
            && !self.has_hers(words)
            && self.own_at(words).is_empty()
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

    fn is_spoken_to(&self, parts: &[String], form: Form) -> bool {
        let named = |text: &str| self.own_at(&tokens(text)).len();
        let mut parts = parts.iter();
        form == Form::Prose && parts.any(|whole| named(whole) > named(&telling(whole, form)))
    }

    fn has_hers(&self, words: &[Token]) -> bool {
        words.iter().any(|token| {
            let own = token.word.strip_suffix("'s");
            own.is_some_and(|own| self.is_called(own))
        })
    }

    fn is_called(&self, word: &str) -> bool {
        self.nouns.iter().any(|noun| noun == word)
            || self.card.names().iter().any(|name| name == word)
    }

    fn is_about_hers(&self, words: &[Token]) -> bool {
        let others = self.others.iter().map(|card| long_names(card));
        let others: Vec<Vec<String>> = others.flatten().collect();
        let first = words.first().map(|token| token.word.as_str());
        self.has_hers(words)
            && !matches!(first, Some("she" | "he" | "they"))
            && named_at(&others, words).is_empty()
    }

    fn said_beside(&self, parts: &[String], own: &[Option<bool>]) -> Vec<(usize, bool)> {
        let who = |place: usize| {
            if own[place].is_some() {
                return Last::Own;
            }
            let words = tokens(&told(&parts[place]));
            if self.is_by_other(&words) {
                Last::Other
            } else if self.is_about_hers(&words) {
                Last::Own
            } else {
                Last::Nobody
            }
        };
        let who: Vec<Last> = (0..parts.len()).map(who).collect();
        let is_open = |place: &usize| own[*place].is_none() && is_speech(&parts[*place]);
        let speech = (0..parts.len()).filter(is_open);
        let found = speech.filter_map(|place| {
            let before = who[..place].iter().rposition(|own| *own != Last::Nobody);
            let after = || who[place..].iter().position(|own| *own != Last::Nobody);
            let near = before.or_else(|| after().map(|more| place + more))?;
            let is_sure = before.is_some() && own[near] == Some(true);
            (who[near] == Last::Own).then_some((place, is_sure))
        });
        found.collect()
    }

    fn starts_with_hers(&self, words: &[Token]) -> bool {
        let first = words.first().map(|token| token.word.as_str());
        match self.pronoun {
            Pronoun::She => first == Some("she"),
            Pronoun::He => first == Some("he"),
            _ => false,
        }
    }

    fn is_answering(&self, before: &[String], parts: &[String]) -> bool {
        let is_asked = self.is_spoken_to(before, Form::Prose);
        let starts = parts.first().map(|first| tokens(&told(first)));
        let is_hers = starts.is_some_and(|words| self.starts_with_hers(&words));
        let all = [before.join(" "), parts.join(" ")].join(" ");
        let words = plain(&all);
        let is_like = |card: &&Card| card.pronoun == self.pronoun && card.is_named(&words);
        let others: Vec<&Card> = self.others.iter().copied().filter(is_like).collect();
        let is_said_to = |card: &&Card| {
            let mut said = parts.iter().filter(|whole| told(whole) != **whole);
            said.any(|whole| is_called(card, whole))
        };
        is_asked && is_hers && !others.is_empty() && others.iter().all(is_said_to)
    }

    fn is_told_alone(&self, first: &[Token], parts: &[String]) -> bool {
        let start = self.own_at(first).into_iter().find(|(from, _)| *from == 0);
        let next = start.and_then(|(_, to)| first.get(to));
        let is_subject = next.is_some_and(|next| !next.is_after_stop && is_verb(&next.word));
        let mut others = parts.iter().skip(1).map(|whole| tokens(&told(whole)));
        is_subject && !others.any(|words| self.is_by_other(&words))
    }

    fn goes_on(&self, parts: &[String], own: &mut [Option<bool>]) {
        let is_led = |first: &String| {
            let words = tokens(&told(first));
            let is_hers = self.is_named_subject(&words) || self.starts_with_hers(&words);
            own[0] == Some(true) && is_hers || self.is_told_alone(&words, parts)
        };
        let starts = parts.first().is_some_and(is_led);
        for (place, whole) in parts.iter().enumerate().skip(1).take_while(|_| starts) {
            let sentence = told(whole);
            let words = tokens(&sentence);
            let is_called = self.own_at(&tokens(whole)).len() > self.own_at(&words).len();
            if is_called || self.is_by_other(&words) {
                return;
            }
            let first: Vec<&str> = words
                .iter()
                .take(2)
                .map(|token| token.word.as_str())
                .collect();
            let is_tied =
                matches!(first[..], [one, two] if TIED.contains(&one) && BEING.contains(&two));
            if self.starts_with_hers(&words) || is_speech(whole) || is_tied {
                own[place] = Some(true);
            }
        }
    }

    fn is_a_talk_of_two(&self, before: &str, lines: &[Vec<String>]) -> bool {
        let texts = lines.iter().flatten().map(|whole| told(whole));
        let text = texts.chain([told(before)]).collect::<Vec<_>>().join(" ");
        let words = plain(&text);
        let is_stranger = |word: &String| {
            let is_known = self.nouns.contains(word);
            let word = word.as_str();
            let known: [&[&str]; 3] = [&WOMEN, &MEN, &ANYONE];
            !is_known && word != "voice" && known.iter().any(|nouns| nouns.contains(&word))
        };
        let others = self.others.iter().filter(|card| card.is_named(&words));
        others.count() == 1 && !words.iter().any(is_stranger)
    }

    fn said_between(
        &self,
        before: &str,
        lines: &[Vec<String>],
        own: &[Vec<Option<bool>>],
    ) -> Vec<usize> {
        let full: Vec<usize> = (0..lines.len())
            .filter(|line| !lines[*line].is_empty())
            .collect();
        let has_speech = |line: usize| lines[line].iter().any(|whole| told(whole) != **whole);
        let is_bare = |line: usize| lines[line].iter().all(|whole| is_speech(whole));
        let is_hers = |line: usize| own[line].iter().any(Option::is_some);
        let mut found: Vec<usize> = Vec::new();
        for near in full.windows(3) {
            let [last, line, next] = *near else {
                continue;
            };
            let is_answered = has_speech(next) && !is_bare(next) && !is_hers(next);
            let is_after_hers = is_hers(last) || found.last() == Some(&last);
            let is_open = is_bare(line) && !is_hers(line) && !is_after_hers;
            if is_open
                && is_answered
                && !self.is_spoken_to(&lines[line], Form::Prose)
                && self.is_a_talk_of_two(before, &lines[..=next])
            {
                found.push(line);
            }
        }
        found
    }

    pub fn moved(&self, before: &str, text: &str) -> Vec<Moved> {
        let mut last = Last::Nobody;
        for sentence in sentences(before) {
            last = self.follow(last, &telling(&sentence, form(before)));
        }
        let form = form(text);
        let lines = lines(text);
        let mut all = Vec::with_capacity(lines.len());
        let mut above: &[String] = &[];
        for parts in &lines {
            let is_own = self.is_own_line(parts, form);
            let is_spoken_to = self.is_spoken_to(parts, form);
            let mut own: Vec<Option<bool>> = vec![None; parts.len()];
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
                if is_sure || !is_spoken_to && self.is_pronoun_subject(&words, last) {
                    let is_said = place > 0 && is_speech(&parts[place - 1]) && says(&words);
                    let from = place - usize::from(is_said);
                    own[from..=place].fill(Some(is_sure));
                }
                last = self.follow(last, &sentence);
            }
            if form == Form::Prose && !is_spoken_to {
                for (place, is_sure) in self.said_beside(parts, &own) {
                    own[place] = Some(is_sure);
                }
            }
            if form == Form::Prose && self.is_english {
                if self.is_answering(above, parts) {
                    own[0] = Some(true);
                }
                self.goes_on(parts, &mut own);
            }
            if !parts.is_empty() {
                above = parts;
            }
            all.push(own);
        }
        if form == Form::Prose {
            for line in self.said_between(before, &lines, &all) {
                all[line].fill(Some(true));
            }
        }
        let mut found = Vec::new();
        for (line, (parts, own)) in lines.iter().zip(all).enumerate() {
            let is_own = self.is_own_line(parts, form);
            let moved = own.into_iter().enumerate();
            found.extend(moved.filter_map(|(place, is_sure)| {
                let whole = &parts[place];
                let is_said = match form {
                    Form::Prose => telling(whole, form).len() < whole.len(),
                    Form::Script => is_own,
                };
                is_sure.map(|is_sure| Moved {
                    line,
                    place,
                    is_sure,
                    is_said,
                })
            }));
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
            "\"Tea,\" Jem quietly says.",
            "Jem's fingers tighten around the cup.",
            "Mara watches Jem sit down.",
        ] {
            assert_eq!(moved(text).len(), 1, "{text}");
        }
    }

    #[test]
    fn a_paragraph_that_begins_with_her_stays_hers() {
        let sure = |text: &str| -> Vec<usize> {
            let found = moved(text).into_iter().filter(|own| own.is_sure);
            found.map(|own| own.place).collect()
        };
        for (text, wanted) in [
            (
                "Jem hesitated. \"I have to go.\" She sighed, taking the cloth from Mara. \"But not now.\" She pulled out a box. It was small.",
                vec![0, 1, 2, 3, 4, 5],
            ),
            (
                "Jem glanced at the book. \"I can't promise it,\" she said. She turned, then asked, \"Why me?\"",
                vec![0, 1, 2],
            ),
            (
                "Jem, her expression serious, nodded. \"Of course,\" she said.",
                vec![0, 1],
            ),
            (
                "Jem steps back. Mara laughs. \"Stay here.\" She points at the bench.",
                vec![0],
            ),
            (
                "Jem opens the door. \"I have one coin.\" She points at the bag. \"It is yours.\"",
                vec![1, 2, 3],
            ),
            (
                "Jem opens the door. \"Come in,\" says Mara. She points at the bench.",
                vec![],
            ),
            (
                "Jem steps back. \"Stay here, Jem.\" She points at the bench.",
                vec![0],
            ),
        ] {
            assert_eq!(sure(text), wanted, "{text}");
        }
        assert!(moved("Mara turned to Jem, her eyes wide, nodded and left.").is_empty());
        let asked = "Mara pulls the sack shut. \"Jem, do you know the low path?\"";
        let many = |answer: &str| {
            let text = format!("{asked}\n\n{answer}");
            let found = moved(&text).into_iter().filter(|own| own.is_sure);
            found.filter(|own| own.line == 2).count()
        };
        assert_eq!(many("She nods. \"I take it every week, Mara.\""), 2);
        assert_eq!(many("She waits. \"Well?\""), 0);
        assert_eq!(many("Tobin nods. \"She does, Mara.\""), 0);
    }

    #[test]
    fn words_that_are_said_for_the_writers_character_are_found_with_them() {
        let found = moved("The cat hisses. \"What is it?\" Jem asks. It waits.");
        let places: Vec<usize> = found.iter().map(|moved| moved.place).collect();
        assert_eq!(places, [1, 2]);
        assert_eq!(moved("A.\nIt rains. Jem runs.")[0].line, 1);
    }

    #[test]
    fn what_is_said_beside_her_act_is_said_by_her() {
        let found = |text: &str| -> Vec<(usize, bool, bool)> {
            let moved = moved(text).into_iter();
            moved
                .map(|own| (own.place, own.is_sure, own.is_said))
                .collect()
        };
        assert_eq!(
            found("Jem nods slowly. \"You seem nervous.\""),
            [(0, true, false), (1, true, true)]
        );
        assert_eq!(
            found("\"We go,\" Jem says, already at the door. It rains. \"You stay here.\""),
            [(0, true, true), (2, true, true)]
        );
        assert_eq!(
            found("\"Go. Now!\" Jem steps back."),
            [(0, false, true), (1, true, false)]
        );
        assert_eq!(
            found("Mara laughs. \"Tea?\" Jem steps back."),
            [(2, true, false)]
        );
        assert_eq!(
            found("Jem steps back. Mara laughs. \"Tea?\""),
            [(0, true, false)]
        );
        assert_eq!(
            found("\"I carry letters,\" Jem says, her voice low. \"All of them.\""),
            [(0, true, true), (1, true, true)]
        );
        assert_eq!(
            found("The lamp in Jem's hand flickers. \"I do my job.\""),
            [(1, false, true)]
        );
        assert_eq!(found("She looks at Jem's boots. \"Tea?\""), []);
        assert_eq!(found("Mara waits. \"Tea?\""), []);
        assert_eq!(found("\"Jem,\" she says. \"Tea?\""), []);
    }

    #[test]
    fn a_line_between_two_of_the_other_is_hers() {
        const NONE: [usize; 0] = [];
        let lines = |text: &str| -> Vec<usize> {
            let moved = moved(text).into_iter();
            moved
                .filter(|own| own.is_sure && own.is_said)
                .map(|own| own.line)
                .collect()
        };
        let talk = "Mara wipes the table. \"Out,\" she says.\n\n\"Out where?\"\n\n\"Not here.\" Mara looks at the door.";
        assert_eq!(lines(talk), [2]);
        assert_eq!(lines(&talk.replace("Out where?", "Jem, sit down.")), NONE);
        assert_eq!(
            lines(&talk.replace("the table", "the table with Tobin")),
            NONE
        );
        assert_eq!(
            lines(&talk.replace("the table", "the table of a guard")),
            NONE
        );
        assert_eq!(
            lines("\"Out.\"\n\nMara wipes the table. \"Not here.\""),
            NONE
        );
        assert_eq!(lines("Mara waits. \"Out.\"\n\n\"Out where?\""), NONE);
    }

    #[test]
    fn a_word_of_her_card_is_a_name_of_her() {
        let mut stage = book().stage;
        stage.cast[0].who = "A courier with a broken lantern, the only daughter".into();
        stage.cast[1].who = "The miller, keeps the ferry".into();
        let card = stage.card("Jem").unwrap();
        let mover = Mover::new(card, &stage, BEFORE, false);
        assert_eq!(mover.nouns, ["courier", "daughter"]);
        let count = |text: &str| mover.moved(BEFORE, text).len();
        assert_eq!(count("\"The miller?\" the courier asks."), 2);
        assert_eq!(count("The courier hesitates, then complies."), 1);
        assert_eq!(count("The courier's voice sharpens."), 1);
        assert_eq!(count("Mara looks at the courier with weary eyes."), 0);
        assert_eq!(count("Mara sees that the courier is soaked through."), 0);
        stage.cast[1].who = "A courier too".into();
        let card = stage.card("Jem").unwrap();
        let mover = Mover::new(card, &stage, BEFORE, false);
        assert_eq!(mover.nouns, ["daughter"]);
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
