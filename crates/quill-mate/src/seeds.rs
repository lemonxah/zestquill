use quill_book::book::Tone;
use quill_book::chance::Chance;

pub struct Speech {
    pub how: &'static str,
    pub like: &'static str,
    pitch: i8,
    pace: i8,
}

pub struct Nudge {
    pub text: &'static str,
    pub needs: usize,
}

const fn speech(how: &'static str, like: &'static str, pitch: i8, pace: i8) -> Speech {
    Speech {
        how,
        like,
        pitch,
        pace,
    }
}

const fn nudge(text: &'static str, needs: usize) -> Nudge {
    Nudge { text, needs }
}

impl Speech {
    pub fn tone(&self) -> Tone {
        Tone {
            pitch: self.pitch,
            pace: self.pace,
        }
    }
}

pub const SPEECHES: [Speech; 24] = [
    speech(
        "very short sentences, never explains",
        "No. Not today.",
        -4,
        -2,
    ),
    speech(
        "polite and exact, even in anger",
        "I would ask you to put that down. Now, if it suits you.",
        -1,
        -1,
    ),
    speech(
        "talks fast and starts over in the middle",
        "It was, no, wait, first there was the dog.",
        3,
        3,
    ),
    speech(
        "dry, says the worst things calmly",
        "The bridge is gone. We will be early, then.",
        -2,
        -1,
    ),
    speech(
        "long sentences that wander off and come back",
        "My uncle had such a key, a terrible man, and it opened nothing either.",
        0,
        0,
    ),
    speech(
        "answers with a question",
        "And who told you that I sleep?",
        1,
        0,
    ),
    speech(
        "warm and motherly, but does not give way",
        "Sit down first. Then you can shout at me.",
        1,
        -1,
    ),
    speech(
        "rough, swears at things but not at people",
        "Damn this lock, damn this rain. Not you. Come in.",
        -5,
        0,
    ),
    speech(
        "quiet, people have to lean in",
        "I saw it. I only said that nobody asked me.",
        2,
        -2,
    ),
    speech(
        "proud, corrects others",
        "A blade, not a knife. There is a difference of four fingers.",
        0,
        -1,
    ),
    speech(
        "jokes when it gets serious",
        "Good news, we are only half dead.",
        2,
        1,
    ),
    speech(
        "thinks in money and prices",
        "That will cost you. Everything costs, this only costs more.",
        -1,
        1,
    ),
    speech(
        "old-fashioned words and long pauses",
        "There was a time when one knocked before one drowned a man.",
        -3,
        -3,
    ),
    speech(
        "honest to a fault, notices too late",
        "You look awful. I mean, rested. No. Awful.",
        3,
        1,
    ),
    speech(
        "gives orders, expects them to be done",
        "Lamp. Rope. You, the door.",
        -3,
        1,
    ),
    speech(
        "suspicious, repeats the last words of others",
        "By accident. You came here by accident.",
        -1,
        -1,
    ),
    speech(
        "dreamy, sees small things",
        "The rain has stopped on one side of the street only.",
        4,
        -2,
    ),
    speech(
        "talks about people as if they were weather",
        "He gets like that before noon. It passes.",
        0,
        0,
    ),
    speech(
        "learned, enjoys difficult words",
        "Strictly speaking it is not a curse, merely a clause.",
        1,
        1,
    ),
    speech(
        "few words, one of them always a name",
        "Leave it, Ada. Please, Ada.",
        -2,
        -1,
    ),
    speech(
        "flatters, and means half of it",
        "Nobody ties a knot like you. Nobody ties one so late, either.",
        2,
        1,
    ),
    speech(
        "tired, sighs before answering",
        "Of course there is a second door. There is always a second door.",
        -2,
        -2,
    ),
    speech(
        "bold, bets on everything",
        "Two coins that he runs. Four that he falls.",
        1,
        2,
    ),
    speech(
        "careful, says what is not certain",
        "It could be blood. It could also be wine. It smells of neither.",
        1,
        -1,
    ),
];

pub const RUBS: [&str; 10] = [
    "wants the same thing as {w}, for another reason",
    "owes {w} a favour and does not like it",
    "does not trust {w} yet and says so",
    "keeps rules that {w} breaks",
    "thinks that {w} wastes a talent",
    "needs {w} and will not admit it",
    "is paid to keep an eye on {w}",
    "was once left behind by {w} and has not forgotten it",
    "likes {w}, but believes the plan of {w} is wrong",
    "knows somebody from the past of {w} and keeps quiet about it",
];

pub const DAYS: [&str; 10] = [
    "has slept badly",
    "is in a hurry today",
    "has a sore hand and hides it",
    "had a quarrel this morning",
    "is in an unusually good mood",
    "has not eaten since yesterday",
    "waits for a message",
    "has something to celebrate and tells nobody",
    "is cold",
    "would rather be somewhere else",
];

