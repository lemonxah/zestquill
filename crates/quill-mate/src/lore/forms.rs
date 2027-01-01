use super::sort::{Slot, Sort};
use crate::ask::Form;
use serde_json::{Value, json};

pub const NAMES: &str = "You sort the notes of an author into the reference book of a story. You are given one part of the notes. Every sentence has a number in brackets, headings have ## in front.

List everything in this part that needs a page of its own in the reference book:
person: somebody with a name, also if mentioned only once
place: a country, town, house, river or room with a name of its own
group: a people, guild, order, company, family or gang
magic: a power or craft that does not exist in our world
thing: an object, ship, animal, plant or substance that matters for the story
history: an event that happened before the story begins
language: a language or a way of talking of a whole people

For each one write a list of three:
1. the name exactly as it stands in the text, in its fullest form
2. one of the words above
3. a list of the other names and titles that the text uses for the same one

One entry for each, never two for the same one. Leave out: the author, the readers, the book, what happens in the story, headings that only name a chapter of the notes, words that are only explained, everyday things.";

pub const COURSE: &str = "You sort the notes of an author into the reference book of a story. Every sentence of the part has a number in brackets. Some of them tell what happens in the book, one thing after the other.

Go through the sentences once, from the first to the last. For each sentence write a list of three:
1. the number of the sentence
2. one of these words
happens: at this point of the story somebody does something, or something changes, also in a small way
is: the sentence describes a person, a place or a thing, or says what is always so
before: it happened before the book begins
remark: the author speaks about the book, or asks a question
3. what the sentence says, short, in its own words

Nothing is added, nothing is guessed. After the last sentence you stop.";

pub const FACTS: &str = "You sort the notes of an author into the reference book of a story. Every sentence of the part has a number in brackets. The entries of this part are given with their kind.

Go through the sentences once, from the first to the last. For each sentence write down every fact that it tells about an entry, as a list of four:
1. the number of the sentence
2. the entry
3. the field: which box of its page the fact belongs into
4. the fact itself in the words of the sentence and in its language, short, without the name

Fields of a person: what (profession, position, who it is), age, looks (body, clothes), speaks (voice, words, way of talking), wants (goal, wish), hides (secret, what others do not know), past (what happened to them before the story), change (how they change in the book), relation (what they are to another person or feel for another person, with the name of that person)
Fields of a place: what, where (the larger place it lies in), looks (look, smell, sound), people (who lives there), past
Fields of a group: what, believes, customs, leader, past
Fields of magic: what, rule (how it works), cost, limit (what it cannot do), users (who can do it)
Fields of a thing: what, looks, where, power (what it can do), past
Fields of a language: what, sounds (how it sounds, how names are made), words (single words and what they mean)
Fields of history: what, when

Only what stands in the sentence. Nothing is added, nothing is guessed. One sentence can give several facts for different fields. Left out are: sentences that tell nothing about an entry, and what happens in the course of the book. After the last sentence you stop.";

pub const STORY: &str = "You sort the notes of an author into the reference book of a story. Every sentence of the part has a number in brackets. People, places and things are already sorted. You look only for these:

premise: the sentence that says what the whole book is about
genre: the author names the genre of the book
tone: the author says how the book should feel
theme: the author names the question behind the whole book
rule: a law, a custom or a fact of nature that always holds in this world
main line: the author says what the main storyline is
side line: the author names a storyline beside the main one
event: something that happens in the book itself, one entry for each event, in order. Not what happened before the book begins
open question: something that is set up and has to be answered later, or that the author has not decided yet
idea: a loose thought of the author about what could be used in the book

For each one write a list of three:
1. the number of the sentence
2. one of the words above
3. what the sentence says, short, in its own words

Most sentences belong to none of these. Leave them out. Only what stands there, nothing is guessed. If there is nothing, the list is empty.";

pub const SAME: &str = "You put the reference book of a story in order. For each pair of names you read the sentences of the notes in which they stand. Decide if both names mean one and the same person or thing.

Write for each pair a list of two: the number of the pair, and \"same\" or \"two\". Say \"same\" only if the sentences show it. If they are two, or if you are not sure, say \"two\".";

pub const DOUBTS: &str = "You check the reference book of a story. The notes were written at different times, so two sentences about the same entry can contradict each other. For each pair you read two sentences, a and b. Decide if both can be true.

Write for each pair a list of two: the number of the pair, and \"fine\" or \"clash\". Say \"clash\" only if one of the two must be wrong, for example two different numbers for the same thing or two different causes of the same event. If b only adds something, if something was so before and is different now, or if you are not sure, say \"fine\".";

const COMPACT: &str = "Write the list without line breaks, like this:";

pub struct Sheet {
    pub words: String,
    pub form: Form,
    pub length: u32,
}

fn one(known: &[&str]) -> Value {
    json!({"type": "string", "enum": known})
}

fn number(most: usize) -> Value {
    json!({"type": "integer", "minimum": 1, "maximum": most})
}

fn row(cells: &[Value]) -> Value {
    json!({
        "type": "array",
        "prefixItems": cells,
        "minItems": cells.len(),
        "maxItems": cells.len(),
    })
}

fn text() -> Value {
    json!({"type": "string"})
}

fn under(heads: &[String], shown: &str) -> String {
    let above = heads.join(" > ");
    let above = if above.is_empty() {
        "no heading"
    } else {
        &above
    };
    format!("The part stands under: {above}\n\n{shown}")
}

