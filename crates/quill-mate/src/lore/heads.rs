use super::cues;
use super::names::{self, bare, is_name};
use super::sort::{Slot, Sort};
use super::text::{Row, told};
use quill_book::words::plain;
use std::collections::BTreeSet;
use std::ops::Range;

const FEW: usize = 2;
const SECTIONS: usize = 2;
const LIGHT: [&str; 30] = [
    "my",
    "the",
    "some",
    "other",
    "more",
    "all",
    "loose",
    "old",
    "new",
    "important",
    "minor",
    "major",
    "secondary",
    "supporting",
    "key",
    "open",
    "unanswered",
    "random",
    "general",
    "weitere",
    "andere",
    "meine",
    "die",
    "der",
    "das",
    "offene",
    "ander",
    "oop",
    "los",
    "belangrike",
];
const AFTER: [&str; 23] = [
    "of", "in", "from", "for", "that", "to", "who", "which", "about", "so", "der", "des", "die",
    "von", "in", "aus", "für", "zu", "van", "uit", "vir", "wat", "oor",
];
const JOINTS: [&str; 5] = ["and", "or", "und", "oder", "en"];
const PHRASES: [(&str, Sort); 46] = [
    ("things", Sort::Thing),
    ("important things", Sort::Thing),
    ("dinge", Sort::Thing),
    ("main line", Sort::Main),
    ("main lines", Sort::Main),
    ("main plot", Sort::Main),
    ("main story", Sort::Main),
    ("main storyline", Sort::Main),
    ("main storylines", Sort::Main),
    ("haupthandlung", Sort::Main),
    ("hooflyn", Sort::Main),
    ("side line", Sort::Side),
    ("side lines", Sort::Side),
    ("side plot", Sort::Side),
    ("side plots", Sort::Side),
    ("side story", Sort::Side),
    ("side stories", Sort::Side),
    ("side storylines", Sort::Side),
    ("subplot", Sort::Side),
    ("subplots", Sort::Side),
    ("nebenhandlungen", Sort::Side),
    ("nebenhandlung", Sort::Side),
    ("newelyne", Sort::Side),
    ("what happens", Sort::Point),
    ("was geschieht", Sort::Point),
    ("was passiert", Sort::Point),
    ("wat gebeur", Sort::Point),
    ("what happened before", Sort::History),
    ("before the story", Sort::History),
    ("before the book", Sort::History),
    ("was vorher geschah", Sort::History),
    ("what the book is about", Sort::Idea),
    ("what the story is about", Sort::Idea),
    ("what it is about", Sort::Idea),
    ("the idea", Sort::Idea),
    ("the premise", Sort::Idea),
    ("worum es geht", Sort::Idea),
    ("waaroor dit gaan", Sort::Idea),
    ("loose ends", Sort::Promise),
    ("things to decide", Sort::Promise),
    ("to decide", Sort::Promise),
    ("not decided", Sort::Promise),
    ("still to decide", Sort::Promise),
    ("the world", Sort::World),
    ("world building", Sort::World),
    ("die welt", Sort::World),
];
const WORDS: [(Sort, &[&str]); 16] = [
    (
        Sort::Person,
        &[
            "characters",
            "character",
            "people",
            "persons",
            "cast",
            "protagonists",
            "antagonists",
            "heroes",
            "villains",
            "figuren",
            "personen",
            "charaktere",
            "karakters",
            "mense",
        ],
    ),
    (
        Sort::Place,
        &[
            "places",
            "locations",
            "geography",
            "regions",
            "countries",
            "cities",
            "towns",
            "kingdoms",
            "orte",
            "schauplätze",
            "länder",
            "städte",
            "plekke",
            "lande",
        ],
    ),
    (
        Sort::Group,
        &[
            "groups",
            "peoples",
            "factions",
            "organisations",
            "organizations",
            "guilds",
            "orders",
            "races",
            "clans",
            "tribes",
            "cultures",
            "gruppen",
            "völker",
            "gilden",
            "groepe",
            "volke",
        ],
    ),
    (
        Sort::Magic,
        &[
            "magic",
            "powers",
            "spells",
            "sorcery",
            "magie",
            "zauberei",
            "kräfte",
            "towerkuns",
        ],
    ),
    (
        Sort::Thing,
        &[
            "objects",
            "items",
            "artifacts",
            "artefacts",
            "relics",
            "weapons",
            "ships",
            "creatures",
            "animals",
            "monsters",
            "plants",
            "gegenstände",
            "waffen",
            "tiere",
            "voorwerpe",
            "diere",
        ],
    ),
    (
        Sort::History,
        &[
            "history",
            "legends",
            "myths",
            "backstory",
            "geschichte",
            "legenden",
            "sagen",
            "geskiedenis",
            "legendes",
        ],
    ),
    (
        Sort::Language,
        &["languages", "language", "sprachen", "sprache", "tale"],
    ),
    (
        Sort::Rule,
        &["rules", "laws", "regeln", "gesetze", "reëls", "wette"],
    ),
    (Sort::World, &["world", "setting", "welt", "wêreld"]),
    (
        Sort::Point,
        &[
            "outline",
            "storyline",
            "plot",
            "plan",
            "events",
            "synopsis",
            "handlung",
            "ablauf",
            "gebeure",
            "verloop",
        ],
    ),
    (
        Sort::Promise,
        &[
            "questions",
            "promises",
            "mysteries",
            "fragen",
            "rätsel",
            "vrae",
            "beloftes",
        ],
    ),
    (
        Sort::Thought,
        &[
            "ideas", "thoughts", "ideen", "gedanken", "idees", "gedagtes",
        ],
    ),
    (
        Sort::Idea,
        &["premise", "logline", "pitch", "prämisse", "premisse"],
    ),
    (
        Sort::About,
        &["theme", "themes", "thema", "themen", "tema", "temas"],
    ),
    (
        Sort::Tone,
        &[
            "tone",
            "mood",
            "atmosphere",
            "stimmung",
            "toon",
            "stemming",
            "atmosfeer",
        ],
    ),
    (Sort::Genre, &["genre", "genres"]),
];
const SINGLE: [(Sort, &[&str]); 3] = [
    (
        Sort::Rule,
        &["rule", "law", "regel", "gesetz", "reël", "wet"],
    ),
    (Sort::Promise, &["question", "frage", "vraag"]),
    (Sort::Thought, &["idea", "wish", "idee", "wunsch", "wens"]),
];
const LABELS: [(Label, &[&str]); 20] = [
    (Label::Name, &["name", "full name", "naam"]),
    (
        Label::Others,
        &[
            "also called",
            "also known as",
            "alias",
            "aliases",
            "nickname",
            "nicknames",
            "other names",
            "spitzname",
            "auch genannt",
            "bynaam",
        ],
    ),
    (
        Label::Slot(Slot::Pronoun),
        &["pronoun", "pronouns", "pronomen"],
    ),
    (Label::Slot(Slot::Age), &["age", "alter", "ouderdom"]),
    (
        Label::Slot(Slot::What),
        &[
            "who",
            "what",
            "role",
            "job",
            "occupation",
            "profession",
            "description",
            "beruf",
            "rolle",
            "beroep",
        ],
    ),
    (
        Label::Slot(Slot::Look),
        &["look", "looks", "appearance", "aussehen", "voorkoms", "lyk"],
    ),
    (
        Label::Slot(Slot::Speech),
        &["speech", "voice", "speaks", "sprache", "stimme", "stem"],
    ),
    (
        Label::Slot(Slot::Wants),
        &[
            "wants",
            "goal",
            "goals",
            "wish",
            "wishes",
            "motivation",
            "desire",
            "ziel",
            "ziele",
            "will",
            "doel",
            "wil",
        ],
    ),
    (
        Label::Slot(Slot::Hides),
        &["secret", "secrets", "hides", "geheimnis", "geheim"],
    ),
    (
        Label::Slot(Slot::History),
        &[
            "history",
            "past",
            "background",
            "backstory",
            "vergangenheit",
            "agtergrond",
        ],
    ),
    (
        Label::Slot(Slot::Arc),
        &[
            "arc",
            "change",
            "development",
            "entwicklung",
            "ontwikkeling",
        ],
    ),
    (
        Label::Slot(Slot::People),
        &["inhabitants", "population", "who lives there", "bewohner"],
    ),
    (
        Label::Slot(Slot::Beliefs),
        &["beliefs", "belief", "faith", "religion", "glaube", "geloof"],
    ),
    (
        Label::Slot(Slot::Customs),
        &["customs", "traditions", "bräuche", "gebruike"],
    ),
    (
        Label::Slot(Slot::Leader),
        &["leader", "leaders", "led by", "ruler", "anführer", "leier"],
    ),
    (
        Label::Slot(Slot::Cost),
        &["cost", "costs", "price", "kosten", "preis", "prys"],
    ),
    (
        Label::Slot(Slot::Limits),
        &["limit", "limits", "limitations", "grenzen", "grense"],
    ),
    (
        Label::Slot(Slot::Users),
        &["users", "who can do it", "who can use it"],
    ),
    (
        Label::Slot(Slot::Where),
        &["where", "location", "where it is", "ort", "waar", "ligging"],
    ),
    (
        Label::Slot(Slot::When),
        &[
            "when", "date", "year", "time", "wann", "jahr", "wanneer", "jaar",
        ],
    ),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Label {
    Name,
    Others,
    Slot(Slot),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Owner {
    pub name: String,
    pub more: Option<String>,
    pub sort: Option<Sort>,
    pub label: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Told {
    pub label: Label,
    pub at: Range<usize>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Use {
    Asked,
    Story(Sort),
    Box(Owner, Vec<Told>),
}

fn of_word(word: &str) -> Option<Sort> {
    let own = WORDS.iter().find(|(_, words)| words.contains(&word));
    own.map(|(sort, _)| *sort)
}

pub fn sort_of(head: &str) -> Option<Sort> {
    let words = plain(head);
    let text = words.join(" ");
    let is_own = |phrase: &str| text == phrase || text == format!("the {phrase}");
    if let Some((_, sort)) = PHRASES.iter().find(|(phrase, _)| is_own(phrase)) {
        return Some(*sort);
    }
    let at = words
        .iter()
        .position(|word| !LIGHT.contains(&word.as_str()))?;
    let (first, rest) = words[at..].split_first()?;
    let sort = of_word(first)?;
    let Some((next, rest)) = rest.split_first() else {
        return Some(sort);
    };
    if JOINTS.contains(&next.as_str()) {
        let other = rest.last().and_then(|word| of_word(word));
        return (other == Some(sort)).then_some(sort);
    }
    let is_closed = head.contains([',', '(', ':', '\u{2013}', '\u{2014}']);
    let is_system = next.as_str().starts_with("system");
    (is_closed || is_system || AFTER.contains(&next.as_str())).then_some(sort)
}

pub fn label_of(label: &str) -> Option<Label> {
    let text = plain(label).join(" ");
    let own = LABELS
        .iter()
        .find(|(_, words)| words.contains(&text.as_str()));
    own.map(|(label, _)| *label)
}

fn bold(part: &str) -> Option<(usize, usize)> {
    let inner = part.strip_prefix("**")?;
    let close = inner.find("**")?;
    let is_closed = inner[..close].ends_with(['.', ':']) || inner[close + 2..].starts_with(' ');
    is_closed.then_some((close + 2, close + 4))
}

pub fn split_label(text: &str, at: Range<usize>) -> Option<(String, Range<usize>)> {
    let part = &text[at.clone()];
    let colon = part.find(':').filter(|place| {
        let rest = part[place + 1..].trim_start_matches(['*', '_']);
        rest.starts_with(char::is_whitespace)
    });
    let dash = || part.find(" \u{2013} ").map(|place| (place, place + 4));
    let colon = || colon.map(|place| (place, place + 1));
    let (place, from) = bold(part).or_else(colon).or_else(dash)?;
    let rest = part[from..].trim_start_matches(['*', '_']).trim_start();
    let label = part[..place].trim_matches(['*', '_', ' ']);
    let label = label.trim_end_matches(['.', ':']);
    let is_label = (1..=8).contains(&plain(label).len()) && !rest.is_empty();
    is_label.then(|| (told(label), at.end - rest.len()..at.end))
}

fn cells(text: &str, at: &Range<usize>) -> Vec<Range<usize>> {
    let part = &text[at.clone()];
    let mut from = at.start;
    let mut cells = Vec::new();
    for cell in part.split("; ") {
        cells.push(from..from + cell.len());
        from += cell.len() + 2;
    }
    cells
}

fn labelled(text: &str, at: &Range<usize>) -> Vec<Told> {
    let mut all: Vec<Told> = Vec::new();
    for cell in cells(text, at) {
        let own = split_label(text, cell.clone());
        let own = own.and_then(|(label, rest)| {
            Some(Told {
                label: label_of(&label)?,
                at: rest,
            })
        });
        match (own, all.last_mut()) {
            (Some(own), _) => all.push(own),
            (None, Some(last)) => last.at.end = cell.end,
            (None, None) => return Vec::new(),
        }
    }
    for told in &mut all {
        let own = &text[told.at.clone()];
        told.at.end = told.at.start + own.trim_end_matches(['*', '_', ' ']).len();
    }
    all
}

pub fn split_name(head: &str) -> Option<(&str, Option<&str>)> {
    let Some(at) = head.find([',', '(']) else {
        return Some((head, None));
    };
    let name = head[..at].trim();
    let rest = head[at + 1..].trim().trim_end_matches(')').trim();
    let first = rest.split_whitespace().next().unwrap_or_default();
    let is_name_too = first.starts_with(char::is_uppercase) && !first.contains(['\'', '\u{2019}']);
    (!is_name_too).then_some((name, Some(rest).filter(|rest| !rest.is_empty())))
}

pub fn has_title(rows: &[&Row], is_section: &dyn Fn(&str) -> bool) -> bool {
    let told = || rows.iter().filter(|row| !row.is_head);
    let Some(title) = told().next().and_then(|row| row.heads.first()) else {
        return false;
    };
    let below = told().filter_map(|row| row.heads.get(1..)).flatten();
    let below: BTreeSet<&String> = below.collect();
    let sections = below.into_iter().filter(|head| is_section(head));
    sections.take(SECTIONS).count() == SECTIONS
        && sort_of(title).is_none()
        && told().all(|row| row.heads.first() == Some(title))
}

pub fn owner(row: &Row, text: &str) -> Option<Owner> {
    let heads = row.heads.get(usize::from(row.is_titled)..)?;
    let place = heads.iter().rposition(|head| sort_of(head).is_some());
    let sort = place.and_then(|place| sort_of(&heads[place]));
    let under = heads.get(place.map_or(0, |place| place + 1)..)?;
    let is_box = |head: &&String| label_of(head).is_none() && is_name(head);
    if let Some(head) = under.iter().find(is_box) {
        let (name, more) = split_name(head)?;
        return Some(Owner {
            name: name.to_owned(),
            more: more.map(str::to_owned),
            sort: sort.filter(|sort| Sort::NAMED.contains(sort)),
            label: 0,
        });
    }
    let sort = sort.filter(|sort| Sort::NAMED.contains(sort))?;
    let (label, rest) = split_label(text, row.at.clone())?;
    let (name, more) = split_name(&label)?;
    let is_own = label_of(name).is_none() && is_name(name) && names::is_proper(name);
    let is_short = bare(name).len() <= 5;
    (is_own && is_short).then(|| Owner {
        name: name.to_owned(),
        more: more.map(str::to_owned),
        sort: Some(sort),
        label: rest.start - row.at.start,
    })
}

fn kind_of(label: &str) -> Option<Sort> {
    let words = plain(label);
    let has = |known: &[&str]| words.iter().any(|word| known.contains(&word.as_str()));
    let own = sort_of(label).filter(|sort| !Sort::NAMED.contains(sort));
    own.or_else(|| {
        let own = SINGLE.iter().find(|(_, known)| has(known));
        let is_open = cues::is_undecided(label).then_some(Sort::Promise);
        own.map(|(sort, _)| *sort).or(is_open)
    })
}

pub fn kind(row: &Row, text: &str) -> Option<(Sort, Row)> {
    let is_free = |head: &String| sort_of(head).is_none_or(|sort| sort == Sort::World);
    let is_free = row.heads.iter().all(is_free) && owner(row, text).is_none();
    if is_free && row.sentences.len() <= FEW && cues::is_maybe(&text[row.at.clone()]) {
        return Some((Sort::Thought, row.clone()));
    }
    let (label, rest) = split_label(text, row.at.clone()).filter(|_| is_free)?;
    let sort = kind_of(&label)?;
    let mut row = row.clone();
    let first = row.sentences.first_mut()?;
    (first.start, row.at.start) = (rest.start, rest.start);
    (rest.start < first.end).then_some((sort, row))
}

pub fn used(row: &Row, text: &str) -> Use {
    if row.is_head {
        return Use::Asked;
    }
    let told = labelled(text, &row.at);
    let named = told.iter().find(|own| own.label == Label::Name);
    let sorts = row.heads.iter().rev();
    let sort = sorts.filter_map(|head| sort_of(head)).next();
    if let Some(name) = named {
        let sort = sort.filter(|sort| Sort::NAMED.contains(sort));
        let name = super::text::told(&text[name.at.clone()]);
        let owner = Owner {
            name,
            more: None,
            sort: Some(sort.unwrap_or(Sort::Person)),
            label: 0,
        };
        return Use::Box(owner, told);
    }
    let own = owner(row, text);
    if let Some(own) = &own
        && !told.is_empty()
    {
        return Use::Box(own.clone(), told);
    }
    if let Some((sort, _)) = kind(row, text) {
        return Use::Story(sort);
    }
    match sort {
        Some(sort) if !Sort::NAMED.contains(&sort) => Use::Story(sort),
        _ => Use::Asked,
    }
}

#[cfg(test)]
mod tests {
    use super::super::text::rows;
    use super::*;

    #[test]
    fn a_heading_says_what_stands_under_it() {
        for (head, sort) in [
            ("Characters", Sort::Person),
            ("The people of the story", Sort::Person),
            ("Peoples and groups", Sort::Group),
            ("Magic system", Sort::Magic),
            ("Rules that nobody breaks", Sort::Rule),
            ("The main line", Sort::Main),
            ("Side plots", Sort::Side),
            ("What happens", Sort::Point),
            ("Open questions", Sort::Promise),
            ("Loose ideas", Sort::Thought),
            ("What the book is about", Sort::Idea),
            ("Offene Fragen", Sort::Promise),
            ("Ander karakters", Sort::Person),
            ("Things", Sort::Thing),
        ] {
            assert_eq!(sort_of(head), Some(sort), "{head}");
        }
        for head in [
            "Ilse Marrow",
            "Characters and places",
            "What people know about the lamps",
            "The Map War",
            "Things that I have cut, and why",
            "The old mill",
            "The world of glass",
        ] {
            let sort = sort_of(head).filter(|sort| *sort != Sort::World);
            assert_eq!(sort, None, "{head}");
        }
    }

    fn uses(text: &str) -> Vec<Use> {
        let rows = rows(text).into_iter().filter(|row| !row.is_head);
        rows.map(|row| used(&row, text)).collect()
    }

    fn boxes(own: &Use, text: &str) -> (String, Vec<(Label, String)>) {
        let Use::Box(owner, all) = own else {
            panic!("{own:?}");
        };
        let all = all.iter();
        let all = all.map(|own| (own.label, text[own.at.clone()].to_owned()));
        (owner.name.clone(), all.collect())
    }

    #[test]
    fn a_character_sheet_is_read_line_by_line() {
        let text = "# Characters\n\n## Ilse Marrow\nAge: 34\n**Looks:** thin; black fingers\nShe \
draws maps.\n\n# Rules\n\nMaps are law.";
        let all = uses(text);
        let ilse = |label, text: &str| ("Ilse Marrow".to_owned(), vec![(label, text.to_owned())]);
        assert_eq!(boxes(&all[0], text), ilse(Label::Slot(Slot::Age), "34"));
        let look = Label::Slot(Slot::Look);
        assert_eq!(boxes(&all[1], text), ilse(look, "thin; black fingers"));
        assert_eq!(all[2], Use::Asked);
        assert_eq!(all[3], Use::Story(Sort::Rule));
    }

    #[test]
    fn a_row_of_a_table_is_a_sheet_too() {
        let text = "Name: Ilse Marrow; Age: 34; Secret: the map is false";
        let (name, all) = boxes(&uses(text)[0], text);
        assert_eq!(name, "Ilse Marrow");
        let labels: Vec<Label> = all.iter().map(|(label, _)| *label).collect();
        let known = [Slot::Age, Slot::Hides].map(Label::Slot);
        assert_eq!(labels, [Label::Name, known[0], known[1]]);
        assert_eq!(all[2].1, "the map is false");
    }

    #[test]
    fn a_label_can_say_what_the_sentence_is() {
        let text = "One rule for the whole book: nobody shouts.";
        let (sort, row) = kind(&rows(text)[0], text).unwrap();
        assert_eq!((sort, &text[row.at]), (Sort::Rule, "nobody shouts."));
        for text in [
            "She has a rule. It is this: nobody shouts.",
            "# Greta\n\nHer rule: nobody shouts.",
            "# Greta\n\nMaybe she is forty.",
        ] {
            assert_eq!(uses(text), [Use::Asked], "{text}");
        }
        let text = "What I have not solved: who ties the knots? Not Greta.";
        assert_eq!(uses(text), [Use::Story(Sort::Promise)]);
        let text = "And maybe there is a knot on every page.";
        assert_eq!(uses(text), [Use::Story(Sort::Thought)]);
    }

    #[test]
    fn bold_words_at_the_start_are_a_label() {
        for (text, label, rest) in [
            (
                "**The Oil Guild.** They are rich.",
                "The Oil Guild",
                "They are rich.",
            ),
            ("**Looks:** thin", "Looks", "thin"),
            ("**Ilse Marrow** draws maps.", "Ilse Marrow", "draws maps."),
            ("Looks: thin", "Looks", "thin"),
        ] {
            let (own, at) = split_label(text, 0..text.len()).unwrap();
            assert_eq!((own.as_str(), &text[at]), (label, rest));
        }
        assert!(split_label("She waits.", 0..10).is_none());
    }

    #[test]
    fn a_heading_can_say_more_than_the_name() {
        assert_eq!(split_name("Junia"), Some(("Junia", None)));
        assert_eq!(
            split_name("Father Benedek, the abbot"),
            Some(("Father Benedek", Some("the abbot")))
        );
        assert_eq!(
            split_name("Kit (Tamsin's brother)"),
            Some(("Kit", Some("Tamsin's brother")))
        );
        assert_eq!(split_name("Rowan, Edric and the tower"), None);
    }

    #[test]
    fn an_owner_is_a_heading_or_a_name_before_a_colon() {
        let text = "# Places\n\n## Verrin\n\n### Looks\n\nLoud.\n\n# Characters\n\n- Ilse Marrow: \
draws maps\n- She waits.\n\n# The five hands\n\nThey pull.";
        let rows = rows(text).into_iter().filter(|row| !row.is_head);
        let all: Vec<Option<Owner>> = rows.map(|row| owner(&row, text)).collect();
        let own = |name: &str, sort| Some((name.to_owned(), sort));
        let all: Vec<_> = all
            .into_iter()
            .map(|own| own.map(|own| (own.name, own.sort)))
            .collect();
        assert_eq!(all[0], own("Verrin", Some(Sort::Place)));
        assert_eq!(all[1], own("Ilse Marrow", Some(Sort::Person)));
        assert_eq!(all[2], None);
        assert_eq!(all[3], own("The five hands", None));
    }
}