pub const NUDGES: [Nudge; 16] = [
    nudge("{a} disagrees openly with what {w} is doing", 1),
    nudge("{a} does not tell {w} the whole truth about something", 1),
    nudge("{a} notices a detail that nobody else has noticed", 1),
    nudge("{a} wants something in return", 1),
    nudge("{a} is busy with something else and only half listens", 1),
    nudge("{a} refuses something that {w} wants", 1),
    nudge("{a} makes a mistake, and it has a consequence", 1),
    nudge(
        "{a} comes back to something that {w} did or said earlier in the story",
        1,
    ),
    nudge(
        "what {a} hides shows for one moment, and nobody says a word about it",
        1,
    ),
    nudge("{a} does something kind and pretends that it is nothing", 1),
    nudge("{a} and {b} begin to quarrel about something small", 2),
    nudge("{a} and {b} exchange a look that {w} may see or not", 2),
    nudge("{a} says something to {b} in a low voice", 2),
    nudge("{a} takes the side of {w} against {b}", 2),
    nudge(
        "something changes outside: a sound, a light, the weather or somebody at the door",
        0,
    ),
    nudge("a small thing in this place turns out to be important", 0),
];

pub const NAMES: [&str; 120] = [
    "Runa", "Odile", "Wenna", "Mirel", "Selka", "Imke", "Fenna", "Juno", "Petra", "Livia", "Kaya",
    "Tilda", "Agathe", "Dorrit", "Marla", "Una", "Nessa", "Hanna", "Berta", "Rosalind", "Tamo",
    "Halvard", "Pim", "Corvin", "Jasper", "Ruben", "Bastian", "Lorenz", "Gregor", "Ivo", "Matthis",
    "Quentin", "Bruno", "Edgar", "Nilo", "Osric", "Caspar", "Anselm", "Fritjof", "Yorick", "Alma",
    "Brida", "Clea", "Dagny", "Edda", "Femke", "Gisela", "Hedda", "Ilka", "Jorun", "Katrin",
    "Lotte", "Maren", "Nadja", "Orla", "Paula", "Quirina", "Rieke", "Sunna", "Thea", "Ulla",
    "Veda", "Wanda", "Yrsa", "Zita", "Anouk", "Birte", "Carlotta", "Doro", "Elspeth", "Flora",
    "Greta", "Hester", "Ingrid", "Johanne", "Kit", "Leonie", "Mabel", "Noor", "Ottilie", "Arno",
    "Bertil", "Cosmo", "Dirk", "Emil", "Falk", "Gunnar", "Hannes", "Ignaz", "Jorit", "Klaas",
    "Leif", "Magnus", "Nils", "Otto", "Per", "Rasmus", "Sander", "Tjark", "Ulf", "Viggo", "Wim",
    "Yannick", "Zeno", "Anton", "Bram", "Casimir", "Dario", "Ewan", "Felix", "Gerrit", "Hugo",
    "Isak", "Joost", "Karel", "Ludo", "Milan", "Nico", "Olaf", "Pascal",
];

pub const PLACES: [&str; 12] = [
    "a harbour town in the evening",
    "an inn in very bad weather",
    "a night train that is late",
    "a big old house after a funeral",
    "a bridge with a toll house",
    "a theatre before the first night",
    "a ship with one passenger too many",
    "a mountain village that is packing its things",
    "a mine that was closed yesterday",
    "a border post in the snow",
    "a market on its last day",
    "a hospital at three in the morning",
];

pub fn draw(chance: &mut Chance, count: usize, used: &[usize]) -> usize {
    let free: Vec<usize> = (0..count).filter(|at| !used.contains(at)).collect();
    let all = if free.is_empty() {
        (0..count).collect()
    } else {
        free
    };
    let place = chance.number() as usize % all.len().max(1);
    all.get(place).copied().unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_comes_twice_before_everything_was_there() {
        let mut chance = Chance::from(4);
        let mut used = Vec::new();
        for _ in 0..NUDGES.len() {
            let next = draw(&mut chance, NUDGES.len(), &used);
            assert!(!used.contains(&next));
            used.push(next);
        }
        assert!(draw(&mut chance, NUDGES.len(), &used) < NUDGES.len());
        assert_eq!(draw(&mut chance, 1, &[0]), 0);
    }

    #[test]
    fn nudges_name_as_many_people_as_they_need() {
        for nudge in &NUDGES {
            let count = ["{a}", "{b}"]
                .iter()
                .filter(|name| nudge.text.contains(**name));
            assert_eq!(count.count(), nudge.needs, "{}", nudge.text);
        }
    }
}
