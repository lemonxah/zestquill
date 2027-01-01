use crate::programs::found;
use crate::wall::Pass;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::path::PathBuf;
use std::process::Command;

const LOCKED: &str = r#"{"toolPermission":"strict"}"#;
const TOOLS: [&str; 9] = [
    "search", "web", "url", "browser", "tool", "mcp", "resource", "command", "content",
];
const AHEAD: &str = "Follow the rules at the start of the message.";
const MOST_ARGUMENT: usize = 100_000;
const DECLINES: [&str; 7] = [
    "usage policy",
    "unable to respond to this request",
    "content policy",
    "content_policy",
    "prohibited",
    "safety",
    "violat",
];

#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
)]
#[serde(rename_all = "lowercase")]
pub enum Partner {
    #[default]
    Claude,
    Grok,
    Gemini,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Heard {
    Words(String),
    Done,
    Declined,
    Failed(String),
    Tool,
    Nothing,
}

pub fn is_plain(id: &str) -> bool {
    let is_known = |letter: char| letter.is_ascii_alphanumeric() || "._-[]:/".contains(letter);
    !id.is_empty() && !id.starts_with('-') && id.chars().all(is_known)
}

pub fn is_declined(reason: &str) -> bool {
    let reason = reason.to_lowercase();
    DECLINES.iter().any(|words| reason.contains(words))
}

fn failed(value: &Value) -> Heard {
    let words = ["error", "result", "message"].map(|name| value[name].as_str());
    let words = words.into_iter().flatten().find(|words| !words.is_empty());
    let words = words.unwrap_or("no reason given");
    if is_declined(words) {
        Heard::Declined
    } else {
        Heard::Failed(words.to_owned())
    }
}

fn is_refusal(value: &Value) -> bool {
    let reasons = [&value["event"]["delta"], value].map(|part| part["stop_reason"].as_str());
    reasons.contains(&Some("refusal"))
}

fn is_tool(block: &Value) -> bool {
    let kind = block["type"].as_str();
    kind.is_some_and(|kind| kind.contains("tool"))
}

fn claude(value: &Value) -> Heard {
    match value["type"].as_str() {
        Some("stream_event" | "result") if is_refusal(value) => Heard::Declined,
        Some("stream_event") if is_tool(&value["event"]["content_block"]) => Heard::Tool,
        Some("stream_event") => match value["event"]["delta"]["text"].as_str() {
            Some(words) => Heard::Words(words.to_owned()),
            None => Heard::Nothing,
        },
        Some("assistant" | "user") => match value["message"]["content"].as_array() {
            Some(blocks) if blocks.iter().any(is_tool) => Heard::Tool,
            _ => Heard::Nothing,
        },
        Some("result") if value["is_error"] == true => failed(value),
        Some("result") => Heard::Done,
        _ => Heard::Nothing,
    }
}

fn gemini(value: &Value) -> Heard {
    let step = value["step_update"]["step_type"].as_str();
    let is_tool = step.is_some_and(|step| TOOLS.iter().any(|tool| step.contains(tool)));
    match value["event"].as_str() {
        Some("step_update") if is_tool => Heard::Tool,
        Some("step_update") => match value["step_update"]["text_delta"].as_str() {
            Some(words) if value["step_update"]["step_type"] == "agent_response" => {
                Heard::Words(words.to_owned())
            }
            _ => Heard::Nothing,
        },
        Some("result") if value["result"]["status"] == "SUCCESS" => Heard::Done,
        Some("result") => failed(&value["result"]),
        _ => Heard::Nothing,
    }
}

impl Partner {
    pub const ALL: [Self; 3] = [Self::Claude, Self::Grok, Self::Gemini];

    pub fn name(self) -> &'static str {
        match self {
            Self::Claude => "Claude",
            Self::Grok => "Grok",
            Self::Gemini => "Gemini",
        }
    }

