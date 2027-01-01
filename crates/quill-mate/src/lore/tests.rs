use super::*;
use serde_json::json;

const TEXT: &str = "# The Marsh

A quiet fantasy with some mystery in it.

## People

### Ilse Marrow
She draws maps for whoever pays. She is thirty-four, thin and long-armed. She does not trust Corin.

### Corin Thale
Corin, called the Reeve, keeps order in Low Harrow. He limps.

## Rules
Maps are law. A sealed map is true in court.

## Later
Ilse is thirty-one when it begins. Then the Reeve finds the copy. Nobody has cleaned the bell for years.

The bread here is always grey and nobody complains about it.";

fn sources() -> Vec<Source> {
    let text = TEXT.replace("## Later", &format!("## Later\n{}", "\n".repeat(3)));
    vec![Source {
        name: "Notes".into(),
        text,
    }]
}

fn number(question: &Question, start: &str) -> usize {
    let lines = question.words.lines();
    let mut own = lines.filter_map(|line| line.trim_start_matches("## ").strip_prefix('['));
    let own = own.find_map(|line| {
        let (number, text) = line.split_once("] ")?;
        text.starts_with(start).then(|| number.parse().ok())?
    });
    own.unwrap_or(99)
}

fn stand_in(question: &Question) -> String {
    let at = |start: &str| number(question, start);
    let answer = if question.system == forms::NAMES {
        json!({"entries": [
            ["Ilse Marrow", "person", ["Ilse", "the queen"]],
            ["Corin Thale", "person", ["Corin", "the Reeve"]],
            ["Low Harrow", "place", []],
            ["Rook", "person", []],
            ["People", "group", []],
        ]})
    } else if question.system == forms::FACTS {
        json!({"facts": [
            [at("She draws"), "Ilse Marrow", "what", "draws maps for whoever pays"],
            [at("She is"), "Ilse Marrow", "age", "thirty-four"],
            [at("She is"), "Ilse Marrow", "looks", "thin and long-armed"],
            [at("She is"), "Ilse Marrow", "looks", "red hair"],
            [at("She does"), "Ilse Marrow", "relation", "does not trust Corin"],
            [at("She does"), "Ilse Marrow", "limit", "no box of a person"],
            [at("Corin, called"), "Corin Thale", "what", "keeps order in Low Harrow"],
            [at("He limps"), "Corin Thale", "looks", "limps"],
            [at("Ilse is"), "Ilse Marrow", "age", "thirty-one"],
            [77, "Ilse Marrow", "what", "nowhere"],
        ]})
    } else if question.system == forms::STORY {
        json!({"found": [
            [at("A quiet"), "genre", "quiet fantasy with mystery"],
            [at("Maps"), "rule", "maps are law"],
            [at("A sealed"), "rule", "a sealed map is true"],
            [at("Then the"), "event", "the Reeve finds the copy"],
        ]})
    } else {
        json!({"doubts": [], "pairs": []})
    };
    answer.to_string()
}

fn run(mut lore: Lore) -> Lore {
    let stage = Stage::default();
    let mut count = 0;
    while let Some(question) = lore.question(count, &stage) {
        lore.hear(&stand_in(&question));
        count += 1;
        assert!(count < 100);
    }
    assert!(lore.is_done());
    lore
}

fn by<'a>(lore: &'a Lore, name: &str) -> &'a Found {
    let mut found = lore.found().iter();
    found.find(|found| found.title().starts_with(name)).unwrap()
}

#[test]
fn a_text_becomes_entries_with_quotes() {
    let lore = run(Lore::new(sources()));
    let ilse = by(&lore, "Ilse Marrow");
    assert_eq!(ilse.others, ["Ilse"]);
    assert_eq!(ilse.text(Slot::What), "Draws maps for whoever pays.");
    let look = ilse.field(Slot::Look).unwrap();
    assert!(look.text.starts_with("Thin and long-armed."));
    let quote = spoken(look.facts[0].spot, &lore.sources);
    assert_eq!(quote, "She is thirty-four, thin and long-armed.");
    assert_eq!(ilse.text(Slot::Pronoun), "she");
    let tie = ilse.field(Slot::Tie).unwrap();
    assert_eq!(
        (tie.to.as_str(), tie.text.as_str()),
        ("Corin Thale", "Does not trust Corin.")
    );
    let corin = by(&lore, "Corin Thale");
    assert_eq!(corin.others, ["Corin", "the Reeve"]);
    assert_eq!(by(&lore, "Fantasy, mystery").sort, Sort::Genre);
    let rule = by(&lore, "Maps are law");
    assert_eq!(
        rule.text(Slot::What),
        "Maps are law. A sealed map is true in court."
    );
    assert_eq!(by(&lore, "Then the Reeve finds").sort, Sort::Point);
    assert_eq!(by(&lore, "Low Harrow").fields, []);
    assert_eq!(lore.found().len(), 6);
}

