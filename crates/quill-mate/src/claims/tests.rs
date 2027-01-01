use super::*;
use quill_book::notes::{Kind, Note};
use quill_book::samples::book as small;
use serde_json::json;

const TEXT: &str = "Mara put the pot on the fire. Water boils at *eighty* degrees, she said, and \
it was not far from that.\n\nThe tide came twice a day, and the gulls of Aldmoor slept on one \
leg. Rook the smith filed the iron nail.";

fn with_world() -> Book {
    let mut book = small();
    let note = Note::new(
        Kind::Place,
        "Aldmoor",
        "A harbour where the gulls can speak.",
    );
    book.note(note);
    book.genre.main = "epic fantasy".into();
    book
}

fn entry(quote: &str, claim: &str, topic: &str) -> Value {
    json!({"quote": quote, "claim": claim, "holds in": "the real world", "topic": topic})
}

fn water() -> Value {
    entry(
        "Water boils at eighty degrees",
        "Water boils at eighty degrees.",
        "Boiling point",
    )
}

fn tide() -> Value {
    entry(
        "The tide came twice a day",
        "The tide comes twice a day.",
        "\u{201c}Tide.\u{201d}",
    )
}

fn page(title: &str, text: &str) -> Result<Option<Page>, String> {
    Ok(Some(Page {
        title: title.into(),
        text: text.into(),
        link: format!("https://en.wikipedia.org/wiki/{title}"),
    }))
}

fn chosen(rows: &[Value]) -> Claims {
    let mut claims = Claims::new(&with_world(), TEXT);
    claims.hear(Some(&json!({ "facts": rows })));
    claims
}

fn topics(claims: &Claims) -> Vec<&str> {
    claims.all().iter().map(|own| own.topic.as_str()).collect()
}

#[test]
fn the_model_hears_what_belongs_to_the_story() {
    let claims = Claims::new(&with_world(), TEXT);
    let words = claims.ask().unwrap().words;
    for part in [
        "Genre of the novel: epic fantasy.",
        "Names of this story: ",
        "Mara",
        "- Aldmoor: A harbour where the gulls can speak.",
        "Water boils at eighty degrees",
    ] {
        assert!(words.contains(part), "{part}\n{words}");
    }
    let empty = Claims::new(&with_world(), " \n\n");
    assert_eq!((empty.stage(), empty.ask()), (Stage::Over, None));
}

#[test]
fn only_what_stands_in_the_text_and_is_not_made_up_is_named() {
    let mut story = entry(
        "the gulls slept on one leg",
        "Gulls sleep on one leg.",
        "Gull",
    );
    story["holds in"] = "this story".into();
    let claims = chosen(&[
        tide(),
        entry("The river froze over", "Rivers freeze over.", "River"),
        entry(
            "the gulls of Aldmoor",
            "Gulls can speak.",
            "Gulls of Aldmoor",
        ),
        entry("Mara put the pot on the fire", "Mara has a pot.", "Mara"),
        entry("filed the iron nail", "Whales are large.", "Whale"),
        entry(
            "filed the iron nail",
            "A nail is iron.",
            "How do people make a good iron nail",
        ),
        entry("filed the iron nail", "A nail is iron.", "Is it iron?"),
        story,
        water(),
        water(),
    ]);
    assert_eq!(topics(&claims), ["Boiling point", "Tide"]);
    let own = &claims.all()[0];
    assert_eq!(&TEXT[own.at.clone()], "Water boils at *eighty* degrees");
    assert_eq!(own.quote, "Water boils at eighty degrees");
    assert!(own.is_on && own.verdict == Verdict::Open);
    assert_eq!(claims.stage(), Stage::Choosing);
    assert!(claims.ask().is_none());
}

#[test]
fn a_statement_that_was_corrected_is_not_taken_over() {
    let better = entry(
        "Water boils at eighty degrees",
        "Water boils at 100 degrees at sea level.",
        "Boiling point",
    );
    let other = entry("filed the iron nail", "The nail is not iron.", "Nail");
    let kept = entry(
        "The tide came twice a day",
        "The tide came twice a day.",
        "Tide",
    );
    let claims = chosen(&[better, kept, other]);
    let told: Vec<&str> = claims.all().iter().map(|own| own.claim.as_str()).collect();
    assert_eq!(
        told,
        [
            "Water boils at eighty degrees, she said, and it was not far from that.",
            "The tide came twice a day.",
            "Rook the smith filed the iron nail.",
        ]
    );
}

