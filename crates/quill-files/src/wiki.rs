use serde_json::Value;
use std::io::{ErrorKind, Read, Write};
use std::process::{Command, Stdio};

const AGENT: &str = "generic-client";
const LARGEST: u64 = 3_000_000;
const PAGES: usize = 2;
const LONGEST: usize = 80;
const STEM: usize = 5;
const SMALL: [&str; 12] = [
    "the", "a", "an", "of", "and", "in", "on", "to", "by", "for", "at", "from",
];
const SEARCH: [&str; 7] = [
    "action=query",
    "format=json",
    "formatversion=2",
    "list=search",
    "srnamespace=0",
    "srlimit=5",
    "srprop=redirecttitle",
];
const PAUSE: &str = "60";
const STATUS: &str = "\n%{http_code}";
const PAGE: [&str; 9] = [
    "action=query",
    "format=json",
    "redirects=1",
    "formatversion=2",
    "prop=extracts|pageprops",
    "ppprop=disambiguation",
    "explaintext=1",
    "exsectionformat=plain",
    "exlimit=1",
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Article {
    pub title: String,
    pub text: String,
    pub link: String,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Wiki {
    near: Option<u16>,
}

type Found = Option<(String, String)>;

struct Site {
    address: String,
    protocol: &'static str,
}

fn plain(text: &str) -> Vec<String> {
    let words = text.split(|letter: char| !letter.is_alphanumeric());
    let words = words.filter(|word| !word.is_empty()).map(str::to_lowercase);
    words
        .filter(|word| !SMALL.contains(&word.as_str()))
        .collect()
}

fn is_like(one: &str, two: &str) -> bool {
    let shared = one.chars().zip(two.chars());
    let shared = shared.take_while(|(one, two)| one == two).count();
    let least = one.chars().count().min(two.chars().count());
    one == two || least > 2 && shared >= least.min(STEM)
}

fn is_about(title: &str, topic: &str) -> bool {
    let bare = title.split(" (").next().unwrap_or(title);
    let (own, wanted) = (plain(bare), plain(topic));
    let is_shared = |word: &&String| wanted.iter().any(|known| is_like(word, known));
    let shared = own.iter().filter(is_shared).count();
    shared > 0 && (shared * 2 >= own.len() || shared == wanted.len())
}

fn link(language: &str, title: &str) -> String {
    let mut link = format!("https://{language}.wikipedia.org/wiki/");
    for byte in title.replace(' ', "_").bytes() {
        if byte.is_ascii_alphanumeric() || b"_-.,()".contains(&byte) {
            link.push(char::from(byte));
        } else {
            link.push_str(&format!("%{byte:02X}"));
        }
    }
    link
}

fn is_title(topic: &str) -> bool {
    !topic.contains(['|', '#', '<', '>', '[', ']', '{', '}', '\u{1f}'])
}

fn end_of(topic: &str) -> Option<&str> {
    let (_, end) = topic.rsplit_once(" of ")?;
    Some(end.trim()).filter(|end| !end.is_empty())
}

fn reason(code: Option<i32>, status: &str) -> String {
    if status == "429" {
        return "Wikipedia asks for a pause, try again in a minute".into();
    }
    match code {
        Some(5..=7 | 35 | 60) => "Wikipedia can not be reached",
        Some(28) => "the connection is too slow",
        _ => "Wikipedia gave no answer",
    }
    .into()
}

pub fn language(known: &str) -> String {
    let own = known.split(['-', '_']).next().unwrap_or_default();
    let is_fine = (2..=3).contains(&own.len()) && own.bytes().all(|own| own.is_ascii_alphabetic());
    if is_fine {
        own.to_ascii_lowercase()
    } else {
        "en".into()
    }
}

pub fn topic(text: &str) -> String {
    let words: Vec<&str> = text.split_whitespace().collect();
    let words = words.join(" ");
    let letters = words.chars().filter(|letter| !letter.is_control());
    letters.take(LONGEST).collect::<String>().trim().to_owned()
}

impl Site {
    fn curl(&self, parts: &[&str]) -> Command {
        let mut curl = Command::new("curl");
        curl.args(["--disable", "--silent", "--fail", "--get", "--compressed"]);
        curl.args(["--proto", self.protocol, "--max-redirs", "0"]);
        curl.args(["--connect-timeout", "5", "--max-time", "15"]);
        curl.args(["--retry", "1", "--retry-max-time", PAUSE]);
        curl.args(["--write-out", STATUS]);
        curl.args(["--max-filesize", &LARGEST.to_string()]);
        curl.args(["--user-agent", AGENT]);
        for part in parts {
            curl.args(["--data", part]);
        }
        curl
    }

    fn ask(&self, mut curl: Command, topic: &str) -> Result<Value, String> {
        curl.args(["--", &self.address]);
        curl.stdin(Stdio::piped()).stdout(Stdio::piped());
        let child = curl.stderr(Stdio::null()).spawn();
        let mut child = child.map_err(|error| match error.kind() {
            ErrorKind::NotFound => "the program curl is not installed".into(),
            _ => error.to_string(),
        })?;
        if let Some(mut input) = child.stdin.take() {
            let _ = input.write_all(topic.as_bytes());
        }
        let mut answer = Vec::new();
        if let Some(output) = child.stdout.take() {
            let _ = output.take(LARGEST + 1).read_to_end(&mut answer);
        }
        let is_whole = answer.len() as u64 <= LARGEST;
        if !is_whole {
            let _ = child.kill();
        }
        let status = child.wait().map_err(|error| error.to_string())?;
        let end = answer.iter().rposition(|byte| *byte == b'\n');
        let end = end.unwrap_or(answer.len());
        let code = String::from_utf8_lossy(&answer[end..]);
        if !status.success() || !is_whole {
            return Err(reason(status.code(), code.trim()));
        }
        let answer: Option<Value> = serde_json::from_slice(&answer[..end]).ok();
        let answer = answer.filter(|own| own["query"].is_object());
        answer.ok_or_else(|| reason(None, ""))
    }

    fn search(&self, topic: &str) -> Result<Vec<u64>, String> {
        let mut curl = self.curl(&SEARCH);
        curl.args(["--data-urlencode", "srsearch@-"]);
        let answer = self.ask(curl, topic)?;
        let found = answer["query"]["search"].as_array().into_iter().flatten();
        let found = found.filter(|own| {
            let name = |name: &str| own[name].as_str().unwrap_or_default();
            let title = name("title");
            let is_list = title.starts_with("List of ") || title.starts_with("Index of ");
            !is_list && (is_about(title, topic) || is_about(name("redirecttitle"), topic))
        });
        Ok(found.filter_map(|own| own["pageid"].as_u64()).collect())
    }

    fn page(&self, id: u64) -> Result<Found, String> {
        let mut curl = self.curl(&PAGE);
        curl.args(["--data", &format!("pageids={id}")]);
        Ok(Self::read(&self.ask(curl, "")?))
    }

    fn titled(&self, topic: &str) -> Result<Found, String> {
        if !is_title(topic) {
            return Ok(None);
        }
        let mut curl = self.curl(&PAGE);
        curl.args(["--data-urlencode", "titles@-"]);
        Ok(Self::read(&self.ask(curl, topic)?))
    }

    fn read(answer: &Value) -> Found {
        let page = &answer["query"]["pages"][0];
        let word = |name: &str| page[name].as_str().unwrap_or_default().trim().to_owned();
        let (title, text) = (word("title"), word("extract"));
        let is_fine = page["pageprops"].is_null() && !title.is_empty() && !text.is_empty();
        is_fine.then_some((title, text))
    }

    fn find(&self, topic: &str) -> Result<Found, String> {
        let own = self.titled(topic)?;
        if own.is_some() {
            return Ok(own);
        }
        for id in self.search(topic)?.into_iter().take(PAGES) {
            let own = self.page(id)?;
            if own.is_some() {
                return Ok(own);
            }
        }
        Ok(None)
    }
}

impl Wiki {
    pub fn near(port: u16) -> Self {
        Self { near: Some(port) }
    }

    fn site(self, language: &str) -> Site {
        match self.near {
            Some(port) => Site {
                address: format!("http://127.0.0.1:{port}/w/api.php"),
                protocol: "=http",
            },
            None => Site {
                address: format!("https://{language}.wikipedia.org/w/api.php"),
                protocol: "=https",
            },
        }
    }

    pub fn look(self, known: &str, wanted: &str) -> Result<Option<Article>, String> {
        let (language, topic) = (language(known), topic(wanted));
        if topic.is_empty() {
            return Ok(None);
        }
        let site = self.site(&language);
        let mut found = site.find(&topic)?;
        if let Some(end) = end_of(&topic).filter(|_| found.is_none()) {
            found = site.find(end)?;
        }
        Ok(found.map(|(title, text)| Article {
            link: link(&language, &title),
            title,
            text,
        }))
    }
}

#[cfg(test)]
mod tests;