    pub fn company(self) -> &'static str {
        match self {
            Self::Claude => "Anthropic",
            Self::Grok => "xAI",
            Self::Gemini => "Google",
        }
    }

    pub fn program(self) -> &'static str {
        match self {
            Self::Claude => "claude",
            Self::Grok => "grok",
            Self::Gemini => "agy",
        }
    }

    pub fn stays_open(self) -> bool {
        self != Self::Grok
    }

    pub fn command(
        self,
        _: &Pass,
        system: &str,
        model: Option<&str>,
        folders: &[PathBuf],
    ) -> Result<Command, String> {
        let program = self.program();
        let file = found(program, folders).ok_or_else(|| format!("{program} is not installed"))?;
        let mut command = Command::new(file);
        let system = if self.has_room(system) { system } else { AHEAD };
        match self {
            Self::Claude => command
                .args(["-p", "--safe-mode", "--strict-mcp-config"])
                .args(["--disable-slash-commands", "--setting-sources", ""])
                .args(["--no-session-persistence", "--effort", "low"])
                .args(["--input-format", "stream-json"])
                .args(["--output-format", "stream-json"])
                .args(["--verbose", "--include-partial-messages"])
                .args(["--tools", "", "--system-prompt", system]),
            Self::Grok => command
                .args(["--prompt-file", "/dev/stdin", "--verbatim"])
                .args(["--tools", "", "--disable-web-search"])
                .args(["--no-subagents", "--no-plan", "--max-turns", "1"])
                .args(["--permission-mode", "dontAsk"])
                .args(["--output-format", "plain"])
                .args(["--system-prompt-override", system]),
            Self::Gemini => command
                .args(["--no-server", "--sandbox"])
                .args(["--disable-slash-commands", "--effort", "low"])
                .args(["--input-format", "stream-json"])
                .args(["--output-format", "stream-json"])
                .args(["--settings", LOCKED]),
        };
        if let Some(model) = model.filter(|model| is_plain(model)) {
            command.args(["--model", model]);
        }
        Ok(command)
    }

    fn has_room(self, system: &str) -> bool {
        self != Self::Gemini && system.len() <= MOST_ARGUMENT
    }

    pub fn told(self, system: &str, words: &str) -> String {
        if self.has_room(system) {
            self.line(words)
        } else {
            self.line(&format!("{system}\n\n{words}"))
        }
    }

    fn line(self, words: &str) -> String {
        let is_order = words.starts_with('/');
        let words = format!("{}{words}", if is_order { " " } else { "" });
        let message = json!({"role": "user", "content": words});
        match self {
            Self::Claude => format!("{}\n", json!({"type": "user", "message": message})),
            Self::Gemini => format!("{}\n", json!({"event": "user", "message": message})),
            Self::Grok => format!("{words}\n"),
        }
    }

    pub fn hear(self, line: &str) -> Heard {
        let read = |hear: fn(&Value) -> Heard| {
            serde_json::from_str(line).map_or(Heard::Nothing, |value| hear(&value))
        };
        match self {
            Self::Claude => read(claude),
            Self::Gemini => read(gemini),
            Self::Grok => Heard::Words(format!("{line}\n")),
        }
    }

    pub fn trouble(self, reason: &str) -> String {
        let (name, program) = (self.name(), self.program());
        let reason = reason.to_lowercase();
        let has = |words: &[&str]| words.iter().any(|word| reason.contains(word));
        if has(&["not installed"]) {
            format!("The program \u{201c}{program}\u{201d} is not installed.")
        } else if has(&["signed in", "log in", "login", "authenticat", "api key"]) {
            format!("{name} is not signed in.")
        } else if has(&["limit", "quota", "overloaded", "credit"]) {
            format!("The limit of {name} is used up. Try again later.")
        } else if has(&["tool"]) {
            format!("{name} wanted to use a tool instead of writing. It was stopped.")
        } else if has(&["no answer"]) {
            format!("{name} gave no answer.")
        } else {
            format!("{name} can not be reached right now.")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::wall::pass;
    use quill_book::Book;

    #[test]
    fn answers_of_claude_are_understood() {
        let words = r#"{"type":"stream_event","event":{"type":"content_block_delta","index":0,"delta":{"type":"text_delta","text":"Hi "}}}"#;
        assert_eq!(Partner::Claude.hear(words), Heard::Words("Hi ".into()));
        let thought = r#"{"type":"stream_event","event":{"type":"content_block_delta","delta":{"type":"thinking_delta","thinking":"Hm"}}}"#;
        assert_eq!(Partner::Claude.hear(thought), Heard::Nothing);
        let end = r#"{"type":"result","subtype":"success","is_error":false,"result":"Hi"}"#;
        assert_eq!(Partner::Claude.hear(end), Heard::Done);
        let bad = r#"{"type":"result","is_error":true,"result":"Please run /login"}"#;
        assert_eq!(
            Partner::Claude.hear(bad),
            Heard::Failed("Please run /login".into())
        );
        assert_eq!(Partner::Claude.hear("no json"), Heard::Nothing);
        for tool in [
            r#"{"type":"stream_event","event":{"type":"content_block_start","content_block":{"type":"server_tool_use","name":"web_search"}}}"#,
            r#"{"type":"assistant","message":{"content":[{"type":"text","text":"Hm"},{"type":"tool_use","name":"WebSearch"}]}}"#,
            r#"{"type":"user","message":{"content":[{"type":"tool_result","content":"[do lock]"}]}}"#,
        ] {
            assert_eq!(Partner::Claude.hear(tool), Heard::Tool);
        }
        let own = r#"{"type":"assistant","message":{"content":[{"type":"text","text":"Hi"}]}}"#;
        assert_eq!(Partner::Claude.hear(own), Heard::Nothing);
    }

    #[test]
    fn answers_of_gemini_are_understood() {
        let words = r#"{"event":"step_update","step_update":{"state":"ACTIVE","step_type":"agent_response","text_delta":"Hi "}}"#;
        assert_eq!(Partner::Gemini.hear(words), Heard::Words("Hi ".into()));
        let own = r#"{"event":"step_update","step_update":{"step_type":"user_input","text_delta":"Hi "}}"#;
        assert_eq!(Partner::Gemini.hear(own), Heard::Nothing);
        let tool = r#"{"event":"step_update","step_update":{"step_type":"search_web"}}"#;
        assert_eq!(Partner::Gemini.hear(tool), Heard::Tool);
        let end = r#"{"event":"result","result":{"status":"SUCCESS","response":"Hi"}}"#;
        assert_eq!(Partner::Gemini.hear(end), Heard::Done);
        let bad = r#"{"event":"result","result":{"status":"ERROR","response":"","error":"quota"}}"#;
        assert_eq!(Partner::Gemini.hear(bad), Heard::Failed("quota".into()));
    }

    #[test]
    fn a_question_is_one_line() {
        for partner in [Partner::Claude, Partner::Gemini] {
            let line = partner.line("one\ntwo \"three\"");
            assert_eq!(line.matches('\n').count(), 1);
            let value: Value = serde_json::from_str(&line).unwrap();
            assert_eq!(value["message"]["content"], "one\ntwo \"three\"");
        }
    }

    #[test]
    fn a_refusal_is_no_error() {
        for line in [
            r#"{"type":"stream_event","event":{"type":"message_delta","delta":{"stop_reason":"refusal"}}}"#,
            r#"{"type":"result","is_error":false,"stop_reason":"refusal","result":""}"#,
            r#"{"type":"result","is_error":true,"result":"API Error: unable to respond to this request, which appears to violate our Usage Policy"}"#,
        ] {
            assert_eq!(Partner::Claude.hear(line), Heard::Declined);
        }
        let end = r#"{"type":"stream_event","event":{"type":"message_delta","delta":{"stop_reason":"end_turn"}}}"#;
        assert_eq!(Partner::Claude.hear(end), Heard::Nothing);
        let blocked = r#"{"event":"result","result":{"status":"ERROR","error":"blocked: safety"}}"#;
        assert_eq!(Partner::Gemini.hear(blocked), Heard::Declined);
        assert!(!is_declined("connection reset"));
    }

    #[test]
    fn a_problem_is_told_in_plain_words() {
        let told = |reason| Partner::Grok.trouble(reason);
        assert!(told("Not signed in. To authenticate").contains("not signed in"));
        assert!(told("grok is not installed").contains("not installed"));
        assert!(told("Usage limit reached").contains("used up"));
        assert!(told("connection reset").contains("reached right now"));
    }

    #[test]
    fn the_models_are_named_by_plain_words() {
        assert!(is_plain("grok-4.6") && is_plain("opus[1m]"));
        assert!(!is_plain("--tools") && !is_plain("a b") && !is_plain(""));
    }

    #[test]
    fn every_program_starts_without_tools() {
        let folder = tempfile::tempdir().unwrap();
        for partner in Partner::ALL {
            std::fs::write(folder.path().join(partner.program()), "").unwrap();
        }
        let folders = [folder.path().to_owned()];
        let pass = pass(&Book::new("a"), false).unwrap();
        let words = |partner: Partner, system: &str, model| {
            let command = partner.command(&pass, system, model, &folders).unwrap();
            let words = command.get_args();
            let words = words.map(|word| word.to_string_lossy().into_owned());
            words.collect::<Vec<_>>()
        };
        let has = |words: &[String], wanted: &[&str]| {
            words.windows(wanted.len()).any(|words| words == wanted)
        };
        let claude = words(Partner::Claude, "Write.", Some("opus"));
        assert!(has(&claude, &["--tools", "", "--system-prompt", "Write."]));
        assert!(has(&claude, &["--setting-sources", ""]));
        assert!(has(&claude, &["--strict-mcp-config"]) && has(&claude, &["--safe-mode"]));
        assert!(has(&claude, &["--model", "opus"]));
        let grok = words(Partner::Grok, "Write.", Some("--yolo"));
        assert!(has(&grok, &["--tools", "", "--disable-web-search"]));
        assert!(has(&grok, &["--system-prompt-override", "Write."]));
        assert!(!has(&grok, &["--yolo"]) && !has(&grok, &["--model"]));
        let gemini = words(Partner::Gemini, "Write.", None);
        assert!(has(&gemini, &["--settings", LOCKED]) && !gemini.contains(&"Write.".into()));
        let told = Partner::Gemini.told("Write.", "Go on.");
        assert!(told.contains(r"Write.\n\nGo on."));
        assert!(!Partner::Claude.told("Write.", "Go on.").contains("Write."));
        let long = "x".repeat(MOST_ARGUMENT + 1);
        let words = words(Partner::Claude, &long, None);
        assert!(has(&words, &["--system-prompt", AHEAD]));
        assert!(Partner::Claude.told(&long, "Go on.").contains(&long));
        let none = Partner::Grok.command(&pass, "", None, &[]);
        assert_eq!(none.unwrap_err(), "grok is not installed");
    }
}