#[test]
fn a_statement_that_lost_its_not_is_not_taken_over() {
    let text = "Beeswax burns without any light at all.";
    let mut claims = Claims::new(&with_world(), text);
    let own = entry(text, "Beeswax burns with light.", "Beeswax");
    claims.hear(Some(&json!({ "facts": [own] })));
    assert_eq!(claims.all()[0].claim, text);
}

#[test]
fn what_a_page_of_the_world_explains_is_left_out() {
    let gulls = entry(
        "the gulls of Aldmoor slept on one leg",
        "Gulls sleep on one leg.",
        "Gull",
    );
    let changed = entry(
        "The tide comes twice a day",
        "The tide comes twice a day.",
        "Tide",
    );
    let claims = chosen(&[gulls, changed]);
    assert_eq!(topics(&claims), ["Tide"]);
    assert!(
        claims.all()[0]
            .quote
            .starts_with("The tide came twice a day, and")
    );
}

#[test]
fn nothing_is_asked_for_but_the_ticked_topics() {
    let nail = entry("filed the iron nail", "Nails are made of iron.", "Nail");
    let mut claims = chosen(&[water(), tide(), nail]);
    claims.tick(0);
    claims.name(1, "  Tides ".into());
    claims.name(2, "Tides".into());
    assert_eq!(claims.topics(), ["Tides"]);
    claims.found("Tides", &page("Tide", "Early."));
    assert_eq!(claims.stage(), Stage::Choosing);
    assert_eq!(claims.look_up(), ["Tides"]);
    assert!(claims.look_up().is_empty());
    assert_eq!((claims.stage(), claims.count()), (Stage::Looking, (0, 1)));
    claims.found("Boiling point", &page("Boiling point", "Hot."));
    assert_eq!(claims.count(), (0, 1));
    claims.found(
        "Tides",
        &page("Tide", "Most coasts have a high tide twice a day."),
    );
    assert_eq!((claims.stage(), claims.count()), (Stage::Comparing, (1, 2)));
    let mut none = chosen(&[tide()]);
    none.tick(0);
    assert!(none.look_up().is_empty() && none.stage() == Stage::Choosing);
}

#[test]
fn a_second_check_keeps_the_topics_and_the_articles() {
    let mut old = chosen(&[tide(), water()]);
    old.name(0, "Water".into());
    old.tick(1);
    assert_eq!(old.look_up(), ["Water"]);
    old.found("Water", &page("Water", "Water boils at 100 degrees."));
    let again = || {
        let mut claims = Claims::new(&with_world(), TEXT).after(&old);
        claims.hear(Some(&json!({ "facts": [water(), tide()] })));
        claims
    };
    let mut claims = again();
    assert_eq!(topics(&claims), ["Water", "Tide"]);
    let ticked: Vec<bool> = claims.all().iter().map(|own| own.is_on).collect();
    assert_eq!(ticked, [true, false]);
    assert!(claims.look_up().is_empty());
    assert_eq!((claims.stage(), claims.count()), (Stage::Comparing, (0, 1)));
    let mut claims = again();
    claims.tick(1);
    assert_eq!(claims.look_up(), ["Tide"]);
    assert_eq!((claims.stage(), claims.count()), (Stage::Looking, (1, 2)));
}

