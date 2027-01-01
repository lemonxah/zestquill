use super::*;
use crate::pads::Paper;
use crate::proof::{Act as Check, Fact, WIKIPEDIA};
use quill_files::Wiki;
use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Write};
use std::net::{Ipv4Addr, TcpListener};
use std::sync::mpsc::{Receiver, channel};

const DRAFT: &str = "Mara hung the pot over the fire. Water boils at eighty degrees, she said. \
The tide came twice a day, and the salt in the barrel kept the fish from going bad.\n\n\
\u{201c}A horse sleeps on its feet,\u{201d} said Jem. \u{201c}I do not.\u{201d}";
const CLAIMS: [(&str, &str, &str); 4] = [
    (
        "Water boils at eighty degrees",
        "Water boils at eighty degrees.",
        "Boiling point",
    ),
    (
        "The tide came twice a day",
        "The tide comes twice a day.",
        "Tide",
    ),
    (
        "the salt in the barrel kept the fish from going bad",
        "Salt keeps fish from going bad.",
        "Salting fish",
    ),
    (
        "A horse sleeps on its feet",
        "Horses sleep on their feet.",
        "Horse",
    ),
];
const PAGES: [(&str, &str); 3] = [
    (
        "Boiling point",
        "The boiling point is the temperature at which a liquid turns to vapour. Water boils at 100 degrees at sea level.",
    ),
    (
        "Tide",
        "Tides are the rise and fall of the sea. Most places have two high tides and two low tides every day.",
    ),
    (
        "Horse",
        "The horse is a large animal with one toe on every foot. It is kept in many lands.",
    ),
];

fn library() -> (Wiki, Receiver<String>) {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let port = listener.local_addr().unwrap().port();
    let (tell, told) = channel();
    std::thread::spawn(move || {
        for mut stream in listener.incoming().map_while(Result::ok) {
            let mut line = String::new();
            BufReader::new(&stream).read_line(&mut line).unwrap();
            let part = |name: &str| {
                let own = line
                    .split(['?', '&', ' '])
                    .find_map(|own| own.strip_prefix(name));
                own.unwrap_or_default()
                    .replace("%20", " ")
                    .replace('+', " ")
            };
            let (topic, id, own) = (part("srsearch="), part("pageids="), part("titles="));
            let page = |place: Option<usize>| {
                let (title, text) = place.map_or((own.as_str(), ""), |place| PAGES[place]);
                json!({"query": {"pages": [{"title": title, "extract": text}]}})
            };
            let body = if !own.is_empty() {
                page(PAGES.iter().position(|(title, _)| *title == own))
            } else if id.is_empty() {
                let place = PAGES.iter().position(|(title, _)| *title == topic);
                let found = place.map(|place| json!({"title": topic, "pageid": place + 1}));
                json!({"query": {"search": Vec::from_iter(found)}})
            } else {
                page(Some(id.parse::<usize>().unwrap() - 1))
            };
            let body = body.to_string();
            let length = body.len();
            let _ = write!(
                stream,
                "HTTP/1.1 200 OK\r\nContent-Length: {length}\r\nConnection: close\r\n\r\n{body}"
            );
            let asked = if !own.is_empty() {
                format!("title {own}")
            } else if id.is_empty() {
                topic
            } else {
                format!("page {id}")
            };
            if tell.send(asked).is_err() {
                return;
            }
        }
    });
    (Wiki::near(port), told)
}

fn named(rows: &[(&str, &str, &str)]) -> Value {
    let rows = rows.iter().map(|(quote, claim, topic)| {
        json!({"quote": quote, "claim": claim, "holds in": "the real world", "topic": topic})
    });
    json!({ "facts": rows.collect::<Vec<_>>() })
}

fn compared(why: &str, answer: &str) -> Value {
    json!({"line": "1", "why": why, "answer": answer})
}

impl Rig {
    fn with_fact_pad() -> (Self, Paper) {
        let mut rig = Self::with_lore();
        rig.follow(Command::NewPad);
        rig.write(DRAFT);
        let pad = rig.book().pads[0].id;
        rig.settle();
        (rig, Paper::Pad(pad))
    }

    fn fact(&mut self, fact: Fact) {
        self.follow(Command::Check(Check::Facts(fact)));
    }

