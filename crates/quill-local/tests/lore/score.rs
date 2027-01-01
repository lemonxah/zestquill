use quill_book::words::{plain, root};
use quill_mate::lore::{Found, Lore, Slot, Sort};
use std::collections::BTreeSet;
use toml::{Table, Value};

const SLOTS: [(&str, Slot); 25] = [
    ("age", Slot::Age),
    ("pronoun", Slot::Pronoun),
    ("who", Slot::What),
    ("look", Slot::Look),
    ("speech", Slot::Speech),
    ("wants", Slot::Wants),
    ("hides", Slot::Hides),
    ("history", Slot::History),
    ("arc", Slot::Arc),
    ("ties", Slot::Tie),
    ("text", Slot::What),
    ("when", Slot::When),
    ("Rules", Slot::Rules),
    ("What it costs", Slot::Cost),
    ("Limits", Slot::Limits),
    ("Who can do it", Slot::Users),
    ("What it looks and smells like", Slot::Look),
    ("Who lives there", Slot::People),
    ("What they believe", Slot::Beliefs),
    ("Customs", Slot::Customs),
    ("Who leads them", Slot::Leader),
    ("Where it is", Slot::Where),
    ("What it can do", Slot::Power),
    ("Sounds and names", Slot::Sounds),
    ("Words", Slot::Words),
];

pub struct Entry {
    names: Vec<String>,
    sorts: Vec<Sort>,
    is_extra: bool,
    fields: Vec<(Slot, Vec<String>)>,
}

pub struct Key {
    entries: Vec<Entry>,
    doubts: Vec<(String, Slot, Vec<String>)>,
}

fn sorts(word: &str) -> Vec<Sort> {
    match word {
        "event" => vec![Sort::History],
        "main" => vec![Sort::Main, Sort::Idea],
        "side" => vec![Sort::Side, Sort::Point],
        "point" => vec![Sort::Point],
        "promise" => vec![Sort::Promise],
        "idea" => vec![Sort::Thought, Sort::Promise],
        "world" => vec![Sort::World],
        word => Sort::from_word(word).into_iter().collect(),
    }
}

fn slot(name: &str) -> Option<Slot> {
    let known = SLOTS.iter().find(|(own, _)| *own == name);
    known.map(|(_, slot)| *slot)
}

fn texts(value: &Value) -> Vec<String> {
    match value {
        Value::Array(all) => all
            .iter()
            .filter_map(Value::as_str)
            .map(str::to_owned)
            .collect(),
        Value::String(text) => text.split("; ").map(str::to_owned).collect(),
        _ => Vec::new(),
    }
}

fn entry(table: &Table) -> Entry {
    let names = ["name", "others"]
        .iter()
        .filter_map(|name| table.get(*name));
    let kinds = table["is"].as_str().unwrap();
    let fields = table
        .iter()
        .filter_map(|(name, value)| Some((slot(name)?, texts(value))));
    Entry {
        names: names.flat_map(texts).collect(),
        sorts: kinds.split(", ").flat_map(sorts).collect(),
        is_extra: table.contains_key("is_extra"),
        fields: fields.collect(),
    }
}

fn single(table: &Table, name: &str, sort: Sort) -> Option<Entry> {
    let words = texts(table.get(name)?);
    Some(Entry {
        names: Vec::new(),
        sorts: vec![sort],
        is_extra: false,
        fields: vec![(Slot::What, words)],
    })
}

fn roots(text: &str) -> BTreeSet<String> {
    let words = plain(text).into_iter();
    words.map(|word| root(&word).to_owned()).collect()
}

fn share(wanted: &str, text: &str) -> usize {
    let (wanted, text) = (roots(wanted), roots(text));
    let has = |word: &&String| {
        text.iter()
            .any(|own| own == *word || word.len() > 4 && own.starts_with(word.as_str()))
    };
    wanted.iter().filter(has).count() * 100 / wanted.len().max(1)
}

fn whole(found: &Found) -> String {
    let fields = found.fields.iter().map(|field| {
        let ways: Vec<&str> = field.ways.iter().map(|way| way.text.as_str()).collect();
        format!("{} {} {}", field.to, field.text, ways.join(" "))
    });
    format!("{} {}", found.name, fields.collect::<Vec<_>>().join(" "))
}

impl Entry {
    fn words(&self) -> String {
        let fields = self.fields.iter().flat_map(|(_, words)| words);
        fields.cloned().collect::<Vec<_>>().join(" ")
    }

    fn title(&self) -> String {
        self.names.first().cloned().unwrap_or_else(|| self.words())
    }

    fn is_named(&self, found: &Found) -> bool {
        let bare = |name: &str| {
            let words = plain(name);
            let is_joint = |word: &&String| !["the", "a"].contains(&word.as_str());
            words.iter().filter(is_joint).cloned().collect::<Vec<_>>()
        };
        self.names.iter().any(|own| {
            let own = bare(own);
            found.names().any(|name| bare(name) == own)
        })
    }

    fn likeness(&self, found: &Found) -> usize {
        let is_free = self.names.is_empty()
            || self
                .sorts
                .iter()
                .any(|sort| matches!(sort, Sort::Rule | Sort::History | Sort::Language));
        if self.is_named(found) {
            200
        } else if is_free && self.sorts.contains(&found.sort) {
            let own = share(&self.words(), &whole(found));
            if own >= 60 { own } else { 0 }
        } else {
            0
        }
    }
}

