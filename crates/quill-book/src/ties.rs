use crate::book::Book;
use std::collections::BTreeMap;

const ROUNDS: usize = 260;
const TURN: f32 = 2.399_963;
const PULL: f32 = 0.35;
const LEAST: f32 = 0.01;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Tie {
    pub from: usize,
    pub to: usize,
    pub there: String,
    pub back: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Ties {
    pub names: Vec<String>,
    pub ties: Vec<Tie>,
    pub alone: Vec<String>,
}

pub fn first_line(text: &str) -> &str {
    text.trim().lines().next().unwrap_or_default().trim()
}

impl Tie {
    pub fn label(&self) -> String {
        match (self.there.as_str(), self.back.as_str()) {
            (there, "") => there.to_owned(),
            ("", back) => back.to_owned(),
            (there, back) if there == back => there.to_owned(),
            (there, back) => format!("{there} / {back}"),
        }
    }
}

impl Book {
    pub fn ties(&self) -> Ties {
        let cast = &self.stage.cast;
        let place = |name: &str| cast.iter().position(|card| card.name == name);
        let mut pairs: BTreeMap<(usize, usize), (String, String)> = BTreeMap::new();
        for (from, card) in cast.iter().enumerate() {
            for relation in &card.relations {
                let Some(to) = place(&relation.to).filter(|to| *to != from) else {
                    continue;
                };
                let own = pairs.entry((from.min(to), from.max(to))).or_default();
                let text = first_line(&relation.text).to_owned();
                if from < to {
                    own.0 = text;
                } else {
                    own.1 = text;
                }
            }
        }
        let mut known: BTreeMap<usize, usize> = BTreeMap::new();
        for (one, two) in pairs.keys() {
            known.insert(*one, 0);
            known.insert(*two, 0);
        }
        for (count, own) in known.values_mut().enumerate() {
            *own = count;
        }
        let name = |place: usize| cast[place].name.clone();
        let is_alone = |place: &usize| !known.contains_key(place);
        Ties {
            names: known.keys().map(|place| name(*place)).collect(),
            alone: (0..cast.len()).filter(is_alone).map(name).collect(),
            ties: pairs
                .into_iter()
                .map(|((from, to), (there, back))| Tie {
                    from: known[&from],
                    to: known[&to],
                    there,
                    back,
                })
                .collect(),
        }
    }
}

fn fitted(places: &mut [(f32, f32)]) {
    let ends = |all: &mut dyn Iterator<Item = f32>| {
        all.fold((f32::MAX, f32::MIN), |(low, high), own| {
            (low.min(own), high.max(own))
        })
    };
    let (left, right) = ends(&mut places.iter().map(|own| own.0));
    let (top, bottom) = ends(&mut places.iter().map(|own| own.1));
    let part = |own: f32, low: f32, high: f32| {
        if high - low < LEAST {
            0.5
        } else {
            (own - low) / (high - low)
        }
    };
    for own in places {
        *own = (part(own.0, left, right), part(own.1, top, bottom));
    }
}

pub fn spread(ties: &Ties) -> Vec<(f32, f32)> {
    let many = ties.names.len();
    let mut places: Vec<(f32, f32)> = (0..many)
        .map(|place| {
            let far = ((place as f32 + 0.5) / many as f32).sqrt();
            let turn = place as f32 * TURN;
            (far * turn.cos(), far * turn.sin())
        })
        .collect();
    let near = 1.6 / (many as f32).sqrt().max(1.0);
    for round in 0..ROUNDS {
        let mut push = vec![(0.0_f32, 0.0_f32); many];
        for one in 0..many {
            for two in one + 1..many {
                let (x, y) = (places[one].0 - places[two].0, places[one].1 - places[two].1);
                let force = near * near / (x * x + y * y).max(LEAST * LEAST);
                let (x, y) = (x * force, y * force);
                (push[one].0, push[one].1) = (push[one].0 + x, push[one].1 + y);
                (push[two].0, push[two].1) = (push[two].0 - x, push[two].1 - y);
            }
        }
        for tie in &ties.ties {
            let (one, two) = (tie.from, tie.to);
            let (x, y) = (places[one].0 - places[two].0, places[one].1 - places[two].1);
            let force = x.hypot(y) / near;
            let (x, y) = (x * force, y * force);
            (push[one].0, push[one].1) = (push[one].0 - x, push[one].1 - y);
            (push[two].0, push[two].1) = (push[two].0 + x, push[two].1 + y);
        }
        let heat = 0.12 * (1.0 - round as f32 / ROUNDS as f32) + 0.002;
        for (own, push) in places.iter_mut().zip(push) {
            let (x, y) = (push.0 - own.0 * PULL, push.1 - own.1 * PULL);
            let long = x.hypot(y).max(LEAST);
            let step = long.min(heat);
            (own.0, own.1) = (own.0 + x / long * step, own.1 + y / long * step);
        }
    }
    fitted(&mut places);
    places
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cast::{Card, Owner, Relation};

    fn book(names: &[&str], ties: &[(usize, &str, &str)]) -> Book {
        let mut book = Book::new("a");
        for name in names {
            book.stage.cast.push(Card::new(name, Owner::Shared));
        }
        for (from, to, text) in ties {
            book.stage.cast[*from].relations.push(Relation {
                to: (*to).into(),
                text: (*text).into(),
                ..Relation::default()
            });
        }
        book
    }

    #[test]
    fn a_pair_is_one_line_and_who_has_no_relation_stands_apart() {
        let ties = [
            (0, "Mara", "sister\nThey have not spoken for a year."),
            (1, "Jem", "sister"),
            (1, "Nobody", "lost"),
            (2, "Jem", "owes her money"),
        ];
        let own = book(&["Jem", "Mara", "Tam", "Ilse"], &ties).ties();
        assert_eq!(own.names, ["Jem", "Mara", "Tam"]);
        assert_eq!(own.alone, ["Ilse"]);
        let labels: Vec<String> = own.ties.iter().map(Tie::label).collect();
        assert_eq!(labels, ["sister", "owes her money"]);
        assert_eq!((own.ties[1].from, own.ties[1].to), (0, 2));
    }

    #[test]
    fn faces_keep_apart_and_stay_where_they_are() {
        let names: Vec<String> = (0..40).map(|own| format!("N{own}")).collect();
        let names: Vec<&str> = names.iter().map(String::as_str).collect();
        let ties: Vec<(usize, &str, &str)> =
            (1..40).map(|own| (own, names[own / 3], "knows")).collect();
        let own = book(&names, &ties).ties();
        let places = spread(&own);
        assert_eq!(places, spread(&own));
        assert_eq!(places.len(), 40);
        for (one, own) in places.iter().enumerate() {
            assert!((0.0..=1.0).contains(&own.0) && (0.0..=1.0).contains(&own.1));
            for other in &places[one + 1..] {
                let far = (own.0 - other.0).hypot(own.1 - other.1);
                assert!(far > 0.03, "{own:?} {other:?}");
            }
        }
        assert!(spread(&Ties::default()).is_empty());
        let two = spread(&book(&["A", "B"], &[(0, "B", "")]).ties());
        assert!((two[0].0 - two[1].0).hypot(two[0].1 - two[1].1) > 0.5);
    }
}