    fn with_topics() -> (Self, Paper) {
        let (mut rig, paper) = Self::with_fact_pad();
        rig.app.play_on_paper();
        rig.app.settings.is_looking_up = true;
        rig.tell(Message::ChecksAt(560.0));
        rig.fact(Fact::Here);
        let question = rig.check_asked();
        rig.checked(&question, &named(&CLAIMS));
        (rig, paper)
    }

    fn until_told(&mut self, text: &str) {
        for _ in 0..400 {
            if self.tells(text) {
                return;
            }
            std::thread::sleep(Duration::from_millis(5));
            while let Ok(message) = self.news.try_recv() {
                self.tell(message);
            }
        }
        panic!("{text} is not told");
    }

    fn quote_places(&self) -> Vec<Rectangle> {
        let quote = |own: &(&str, &str, &str)| self.place_of(&format!("\u{201c}{}\u{201d}", own.0));
        CLAIMS.iter().map(quote).collect()
    }
}

#[test]
fn the_first_press_explains_and_sends_nothing() {
    let (mut rig, paper) = Rig::with_fact_pad();
    let (wiki, asked) = library();
    rig.app.wiki = wiki;
    rig.app.play_on_paper();
    rig.click("Check");
    rig.click("Check facts");
    assert!(rig.tells(WIKIPEDIA) && rig.app.check_of(paper).is_none());
    rig.show("facts-first");
    rig.click("Cancel");
    assert!(rig.app.popup.is_none() && !rig.app.settings.is_looking_up);
    assert!(rig.app.play_asked().is_none());
    rig.fact(Fact::Here);
    rig.click("Switch on");
    assert!(rig.app.popup.is_none() && rig.app.settings.is_looking_up);
    assert!(rig.tells("Looks for facts in part 1 of 1"));
    rig.show("facts-reads");
    let question = rig.check_asked();
    assert!(question.words.contains("Names of this story:"));
    rig.checked(&question, &named(&CLAIMS));
    assert!(rig.app.play_asked().is_none());
    assert!(rig.tells("Choose what to look up") && rig.tells("4 chosen"));
    rig.hear();
    assert!(asked.try_recv().is_err());
    rig.follow(Command::Settings);
    rig.show("facts-settings");
    rig.click(WIKIPEDIA);
    assert!(!rig.app.settings.is_looking_up && rig.app.popup.is_some());
    rig.tell(Message::Close);
    rig.fact(Fact::LookUp);
    rig.hear();
    assert!(asked.try_recv().is_err() && rig.tells("Choose what to look up"));
    assert!(rig.tells("\u{201c}Look things up on Wikipedia\u{201d} is off in the settings."));
}

#[test]
fn only_ticked_topics_are_looked_up_and_then_compared() {
    let (mut rig, paper) = Rig::with_topics();
    let (wiki, asked) = library();
    rig.app.wiki = wiki;
    rig.show("facts-choose");
    let first = rig.quote_places();
    let button = rig.place_of("Look up");
    rig.fact(Fact::Tick(3));
    assert!(rig.tells("3 chosen"));
    rig.fact(Fact::Topic(2, "  ".into()));
    rig.fact(Fact::Topic(2, "Salt\nfish".into()));
    assert_eq!(rig.quote_places(), first);
    rig.click("Look up");
    assert!(rig.tells("Looks up topic 1 of 3"));
    assert_eq!(rig.quote_places(), first);
    rig.show("facts-looks");
    rig.until_told("Compares article 1 of 2");
    assert_eq!(rig.place_of("Stop").y, button.y);
    let sent: Vec<String> = asked.try_iter().collect();
    assert_eq!(
        sent,
        [
            "title Boiling point",
            "title Tide",
            "title Salt fish",
            "Salt fish"
        ]
    );
    for (words, why, answer) in [
        (
            "[1] Water boils at 100 degrees at sea level.",
            "The article names 100 degrees, the text names eighty.",
            "something else",
        ),
        (
            "[1] Most places have two high tides and two low tides every day.",
            "Twice a day in both.",
            "the same",
        ),
    ] {
        let question = rig.check_asked();
        assert!(question.words.contains(words), "{}", question.words);
        rig.checked(&question, &compared(why, answer));
        assert_eq!(rig.quote_places(), first);
    }
    assert!(rig.app.play_asked().is_none());
    for text in [
        "Compared",
        "1 differs",
        "differs",
        "agrees",
        "not found",
        "left out",
        "There is no article about \u{201c}Salt fish\u{201d}.",
        "Boiling point: \u{201c}Water boils at 100 degrees at sea level.\u{201d}",
    ] {
        assert!(rig.tells(text), "{text}");
    }
    assert_eq!(rig.quote_places(), first);
    rig.show("facts-done");
    rig.tell(Message::Shade(Shade::Light));
    rig.show("facts-light");
    rig.follow(Command::Check(Check::Show(0)));
    let page = rig.project().sought(paper).1;
    assert_eq!(page.selected(), CLAIMS[0].0);
    rig.click("Not a mistake");
    assert!(!rig.tells("differs") && rig.book().cleared.right[0].topic == "Boiling point");
    rig.follow(Command::Check(Check::Again));
    let question = rig.check_asked();
    rig.checked(&question, &named(&CLAIMS));
    assert!(rig.tells("2 chosen"));
    rig.click("Look up");
    rig.until_told("Compares article 1 of 1");
    let sent: Vec<String> = asked.try_iter().collect();
    assert_eq!(sent, ["title Salt fish", "Salt fish"]);
    assert_eq!(rig.book().pads[0].text, DRAFT);
}