#[test]
fn what_is_not_in_the_text_is_not_taken() {
    let lore = run(Lore::new(sources()));
    let names: Vec<&str> = lore.found().iter().map(Found::title).collect();
    assert!(!names.contains(&"Rook") && !names.contains(&"People"));
    let texts = serde_json::to_string(lore.found()).unwrap();
    assert!(!texts.contains("red hair") && !texts.contains("nowhere"));
    assert!(!texts.contains("the queen"));
}

#[test]
fn two_ages_are_a_question_for_the_writer() {
    let lore = run(Lore::new(sources()));
    let age = by(&lore, "Ilse Marrow").field(Slot::Age).unwrap();
    let ways: Vec<&str> = age.ways.iter().map(|way| way.text.as_str()).collect();
    assert_eq!((age.text.as_str(), ways), ("", vec!["34", "31"]));
}

#[test]
fn paragraphs_without_an_entry_are_listed() {
    let lore = run(Lore::new(sources()));
    let open = lore.unsorted(lore.found());
    let open: Vec<String> = open
        .into_iter()
        .map(|spot| spoken(spot, &lore.sources))
        .collect();
    assert_eq!(
        open,
        [
            "Nobody has cleaned the bell for years.",
            "The bread here is always grey and nobody complains about it."
        ]
    );
}

#[test]
fn a_run_goes_on_after_a_stop() {
    let long =
        TEXT.replace("She draws", &"The tide comes in and goes out. ".repeat(120)) + "\n" + TEXT;
    let source = Source {
        name: "Long".into(),
        text: long,
    };
    let whole = run(Lore::new(vec![source.clone()]));
    let mut lore = Lore::new(vec![source]);
    for number in 0..5 {
        let question = lore.question(number, &Stage::default()).unwrap();
        lore.hear(&stand_in(&question));
    }
    let kept = serde_json::to_string(&lore).unwrap();
    let again: Lore = serde_json::from_str(&kept).unwrap();
    let again = again.checked();
    assert!(again.progress().0 > 0 && !again.is_done());
    assert_eq!(run(again).found(), whole.found());
}

#[test]
fn a_part_without_an_answer_is_left_out_and_told() {
    let mut lore = Lore::new(sources());
    let stage = Stage::default();
    for answer in ["no", "{\"entries\": 3}"] {
        assert!(lore.question(1, &stage).is_some());
        lore.hear(answer);
    }
    assert!(lore.is_done() && !lore.unread.is_empty());
    let ilse = by(&lore, "Ilse Marrow");
    assert!(ilse.text(Slot::What).starts_with("She draws maps"));
    let open = lore.unsorted(lore.found());
    assert!(lore.unread.iter().all(|spot| open.contains(spot)));
}

#[test]
fn headings_and_lists_are_read_without_a_model() {
    let mut lore = Lore::new(sources()).without_model();
    assert!(lore.is_done() && lore.question(1, &Stage::default()).is_none());
    let ilse = by(&lore, "Ilse Marrow");
    assert!(ilse.text(Slot::What).starts_with("She draws maps"));
    assert_eq!(by(&lore, "Maps are law").sort, Sort::Rule);
    let corin = by(&lore, "Corin Thale").id;
    lore.entry_mut(corin).unwrap().add(
        Slot::Tie,
        "Ilse Marrow",
        Fact {
            text: "Likes her.".into(),
            spot: Spot::default(),
        },
    );
    let ilse = by(&lore, "Ilse Marrow").id;
    lore.rename(ilse, "Ilse of Tarn");
    assert_eq!(
        by(&lore, "Corin").field(Slot::Tie).unwrap().to,
        "Ilse of Tarn"
    );
}

#[test]
fn the_limits_of_the_program_hold_here_too() {
    let mut lore = Lore::new(vec![Source {
        name: String::new(),
        text: "Pim is twelve years old. He carries lamps.\n\nThe register asks for name, sex and trade."
            .into(),
    }]);
    let question = lore.question(1, &Stage::default()).unwrap();
    assert!(question.words.contains("Pim") && !question.words.contains("register"));
    let mut lore = Lore::new(vec![Source {
        name: String::new(),
        text: "The register of the children asks for name, sex and trade.".into(),
    }]);
    assert!(lore.question(1, &Stage::default()).is_none() && lore.is_done());
    assert_eq!(lore.unsorted(lore.found()).len(), 1);
}