#[test]
fn the_article_has_to_say_what_is_shown() {
    let nail = entry("filed the iron nail", "Nails are made of iron.", "Nail");
    let mut claims = chosen(&[water(), tide(), nail]);
    claims.look_up();
    let text = "The boiling point is a temperature. At sea level water boils at 100 \u{b0}C.";
    claims.found("Boiling point", &page("Boiling point", text));
    claims.found(
        "Tide",
        &page("Tide", "Most coasts have a high tide twice a day."),
    );
    claims.found("Nail", &Ok(None));
    let words = claims.ask().unwrap().words;
    let line = "At sea level water boils at 100 \u{b0}C.";
    assert!(words.contains(&format!(
        "The lines of the article \"Boiling point\":\n[1] {line}\n\nNovel: Water boils at eighty"
    )));
    assert!(words.ends_with("Only these words of it count: Water boils at eighty degrees"));
    assert!(!words.contains("gulls"));
    claims.hear(Some(&json!({
        "line": "1",
        "why": "It is 100 degrees.",
        "answer": "something else",
    })));
    claims.hear(Some(
        &json!({"line": "none", "why": "x", "answer": "the same"}),
    ));
    let all = claims.all();
    assert_eq!(all[0].verdict, Verdict::Differs);
    assert_eq!(
        (all[0].says.as_str(), all[0].why.as_str()),
        (line, "It is 100 degrees.")
    );
    assert_eq!(all[1].verdict, Verdict::Silent);
    assert!(all[1].says.is_empty() && all[1].why.is_empty());
    assert_eq!(all[2].verdict, Verdict::Missing);
    assert_eq!(claims.stage(), Stage::Over);
}

#[test]
fn a_line_has_to_speak_about_the_statement() {
    let verdict = |text: &str, line: &str, why: &str| {
        let mut claims = chosen(&[water()]);
        claims.look_up();
        claims.found("Boiling point", &page("Boiling point", text));
        claims.hear(Some(
            &json!({"line": line, "why": why, "answer": "the same"}),
        ));
        claims.all()[0].verdict.clone()
    };
    let other = "Water is used in 20 kinds of engines.";
    assert_eq!(verdict(other, "1", "x"), Verdict::Silent);
    let hot = "Water boils when it is hot enough.";
    assert_eq!(verdict(hot, "1", "x"), Verdict::Silent);
    let hundred = "Water boils at 100 degrees.";
    assert_eq!(verdict(hundred, "1", "x"), Verdict::Agrees);
    assert_eq!(verdict(hundred, "none", "x"), Verdict::Silent);
    let why = "The line says that water boils at 100 degrees.";
    assert_eq!(verdict(hundred, "none", why), Verdict::Agrees);
}

#[test]
fn a_lost_answer_does_not_stop_the_others() {
    let mut claims = chosen(&[water(), tide()]);
    claims.look_up();
    claims.found("Boiling point", &Err("Wikipedia can not be reached".into()));
    claims.found(
        "Tide",
        &page("Tide", "Most coasts have a high tide twice a day."),
    );
    claims.hear(None);
    assert_eq!(claims.stage(), Stage::Comparing);
    claims.hear(None);
    assert_eq!(claims.stage(), Stage::Over);
    let failed = |own: &Claim| matches!(own.verdict, Verdict::Failed(_));
    assert!(claims.all().iter().all(failed));
}

#[test]
fn six_claims_are_spread_over_a_long_text() {
    let part = |number: usize| {
        let first = format!("The {number}th ship had {number} masts and a keel of oak. ");
        let second = format!("The {number}th horse had {number} legs and a tail. ");
        format!("{first}{second}{}", "Rain. ".repeat(880))
    };
    let of = |many: usize| {
        let text: Vec<String> = (1..=many).map(part).collect();
        let mut claims = Claims::new(&with_world(), &text.join("\n\n"));
        while claims.stage() == Stage::Naming {
            let number = claims.count().0 + 1;
            let rows = [("ship", "masts"), ("horse", "legs")].map(|(own, what)| {
                let quote = format!("The {number}th {own} had {number} {what}");
                entry(&quote, &quote, own)
            });
            claims.hear(Some(&json!({ "facts": rows })));
        }
        (claims.all().len(), claims.unread())
    };
    assert_eq!(of(1), (2, 0));
    assert_eq!(of(4), (6, 0));
    assert_eq!(of(8), (6, 2));
}

#[test]
fn what_was_cleared_is_not_named_again() {
    let mut book = with_world();
    book.cleared.add(Right {
        quote: "the tide came twice a day".into(),
        topic: "Tide".into(),
        ..Right::default()
    });
    let mut claims = Claims::new(&book, TEXT);
    claims.hear(Some(&json!({"facts": [tide(), water()]})));
    assert_eq!(topics(&claims), ["Boiling point"]);
}
