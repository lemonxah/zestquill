use super::plainly::{Word, words};

const BLUE: u16 = 1;
const GREEN: u16 = 2;
const BROWN: u16 = 4;
const GREY: u16 = 8;
const BLACK: u16 = 16;
const BLOND: u16 = 32;
const RED: u16 = 64;
const WHITE: u16 = 128;
const VIOLET: u16 = 256;
const COLOURS: [(&str, u16); 40] = [
    ("blue", BLUE),
    ("azure", BLUE),
    ("sapphire", BLUE),
    ("cobalt", BLUE),
    ("green", GREEN),
    ("emerald", GREEN),
    ("jade", GREEN),
    ("brown", BROWN),
    ("chestnut", BROWN | RED),
    ("hazel", BROWN | GREEN),
    ("amber", BROWN | BLOND),
    ("chocolate", BROWN),
    ("brunette", BROWN),
    ("umber", BROWN),
    ("grey", GREY),
    ("gray", GREY),
    ("greying", GREY | WHITE | BROWN | BLACK | BLOND | RED),
    ("graying", GREY | WHITE | BROWN | BLACK | BLOND | RED),
    ("silver", GREY | WHITE),
    ("silvery", GREY | WHITE),
    ("steel", GREY | BLUE),
    ("black", BLACK),
    ("raven", BLACK),
    ("ebony", BLACK),
    ("jet", BLACK),
    ("dark", BROWN | BLACK),
    ("blond", BLOND),
    ("blonde", BLOND),
    ("golden", BLOND),
    ("flaxen", BLOND),
    ("yellow", BLOND),
    ("honey", BLOND | BROWN),
    ("red", RED),
    ("ginger", RED),
    ("auburn", RED | BROWN),
    ("copper", RED),
    ("coppery", RED),
    ("white", WHITE | GREY),
    ("snowy", WHITE | GREY),
    ("violet", VIOLET),
];
const LINKS: [&str; 14] = [
    "is", "are", "was", "were", "had", "a", "very", "deep", "bright", "light", "pale", "of", "the",
    "still",
];
const STOPS: [&str; 16] = [
    "her", "his", "the", "their", "my", "your", "a", "an", "with", "in", "of", "on", "to", "from",
    "over", "under",
];
const BEFORE: usize = 5;
const AFTER: usize = 5;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    Eyes,
    Hair,
}

impl Part {
    pub const ALL: [Self; 2] = [Self::Eyes, Self::Hair];

    pub fn name(self) -> &'static str {
        match self {
            Self::Eyes => "eyes",
            Self::Hair => "hair",
        }
    }

    pub fn is(self, word: &str) -> bool {
        match self {
            Self::Eyes => ["eyes", "eyed"].contains(&word),
            Self::Hair => [
                "hair", "haired", "braid", "braids", "curls", "locks", "plait", "ponytail",
            ]
            .contains(&word),
        }
    }

    fn seen(self, colour: u16) -> u16 {
        match self {
            Self::Hair => colour,
            Self::Eyes if colour == WHITE | GREY => 0,
            Self::Eyes => colour & !RED,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shade {
    pub colour: u16,
    pub from: usize,
    pub until: usize,
}

fn colour(word: &str) -> u16 {
    let known = COLOURS.iter().find(|(name, _)| *name == word);
    known.map_or(0, |(_, colour)| *colour)
}

fn is_cut(text: &str, one: &Word, two: &Word) -> bool {
    let between = text.get(one.at.end..two.at.start).unwrap_or_default();
    between.contains([',', ';', '.', ':', '(', ')', '!', '?', '\u{2014}', '\n'])
}

pub fn shade(text: &str, words: &[Word], place: usize, part: Part) -> Shade {
    let is_other = |word: &str| Part::ALL.iter().any(|own| own.is(word));
    let mut found = Shade {
        colour: 0,
        from: place,
        until: place + 1,
    };
    for at in (place.saturating_sub(BEFORE)..place).rev() {
        let word = words[at].text.as_str();
        let is_joined = at + 1 < place && at > 0 && colour(&words[at - 1].text) > 0;
        let is_stop = STOPS.contains(&word) || word == "and" && !is_joined;
        if is_cut(text, &words[at], &words[at + 1]) || is_other(word) || is_stop {
            break;
        }
        if colour(word) > 0 {
            found.colour |= colour(word);
            found.from = at;
        }
    }
    if found.colour > 0 {
        return checked(found, part);
    }
    for at in place + 1..words.len().min(place + 1 + AFTER) {
        let word = words[at].text.as_str();
        let is_stop = [";", ".", "!", "?", "\n"];
        let between = text.get(words[at - 1].at.end..words[at].at.start);
        let is_end = is_stop
            .iter()
            .any(|end| between.unwrap_or_default().contains(end));
        if is_end || is_other(word) {
            break;
        }
        if colour(word) > 0 {
            found.colour |= colour(word);
            found.until = at + 1;
        } else if !LINKS.contains(&word) && word != "and" {
            break;
        }
    }
    checked(found, part)
}

fn checked(found: Shade, part: Part) -> Shade {
    Shade {
        colour: part.seen(found.colour),
        ..found
    }
}

pub fn known(text: &str, part: Part) -> u16 {
    let words = words(text);
    let own = words.iter().enumerate();
    let own = own.filter(|(_, word)| part.is(&word.text));
    own.map(|(place, _)| shade(text, &words, place, part).colour)
        .fold(0, |all, own| all | own)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colours_of_eyes_and_hair_are_told_apart() {
        for (text, eyes, hair) in [
            ("Tall, grey braid, ink on the left hand.", 0, GREY),
            ("Green eyes, black hair to the shoulders", GREEN, BLACK),
            ("eyes: green, hair black", GREEN, BLACK),
            ("Eyes green and hair black", GREEN, BLACK),
            ("Her hair is long and red", 0, 0),
            ("Her hair was red, her eyes were deep blue.", BLUE, RED),
            ("a grey-eyed man with a red nose", GREY, 0),
            ("dark hair and grey-blue eyes", GREY | BLUE, BROWN | BLACK),
            ("Her eyes were red from the smoke.", 0, 0),
            ("The green coat hides her hair.", 0, 0),
            ("A black eye. Blue coat.", 0, 0),
            ("A green door and long hair", 0, 0),
            ("black and white hair", 0, BLACK | WHITE | GREY),
        ] {
            assert_eq!(
                (known(text, Part::Eyes), known(text, Part::Hair)),
                (eyes, hair),
                "{text}"
            );
        }
    }
}