#[test]
fn two_names_are_joined_when_the_text_says_so() {
    let text = "The Grey Fox steals bread.\n\nMarta Venn sells it. Marta Venn is the Grey Fox.";
    let mut lore = Lore::new(vec![Source {
        name: String::new(),
        text: text.into(),
    }]);
    let stage = Stage::default();
    lore.question(1, &stage).unwrap();
    let names = json!({"entries": [
        ["The Grey Fox", "person", []],
        ["Marta Venn", "person", ["the Grey Fox"]],
    ]});
    lore.hear(&names.to_string());
    lore.question(2, &stage).unwrap();
    let facts = json!({"facts": [
        [1, "The Grey Fox", "what", "steals bread"],
        [2, "Marta Venn", "what", "sells it"],
    ]});
    lore.hear(&facts.to_string());
    lore.hear("{\"found\": []}");
    let question = lore.question(3, &stage).unwrap();
    assert_eq!(question.system, forms::SAME);
    assert!(question.words.contains("Marta Venn is the Grey Fox."));
    lore.hear("{\"pairs\": [[1, \"same\"]]}");
    if lore.question(4, &stage).is_some() {
        lore.hear("{\"doubts\": []}");
    }
    let [one] = lore.found() else {
        panic!("{:?}", lore.found());
    };
    assert_eq!(one.name, "Marta Venn");
    assert_eq!(one.others, ["The Grey Fox"]);
    assert_eq!(one.text(Slot::What), "Steals bread. Sells it.");
}

#[test]
fn a_question_about_two_names_without_an_answer_is_given_up() {
    let text = "The Grey Fox steals bread.\n\nMarta Venn sells it. Marta Venn is the Grey Fox.";
    let mut lore = Lore::new(vec![Source {
        name: String::new(),
        text: text.into(),
    }]);
    let names = json!({"entries": [
        ["The Grey Fox", "person", []],
        ["Marta Venn", "person", ["the Grey Fox"]],
    ]});
    let mut count = 0;
    while let Some(question) = lore.question(1, &Stage::default()) {
        let is_first = question.system == forms::NAMES;
        lore.hear(&if is_first {
            names.to_string()
        } else {
            "no".into()
        });
        count += 1;
        assert!(count < 20);
    }
    assert!(lore.is_done());
}

#[test]
fn an_open_paragraph_is_put_somewhere() {
    let mut lore = run(Lore::new(sources()));
    let open = lore.unsorted(lore.found());
    let new = lore.put(open[1], Sort::Rule);
    assert_eq!(
        lore.entry(new).unwrap().name,
        "The bread here is always grey and nobody"
    );
    assert_eq!(lore.unsorted(lore.found()), [open[0]]);
    lore.entry_mut(new).unwrap().fields.clear();
    let ilse = by(&lore, "Ilse Marrow").id;
    lore.put_to(open[1], ilse);
    assert!(
        by(&lore, "Ilse Marrow")
            .text(Slot::What)
            .ends_with("complains about it.")
    );
    let mut book = quill_book::Book::new("a");
    let taken = lore.take_over(&mut book);
    assert!(taken.new >= 6 && taken.open == 1);
}

#[test]
fn an_entry_of_another_kind_keeps_its_words() {
    let mut lore = run(Lore::new(sources()));
    let id = by(&lore, "Corin Thale").id;
    lore.turn(id, Sort::Thought);
    let mut book = quill_book::Book::new("a");
    lore.take_over(&mut book);
    let thought = "Corin Thale: Keeps order in Low Harrow. Limps.";
    assert_eq!(book.thoughts[0].text, thought);
    lore.entry_mut(id).unwrap().name.clear();
    lore.turn(id, Sort::Person);
    assert_eq!(
        lore.entry(id).unwrap().name,
        "Keeps order in Low Harrow. Limps"
    );
}

const LETTER: &str = "Dear Marta,

Greta mends nets. She is forty.

How it goes: a net is stolen. Greta asks the baker. They find Emil, who asks them for one more \
day. On the last morning the net hangs in the church. Why is it blue?

One rule for the whole book: nobody shouts.

Maybe you could hide a net in every picture.

Yours, Walter";