pub fn names(heads: &[String], shown: &str, known: &[(String, Sort)]) -> Sheet {
    let words: Vec<&str> = Sort::NAMED.iter().map(|sort| sort.word()).collect();
    let cells = [
        text(),
        one(&words),
        json!({"type": "array", "items": text()}),
    ];
    let told = known
        .iter()
        .map(|(name, sort)| format!("\n{name} ({})", sort.word()));
    let told: String = told.collect();
    let known = if told.is_empty() {
        String::new()
    } else {
        format!("\n\nAlready in the reference book, use the same names:{told}")
    };
    let about = format!(
        "{COMPACT} [[\"Anna Berg\",\"person\",[\"Anna\",\"the baker\"]],[\"Rivertown\",\"place\",[]]]"
    );
    Sheet {
        words: under(heads, shown) + &known,
        form: Form::default().rows("entries", vec![row(&cells)], &about),
        length: 1500,
    }
}

pub fn facts(heads: &[String], shown: &str, count: usize, here: &[(String, Sort)]) -> Sheet {
    let kinds = Sort::NAMED.iter().filter_map(|sort| {
        let own = here.iter().filter(|(_, own)| own == sort);
        let own: Vec<&str> = own.map(|(name, _)| name.as_str()).collect();
        let slots: Vec<&str> = sort.asked().iter().map(|slot| Slot::word(*slot)).collect();
        let cells = [number(count), one(&own), one(&slots), text()];
        (!own.is_empty()).then(|| row(&cells))
    });
    let told = here
        .iter()
        .map(|(name, sort)| format!("\n{name} ({})", sort.word()));
    let told: String = told.collect();
    let about = format!(
        "{COMPACT} [[2,\"Anna Berg\",\"looks\",\"grey hair\"],[2,\"Anna Berg\",\"age\",\"forty\"]]"
    );
    Sheet {
        words: format!("{}\n\nThe entries:{told}", under(heads, shown)),
        form: Form::default().rows("facts", kinds.collect(), &about),
        length: 3500,
    }
}

pub fn story(heads: &[String], shown: &str, count: usize) -> Sheet {
    let sorts = Sort::ALL.iter().filter(|sort| !Sort::NAMED.contains(sort));
    let sorts = sorts.filter(|sort| **sort != Sort::World);
    let words: Vec<&str> = sorts.map(|sort| sort.word()).collect();
    let cells = [number(count), one(&words), text()];
    let about = format!("{COMPACT} [[4,\"rule\",\"nobody may fish on Sundays\"]]");
    Sheet {
        words: under(heads, shown),
        form: Form::default().rows("found", vec![row(&cells)], &about),
        length: 2000,
    }
}

pub fn course(heads: &[String], shown: &str, count: usize) -> Sheet {
    let words = ["happens", "is", "before", "remark"];
    let cells = [number(count), one(&words), text()];
    let about = format!(
        "{COMPACT} [[1,\"is\",\"the bakery is cold\"],[2,\"happens\",\"Anna opens the oven\"]]"
    );
    Sheet {
        words: under(heads, shown),
        form: Form::default().rows("steps", vec![row(&cells)], &about),
        length: 2000,
    }
}

fn judged(pairs: &[String], ways: &[&str], name: &str, about: &str) -> Sheet {
    let cells = [number(pairs.len()), one(ways)];
    Sheet {
        words: pairs.join("\n\n"),
        form: Form::default().rows(name, vec![row(&cells)], &format!("{COMPACT} {about}")),
        length: 400,
    }
}

pub fn same(pairs: &[String]) -> Sheet {
    let about = "[[1,\"two\"],[2,\"same\"]]";
    judged(pairs, &["same", "two"], "pairs", about)
}

pub fn doubts(pairs: &[String]) -> Sheet {
    let about = "[[1,\"fine\"],[2,\"clash\"]]";
    judged(pairs, &["fine", "clash"], "doubts", about)
}

pub fn read(answer: &str, name: &str) -> Option<Vec<Vec<Value>>> {
    let whole = crate::ask::read(answer).and_then(|value| value[name].as_array().cloned());
    let rows = whole.or_else(|| {
        let from = answer.find('[')?;
        let mut ends = answer.rmatch_indices(']').map(|(at, _)| at + 1);
        ends.find_map(|end| {
            let text = format!("{}]", answer.get(from..end)?);
            serde_json::from_str::<Vec<Value>>(&text).ok()
        })
    })?;
    let rows = rows.into_iter().filter_map(|row| match row {
        Value::Array(cells) => Some(cells),
        _ => None,
    });
    Some(rows.collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows_are_read_also_when_the_answer_was_cut_off() {
        let whole = read("{\"facts\": [[1, \"a\"], [2, \"b\"]]}", "facts").unwrap();
        assert_eq!(whole.len(), 2);
        let cut = read("{\"facts\": [[1, \"a\", [\"x\"]], [2, \"b", "facts").unwrap();
        assert_eq!(cut, [vec![json!(1), json!("a"), json!(["x"])]]);
        assert_eq!(read("{\"facts\": []}", "facts").unwrap().len(), 0);
        assert_eq!(read("I can not do that.", "facts"), None);
        assert_eq!(read("{\"facts\": [", "facts"), None);
    }

    #[test]
    fn each_kind_has_only_its_own_boxes() {
        let here = [
            ("Ilse".to_owned(), Sort::Person),
            ("Verrin".to_owned(), Sort::Place),
        ];
        let sheet = facts(&[], "[1] Ilse is in Verrin.", 1, &here);
        let schema = sheet.form.schema();
        let kinds = schema["properties"]["facts"]["items"]["anyOf"]
            .as_array()
            .unwrap();
        assert_eq!(kinds.len(), 2);
        assert_eq!(kinds[1]["prefixItems"][1]["enum"], json!(["Verrin"]));
        let slots = kinds[1]["prefixItems"][2]["enum"].as_array().unwrap();
        assert!(!slots.contains(&json!("age")));
        assert!(sheet.words.contains("Ilse (person)\nVerrin (place)"));
    }
}