#[test]
fn a_private_book_and_a_missing_model_look_nothing_up() {
    let (mut rig, paper) = Rig::with_fact_pad();
    let (wiki, asked) = library();
    rig.app.wiki = wiki;
    rig.project().change(|book| book.is_private = true);
    rig.fact(Fact::Here);
    assert!(rig.tells("This book is kept on this computer, so nothing is looked up"));
    assert!(rig.app.popup.is_none());
    rig.project().change(|book| book.is_private = false);
    rig.fact(Fact::Allow);
    assert!(rig.app.check_of(paper).is_none());
    assert!(rig.tells("A model is needed to check facts. \u{201c}Who writes\u{201d} offers one."));
    rig.app.play_on_paper();
    rig.fact(Fact::Here);
    let question = rig.check_asked();
    rig.checked(&question, &named(&CLAIMS[..1]));
    rig.project().change(|book| book.is_private = true);
    rig.fact(Fact::LookUp);
    rig.hear();
    assert!(asked.try_recv().is_err() && rig.tells("Choose what to look up"));
}

#[test]
fn a_look_up_can_be_stopped_and_a_lost_connection_is_told() {
    let (mut rig, paper) = Rig::with_topics();
    rig.fact(Fact::LookUp);
    rig.follow(Command::Check(Check::Stop));
    assert!(rig.tells("Stopped"));
    rig.hear();
    assert!(rig.tells("Stopped") && rig.tells("not compared"));
    rig.follow(Command::Check(Check::Again));
    let question = rig.check_asked();
    rig.checked(&question, &named(&CLAIMS[..2]));
    rig.fact(Fact::LookUp);
    rig.until_told("Compared");
    assert!(rig.tells("no answer") && rig.tells("Wikipedia can not be reached"));
    rig.show("facts-lost");
    rig.follow(Command::Check(Check::Again));
    let question = rig.check_asked();
    rig.checked(&question, &json!({"facts": []}));
    assert!(rig.tells("none found") && rig.tells("Nothing was found that can be looked up."));
    rig.follow(Command::Check(Check::Here));
    assert!(rig.app.check_of(paper).unwrap().claims().is_none());
    rig.fact(Fact::Tick(0));
    rig.fact(Fact::LookUp);
}

#[test]
fn the_topics_have_room_at_every_size() {
    let (mut rig, paper) = Rig::with_topics();
    let Paper::Pad(pad) = paper else { return };
    rig.tell(Message::Beside(What::Pad(pad), true));
    let window = rig.app.window_of(What::Pad(pad)).unwrap();
    for (wide, high) in [(420.0, 520.0), (900.0, 700.0)] {
        rig.in_window(window, Message::Sized(window, Size::new(wide, high)));
        rig.picture_in(window, &format!("facts-own-{wide}"));
        assert!(rig.says_in(window, "Look up"));
    }
}
