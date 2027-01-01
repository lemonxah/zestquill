use super::*;
use serde_json::json;
use std::io::{BufRead, BufReader};
use std::net::{Ipv4Addr, TcpListener};
use std::sync::mpsc::{Receiver, channel};

fn serve(answer: impl Fn(&str) -> (u16, String) + Send + 'static) -> (Wiki, Receiver<String>) {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let port = listener.local_addr().unwrap().port();
    let (tell, told) = channel();
    std::thread::spawn(move || {
        for mut stream in listener.incoming().map_while(Result::ok) {
            let lines = BufReader::new(&stream).lines().map_while(Result::ok);
            let lines: Vec<String> = lines.take_while(|line| !line.is_empty()).collect();
            let (code, body) = answer(&lines[0]);
            let length = body.len();
            let _ = write!(
                stream,
                "HTTP/1.1 {code} X\r\nContent-Length: {length}\r\nConnection: close\r\n\r\n{body}"
            );
            if tell.send(lines.join("\n")).is_err() {
                return;
            }
        }
    });
    (Wiki::near(port), told)
}

fn found(rows: &[(u64, &str)]) -> String {
    let rows = rows.iter();
    let rows = rows.map(|(id, title)| json!({"ns": 0, "title": title, "pageid": id}));
    json!({"query": {"search": rows.collect::<Vec<_>>()}}).to_string()
}

fn page(title: &str, text: &str) -> String {
    json!({"query": {"pages": [{"pageid": 1, "title": title, "extract": text}]}}).to_string()
}

#[test]
fn only_the_topic_is_sent() {
    let (wiki, asked) = serve(|line| {
        let body = if line.contains("list=search") {
            found(&[(7, "List of tides"), (9, "Tide (river & sea)")])
        } else {
            page("Tide (river & sea)", "Tides are the rise of the sea.")
        };
        (200, body)
    });
    let told = wiki.look("en-GB", "  Tide &\n titles=x ").unwrap().unwrap();
    assert_eq!(told.text, "Tides are the rise of the sea.");
    assert_eq!(
        told.link,
        "https://en.wikipedia.org/wiki/Tide_(river_%26_sea)"
    );
    let asked: Vec<String> = asked.try_iter().collect();
    let first = "GET /w/api.php?action=query&format=json&formatversion=2&list=search&srnamespace=0&srlimit=5&srprop=redirecttitle&srsearch=Tide+%26+titles%3Dx HTTP/1.1";
    let line = asked[0].lines().next().unwrap();
    assert_eq!(line.replace("%20", "+"), first);
    assert!(asked[1].lines().next().unwrap().contains("&pageids=9 "));
    assert_eq!(asked.len(), 2);
    for asked in asked {
        let names = asked.lines().skip(1).map(|line| {
            let name = line.split(':').next().unwrap_or_default();
            name.to_lowercase()
        });
        let names: Vec<String> = names.collect();
        assert_eq!(names, ["host", "user-agent", "accept", "accept-encoding"]);
        assert!(asked.contains("generic-client"));
    }
}

#[test]
fn a_page_that_only_lists_others_is_passed_over() {
    let (wiki, _asked) = serve(|line| {
        let body = if line.contains("list=search") {
            let mut all: Value =
                serde_json::from_str(&found(&[(1, "Salt"), (2, "Halite")])).unwrap();
            all["query"]["search"][1]["redirecttitle"] = "Rock salt".into();
            all.to_string()
        } else if line.contains("pageids=1 ") {
            let mut all: Value = serde_json::from_str(&page("Salt", "Salt may be:")).unwrap();
            all["query"]["pages"][0]["pageprops"] = json!({"disambiguation": ""});
            all.to_string()
        } else {
            page("Halite", "Halite is rock salt.")
        };
        (200, body)
    });
    let told = wiki.look("en", "salt").unwrap().unwrap();
    assert_eq!(told.title, "Halite");
    assert_eq!(wiki.look("en", "Bread"), Ok(None));
    assert_eq!(wiki.look("en", " \n "), Ok(None));
}

#[test]
fn what_goes_wrong_is_told() {
    let none = "Wikipedia gave no answer";
    for (code, body) in [
        (500, String::new()),
        (302, "{}".into()),
        (200, "{".into()),
        (200, "[]".into()),
        (200, "{\"error\": {\"code\": \"x\"}}".into()),
        (200, format!("{{\"a\": \"{}\"}}", "x".repeat(3_000_001))),
    ] {
        let (wiki, _asked) = serve(move |_| (code, body.clone()));
        assert_eq!(wiki.look("en", "Salt"), Err(none.into()));
    }
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let port = listener.local_addr().unwrap().port();
    drop(listener);
    let told = Wiki::near(port).look("en", "Salt");
    assert_eq!(told, Err("Wikipedia can not be reached".into()));
}

#[test]
fn the_address_follows_the_language_of_the_book() {
    for (known, own) in [
        ("en-GB", "en"),
        ("de", "de"),
        ("NL_nl", "nl"),
        ("", "en"),
        ("x/../y", "en"),
        ("evil.example", "en"),
    ] {
        assert_eq!(language(known), own, "{known}");
    }
    let site = Wiki::default().site("de");
    assert_eq!(site.address, "https://de.wikipedia.org/w/api.php");
    let curl = site.curl(&SEARCH);
    let words: Vec<_> = curl.get_args().map(|word| word.to_string_lossy()).collect();
    let has = |wanted: [&str; 2]| words.windows(2).any(|words| words == wanted);
    assert!(has(["--proto", "=https"]) && has(["--max-redirs", "0"]));
    assert!(
        !words
            .iter()
            .any(|word| word.contains("location") || word.contains("cookie"))
    );
    assert_eq!(topic(&"word ".repeat(40)).len(), 79);
}

#[test]
fn an_article_has_to_be_about_the_topic() {
    for (title, topic, is_fine) in [
        ("Boiling point", "Boiling point of water", true),
        ("Tide", "tides in rivers", true),
        ("Battle of Hastings", "Hastings battle", true),
        ("Salt (chemistry)", "Salt", true),
        ("Salt Lake City", "Salt", true),
        ("Water", "Salt", false),
        ("History of the bread oven", "salt history of trade", false),
    ] {
        assert_eq!(is_about(title, topic), is_fine, "{title} {topic}");
    }
}

#[test]
#[ignore = "asks Wikipedia for two topics"]
fn two_topics_are_found_on_wikipedia() {
    for topic in ["Tide", "Salt"] {
        let told = Wiki::default().look("en", topic).unwrap().unwrap();
        let words = told.text.split_whitespace().count();
        println!("{} {} {words} words", told.title, told.link);
        assert!(words > 500);
        if let Ok(folder) = std::env::var("QUILL_PAGES") {
            std::fs::write(format!("{folder}/{topic}.txt"), &told.text).unwrap();
        }
    }
}