impl Key {
    pub fn read(text: &str) -> Self {
        let table: Table = text.parse().unwrap();
        let entries = table["entry"].as_array().unwrap();
        let mut entries: Vec<Entry> = entries
            .iter()
            .filter_map(Value::as_table)
            .map(entry)
            .collect();
        let singles = [
            ("genre", Sort::Genre),
            ("premise", Sort::Idea),
            ("about", Sort::About),
            ("tone", Sort::Tone),
        ];
        entries.extend(
            singles
                .iter()
                .filter_map(|(name, sort)| single(&table, name, *sort)),
        );
        let doubts = table.get("doubt").and_then(Value::as_array);
        let doubts = doubts.into_iter().flatten().filter_map(Value::as_table);
        let doubts = doubts.map(|own| {
            let name = own["name"].as_str().unwrap().to_owned();
            let slot = slot(own["field"].as_str().unwrap()).unwrap();
            (name, slot, texts(&own["values"]))
        });
        Self {
            entries,
            doubts: doubts.collect(),
        }
    }

    pub fn is_in(&self, text: &str) -> bool {
        let is_told = |entry: &Entry| share(&entry.words(), text) >= 60 || entry.fields.is_empty();
        let missing = self.entries.iter().filter(|entry| !is_told(entry));
        let missing: Vec<String> = missing.map(Entry::title).collect();
        println!("not in the text: {missing:?}");
        missing.is_empty()
    }
}

pub fn told(lore: &Lore, key: &Key) {
    let found = lore.found();
    let mut pairs: Vec<(usize, usize, usize)> = Vec::new();
    for (place, entry) in key.entries.iter().enumerate() {
        for (at, own) in found.iter().enumerate() {
            pairs.push((entry.likeness(own), place, at));
        }
    }
    pairs.retain(|(likeness, ..)| *likeness > 0);
    pairs.sort_by_key(|(likeness, place, at)| (std::cmp::Reverse(*likeness), *place, *at));
    let mut owners: Vec<Option<usize>> = vec![None; found.len()];
    let mut doubles = Vec::new();
    let mut known = vec![None; key.entries.len()];
    for (likeness, place, at) in pairs {
        if owners[at].is_some() {
            continue;
        }
        if known[place].is_none() {
            (known[place], owners[at]) = (Some(at), Some(place));
        } else if likeness == 200 {
            owners[at] = Some(place);
            doubles.push(found[at].title());
        }
    }
    let (mut right, mut wrong, mut missing) = (0, Vec::new(), Vec::new());
    let (mut full, mut moved, mut empty) = (0, Vec::new(), Vec::new());
    for (entry, at) in key.entries.iter().zip(&known) {
        let Some(own) = at.map(|at: usize| &found[at]) else {
            if !entry.is_extra {
                missing.push(entry.title());
            }
            continue;
        };
        if entry.sorts.contains(&own.sort) {
            right += usize::from(!entry.is_extra);
        } else {
            wrong.push(format!("{} as {}", entry.title(), own.sort.word()));
        }
        for (slot, wanted) in &entry.fields {
            let field = own.fields.iter().filter(|field| field.slot == *slot);
            let field: Vec<String> = field
                .map(|field| {
                    let ways: Vec<&str> = field.ways.iter().map(|way| way.text.as_str()).collect();
                    format!("{} {} {}", field.to, field.text, ways.join(" "))
                })
                .collect();
            let field = field.join(" ");
            for wanted in wanted {
                let title = format!("{}.{}: {wanted}", entry.title(), slot.word());
                if share(wanted, &field) >= 50 {
                    full += 1;
                } else if share(wanted, &whole(own)) >= 50 {
                    moved.push(title);
                } else {
                    empty.push(title);
                }
            }
        }
    }
    let needed = key.entries.iter().filter(|entry| !entry.is_extra).count();
    let free = owners
        .iter()
        .zip(found)
        .filter(|(owner, _)| owner.is_none());
    let free: Vec<String> = free
        .map(|(_, own)| format!("{} ({})", own.title(), own.sort.word()))
        .collect();
    println!("\n-- entries: {right} of {needed} right");
    println!("missing {}: {missing:#?}", missing.len());
    println!("wrong kind {}: {wrong:#?}", wrong.len());
    println!("doubles {}: {doubles:?}", doubles.len());
    println!("not in the key {}: {free:#?}", free.len());
    println!(
        "-- fields: {full} right, {} in another field, {} missing",
        moved.len(),
        empty.len()
    );
    println!("in another field: {moved:#?}\nmissing: {empty:#?}");
    let doubts: Vec<String> = found
        .iter()
        .flat_map(|own| {
            let open = own.fields.iter().filter(|field| !field.ways.is_empty());
            open.map(|field| format!("{}.{}", own.name, field.slot.word()))
        })
        .collect();
    let hits = key.doubts.iter().filter(|(name, slot, values)| {
        let own = found
            .iter()
            .find(|own| own.names().any(|own| plain(own) == plain(name)));
        let field = own.and_then(|own| own.field(*slot));
        field.is_some_and(|field| {
            let ways: Vec<&str> = field.ways.iter().map(|way| way.text.as_str()).collect();
            values
                .iter()
                .all(|value| share(value, &ways.join(" ")) >= 50)
        })
    });
    println!(
        "-- contradictions: {} of {} found, shown: {doubts:?}",
        hits.count(),
        key.doubts.len()
    );
}
