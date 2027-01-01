use super::*;
use crate::play::{Play, Way};
use crate::proof::real::asked;
use quill_book::chance::Chance;
use quill_book::notes::{Kind, Note};
use quill_book::samples::book as small;

const TEXT: &str = "Mara put the pot on the fire. In the harbour the tide had gone out. It came \
twice a day, as it did on most coasts, and the gulls of Aldmoor told everybody when it turned.\n\n\
\u{201c}The sea rises because of the wind,\u{201d} said Jem. \u{201c}My aunt says so. The moon \
has nothing to do with it.\u{201d}\n\n\
Mara laughed and threw salt into the water. Table salt is made of sodium and iron, the teacher \
had told her, and people have used it for thousands of years to keep food from going bad. She \
liked Jem's red scarf. Then she carried the soup to the door, and the rain began.";

type Planted = (&'static [&'static str], Verdict);

const SEA: [Planted; 5] = [
    (&["twice a day"], Verdict::Agrees),
    (&["because of the wind"], Verdict::Differs),
    (&["nothing to do"], Verdict::Differs),
    (&["sodium and iron"], Verdict::Differs),
    (&["going bad"], Verdict::Agrees),
];
const WALL: &str = "The harbour master wrote it on the wall every morning. At new moon and at \
full moon the tide was at its highest. \u{201c}The sun has no part in it,\u{201d} he said. \
\u{201c}Only the moon pulls at the sea.\u{201d} He had once sailed to the Bay of Fundy, where the \
highest tides of the world came in.\n\n\
Jem sat on the sacks of salt. One litre of sea water held a hundred and twenty grams of it, the \
merchant claimed. Too much salt was bad for people whose blood pressure was high, so Mara took \
only a pinch. \u{201c}The legions of Rome got their pay in salt,\u{201d} said Jem, and ate his \
bread.";
const BOARD: [Planted; 6] = [
    (&["full moon"], Verdict::Agrees),
    (&["sun has no part", "Only the moon"], Verdict::Differs),
    (&["highest tides"], Verdict::Agrees),
    (&["twenty grams"], Verdict::Differs),
    (&["blood pressure"], Verdict::Agrees),
    (&["legions"], Verdict::Differs),
];

fn page(topic: &str) -> Option<Page> {
    let folder = std::env::var("QUILL_PAGES").unwrap();
    let topic = topic.to_lowercase();
    let is_about = |all: &[&str]| all.iter().any(|own| topic.contains(own));
    let name = if is_about(&["tid", "fundy", "moon"]) {
        "Tide"
    } else if is_about(&["salt", "sea", "legion", "roman"]) {
        "Salt"
    } else {
        return None;
    };
    let text = std::fs::read_to_string(format!("{folder}/{name}.txt")).unwrap();
    Some(Page {
        title: name.into(),
        text,
        link: String::new(),
    })
}

fn run(text: &str, planted: &[Planted]) {
    let mut book = small();
    let gulls = "A harbour town. The gulls can speak there.";
    book.note(Note::new(Kind::Place, "Aldmoor", gulls));
    book.genre.main = "epic fantasy".into();
    let mut play = Play::new(book.clone(), Way::default(), Chance::from(3));
    let mut claims = Claims::new(&book, text);
    while claims.stage() != Stage::Over {
        if let Some(errand) = claims.ask() {
            let value = asked(&mut play, errand);
            claims.hear(Some(&value).filter(|value| value.is_object()));
        } else {
            for topic in claims.look_up() {
                claims.found(&topic, &Ok(page(&topic)));
            }
        }
    }
    let (mut right, mut wrong, mut open) = (0, 0, 0);
    for own in claims.all() {
        let of = |text: &str| {
            let is_in = |(words, _): &&Planted| words.iter().any(|word| text.contains(word));
            planted.iter().find(is_in)
        };
        let known = of(&own.quote).or_else(|| of(&own.sentence));
        let told = match known {
            Some((_, verdict)) if *verdict == own.verdict => {
                right += 1;
                "RIGHT"
            }
            Some(_) if matches!(own.verdict, Verdict::Agrees | Verdict::Differs) => {
                wrong += 1;
                "WRONG"
            }
            Some(_) => {
                open += 1;
                "OPEN"
            }
            None => "NOT PLANTED",
        };
        println!(
            "{told} {:?}: \"{}\" / {} / topic {} / \"{}\" / {}",
            own.verdict, own.quote, own.claim, own.topic, own.says, own.why
        );
    }
    println!(
        "named {}, right {right}, wrong {wrong}, not found {open}, of {} planted",
        claims.all().len(),
        planted.len()
    );
}

#[test]
#[ignore = "needs a model at QUILL_MODEL_AT and the articles Tide and Salt in QUILL_PAGES"]
fn claims_are_named_and_compared() {
    run(TEXT, &SEA);
    run(WALL, &BOARD);
}