fn told_by(question: &Question) -> String {
    let answer = if question.system == forms::NAMES {
        json!({"entries": [
            ["Greta", "person", []],
            ["Emil", "person", []],
            ["Marta", "person", []],
            ["Walter", "person", []],
        ]})
    } else if question.system == forms::COURSE {
        json!({"steps": [
            [1, "happens", "a net is stolen"],
            [2, "is", "Greta asks the baker"],
            [3, "happens", "They find Emil, who asks them for one more day"],
            [3, "happens", "They find Emil."],
            [4, "happens", "Greta burns the boat."],
            [5, "remark", "Why is it blue?"],
            [4, "happens", "The net hangs in the church."],
        ]})
    } else if question.system == forms::FACTS {
        json!({"facts": [
            [1, "Greta", "what", "mends nets"],
            [2, "Greta", "age", "forty"],
            [5, "Emil", "relation", "asks Greta for one more day"],
        ]})
    } else {
        json!({"found": [], "pairs": [], "doubts": []})
    };
    answer.to_string()
}

#[test]
fn what_happens_becomes_points_in_their_order() {
    let mut lore = Lore::new(vec![Source {
        name: String::new(),
        text: LETTER.into(),
    }]);
    let mut asked = Vec::new();
    while let Some(question) = lore.question(1, &Stage::default()) {
        lore.hear(&told_by(&question));
        asked.push(question);
    }
    let courses = asked.iter().filter(|own| own.system == forms::COURSE);
    let courses: Vec<&str> = courses.map(|own| own.words.as_str()).collect();
    assert_eq!(courses.len(), 1);
    assert!(courses[0].contains("[1] How it goes") && !courses[0].contains("mends"));
    let later = asked.iter().filter(|own| own.system == forms::FACTS);
    assert!(
        later.clone().count() == 1
            && later
                .into_iter()
                .all(|own| !own.words.contains("Emil, who"))
    );
    let all = |sort: Sort| -> Vec<&str> {
        let own = lore.found().iter().filter(|found| found.sort == sort);
        own.map(|found| found.text(Slot::What)).collect()
    };
    let steps = [
        "A net is stolen.",
        "Greta asks the baker.",
        "They find Emil, who asks them for one more day.",
        "On the last morning the net hangs in the church.",
    ];
    assert_eq!(all(Sort::Point), steps);
    assert_eq!(all(Sort::Rule), ["Nobody shouts."]);
    assert_eq!(
        all(Sort::Thought),
        ["Maybe you could hide a net in every picture."]
    );
    assert!(by(&lore, "Emil").field(Slot::Tie).is_none());
    let names = lore.found().iter().map(Found::title);
    assert!(
        names
            .into_iter()
            .all(|name| name != "Marta" && name != "Walter")
    );
    assert_eq!(lore.unsorted(lore.found()), []);
}

#[test]
fn only_a_part_with_a_course_gets_the_question_for_it() {
    let mut lore = Lore::new(sources());
    let mut number = 0;
    while let Some(question) = lore.question(number, &Stage::default()) {
        assert!(question.system != forms::COURSE);
        lore.hear(&stand_in(&question));
        number += 1;
    }
}

#[test]
fn a_paragraph_that_mostly_describes_gives_no_points() {
    let text =
        "At the top lies the harbour. Then come the houses. Then the church. Greta waits there.";
    let mut lore = Lore::new(vec![Source {
        name: String::new(),
        text: text.into(),
    }]);
    lore.question(1, &Stage::default()).unwrap();
    lore.hear("{\"entries\": []}");
    let question = lore.question(2, &Stage::default()).unwrap();
    assert_eq!(question.system, forms::COURSE);
    let steps = json!({"steps": [
        [1, "is", "at the top lies the harbour"],
        [2, "is", "then come the houses"],
        [3, "is", "then the church"],
        [4, "happens", "Greta waits there"],
    ]});
    lore.hear(&steps.to_string());
    assert!(lore.found().iter().all(|found| found.sort != Sort::Point));
}

#[test]
fn the_topic_of_a_paragraph_is_who_they_are() {
    let text = "The Net Menders. I see them at night. Emil waits. Emil sings. Emil sits. Emil eats. \
They are led by Greta.";
    let mut lore = Lore::new(vec![Source {
        name: String::new(),
        text: text.into(),
    }]);
    lore.question(1, &Stage::default()).unwrap();
    let names = json!({"entries": [
        ["The Net Menders", "group", []],
        ["Greta", "person", []],
        ["Emil", "person", []],
    ]});
    lore.hear(&names.to_string());
    lore.question(2, &Stage::default()).unwrap();
    lore.hear("{\"facts\": [[1, \"The Net Menders\", \"leader\", \"Greta\"]]}");
    let found = by(&lore, "The Net Menders");
    let leader = found.field(Slot::Leader).unwrap();
    assert_eq!(
        spoken(leader.facts[0].spot, &lore.sources),
        "They are led by Greta."
    );
}
