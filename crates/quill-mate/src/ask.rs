use serde_json::{Map, Value, json};

const LONGEST: usize = 64 * 1024;
const NOTHING: [&str; 9] = [
    "nothing", "none", "nobody", "no one", "n/a", "-", "unknown", "empty", "null",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Job {
    Start,
    Place,
    Scene,
    Card,
    Read,
    Tell,
    Mend,
    Judge,
    Lines,
    Shorten,
    Title,
    Talk,
    Keep,
    Lore,
    Gather,
    Soften,
    Check,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Asks,
    Answers,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Question {
    pub number: u32,
    pub job: Job,
    pub system: String,
    pub turns: Vec<(Side, String)>,
    pub words: String,
    pub form: Option<Form>,
    pub length: u32,
    pub heat: f32,
    pub can_leave: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Form {
    fields: Vec<(String, Value, String)>,
}

pub struct Column {
    pub name: &'static str,
    pub known: &'static [&'static str],
    pub about: &'static str,
}

pub const fn column(name: &'static str, about: &'static str) -> Column {
    Column {
        name,
        known: &[],
        about,
    }
}

impl Form {
    fn with(mut self, name: &str, kind: Value, about: &str) -> Self {
        self.fields.push((name.to_owned(), kind, about.to_owned()));
        self
    }

    pub fn text(self, name: &str, about: &str) -> Self {
        self.with(name, json!({"type": "string"}), about)
    }

    pub fn number(self, name: &str, about: &str) -> Self {
        self.with(name, json!({"type": "integer"}), about)
    }

    pub fn yes(self, name: &str, about: &str) -> Self {
        self.with(name, json!({"type": "boolean"}), about)
    }

    pub fn one(self, name: &str, known: &[&str], about: &str) -> Self {
        self.with(name, json!({"type": "string", "enum": known}), about)
    }

    pub fn list(self, name: &str, most: usize, about: &str) -> Self {
        let item = json!({"type": "string"});
        let kind = json!({"type": "array", "items": item, "maxItems": most});
        self.with(name, kind, about)
    }

    pub fn rows(self, name: &str, kinds: Vec<Value>, about: &str) -> Self {
        let kind = json!({"type": "array", "items": {"anyOf": kinds}});
        self.with(name, kind, about)
    }

    pub fn table(self, name: &str, most: usize, columns: &[Column], about: &str) -> Self {
        let kind = |known: &[&str]| match known {
            [] => json!({"type": "string"}),
            known => json!({"type": "string", "enum": known}),
        };
        let fields = columns.iter();
        let fields: Map<String, Value> = fields
            .map(|column| (column.name.to_owned(), kind(column.known)))
            .collect();
        let names: Vec<&str> = columns.iter().map(|column| column.name).collect();
        let item = json!({
            "type": "object",
            "properties": fields,
            "required": names,
            "additionalProperties": false,
        });
        let own = json!({"type": "array", "items": item, "maxItems": most});
        let parts = columns.iter();
        let parts = parts.map(|column| format!("\n- {}: {}", column.name, column.about));
        let about = format!("{about}. Each entry has:{}", parts.collect::<String>());
        self.with(name, own, &about)
    }

    pub fn schema(&self) -> Value {
        let mut fields = Map::new();
        for (name, kind, _) in &self.fields {
            fields.insert(name.clone(), kind.clone());
        }
        let names: Vec<&String> = self.fields.iter().map(|(name, ..)| name).collect();
        json!({
            "type": "object",
            "properties": fields,
            "required": names,
            "additionalProperties": false,
        })
    }

    pub fn told(&self) -> String {
        let line = |(name, _, about): &(String, Value, String)| format!("{name}: {about}\n");
        let lines: String = self.fields.iter().map(line).collect();
        format!("Answer in JSON:\n{}", lines.trim_end())
    }
}

fn message(role: &str, content: &str) -> Value {
    json!({"role": role, "content": content})
}

impl Question {
    fn text(&self) -> String {
        match &self.form {
            Some(form) => format!("{}\n\n{}", self.words, form.told()),
            None => self.words.clone(),
        }
    }

    pub fn messages(&self) -> Vec<Value> {
        let mut messages = vec![message("system", &self.system)];
        for (side, text) in &self.turns {
            let role = match side {
                Side::Asks => "user",
                Side::Answers => "assistant",
            };
            messages.push(message(role, text));
        }
        messages.push(message("user", &self.text()));
        messages
    }

    pub fn whole(&self) -> String {
        let turns: String = self
            .turns
            .iter()
            .map(|(_, text)| format!("{text}\n\n"))
            .collect();
        let end = self.form.as_ref().map_or_else(String::new, |form| {
            format!(
                "\n\nWrite only the JSON object, nothing before it and nothing after it. It has to fit this schema:\n{}",
                form.schema()
            )
        });
        format!("{turns}{}{end}", self.text())
    }
}

pub fn read(text: &str) -> Option<Value> {
    let text = text.get(..LONGEST.min(text.len())).unwrap_or_default();
    let (from, to) = (text.find('{')?, text.rfind('}')?);
    let value: Value = serde_json::from_str(text.get(from..=to)?).ok()?;
    value.is_object().then_some(value)
}

fn plain(text: &str) -> String {
    let words: Vec<&str> = text.split_whitespace().collect();
    let text = words.join(" ");
    let bare = text.trim_end_matches('.');
    let is_nothing = NOTHING.iter().any(|empty| bare.eq_ignore_ascii_case(empty));
    if is_nothing { String::new() } else { text }
}

pub fn field(value: &Value, name: &str) -> String {
    plain(value[name].as_str().unwrap_or_default())
}

pub fn rows<'a>(value: &'a Value, name: &str) -> impl Iterator<Item = &'a Value> {
    value[name].as_array().into_iter().flatten()
}

pub fn list(value: &Value, name: &str) -> Vec<String> {
    let all = value[name].as_array().into_iter().flatten();
    let all = all.filter_map(Value::as_str).map(plain);
    all.filter(|text| !text.is_empty()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn question(form: Option<Form>) -> Question {
        Question {
            number: 1,
            job: Job::Tell,
            system: "You tell.".into(),
            turns: vec![
                (Side::Asks, "Jem waits.".into()),
                (Side::Answers, "A bell rings.".into()),
            ],
            words: "Jem runs.".into(),
            form,
            length: 100,
            heat: 0.7,
            can_leave: false,
        }
    }

    fn form() -> Form {
        Form::default()
            .text("event", "what happens")
            .one("mood", &["calm", "sad"], "how")
            .list("new", 3, "names")
            .yes("over", "is it over")
    }

    #[test]
    fn a_form_keeps_its_order_and_asks_for_everything() {
        let schema = form().schema();
        let names: Vec<&String> = schema["properties"].as_object().unwrap().keys().collect();
        assert_eq!(names, ["event", "mood", "new", "over"]);
        assert_eq!(schema["required"].as_array().unwrap().len(), 4);
        assert_eq!(schema["properties"]["new"]["maxItems"], 3);
        assert_eq!(schema["additionalProperties"], false);
    }

    #[test]
    fn a_question_is_told_to_both_kinds_of_partners() {
        let messages = question(Some(form())).messages();
        let roles = messages.iter().filter_map(|one| one["role"].as_str());
        let roles: Vec<&str> = roles.collect();
        assert_eq!(roles, ["system", "user", "assistant", "user"]);
        let last = messages[3]["content"].as_str().unwrap();
        assert!(last.starts_with("Jem runs.\n\nAnswer in JSON:\nevent: what happens\nmood: how"));
        let whole = question(Some(form())).whole();
        assert!(whole.starts_with("Jem waits.\n\nA bell rings.\n\nJem runs."));
        assert!(whole.contains("\"additionalProperties\":false"));
        assert!(question(None).whole().ends_with("Jem runs."));
    }

    #[test]
    fn an_answer_is_found_between_other_words() {
        let text =
            "Sure!\n```json\n{\"event\": \" It  rains. \", \"new\": [\"Rook\", \"none\", 3]}\n```";
        let value = read(text).unwrap();
        assert_eq!(field(&value, "event"), "It rains.");
        assert_eq!(list(&value, "new"), ["Rook"]);
        assert_eq!(field(&value, "mood"), "");
        assert_eq!(field(&json!({"open": "Nothing."}), "open"), "");
        for broken in ["", "no", "{", "}{", "[1]", "{\"a\": }", "{\"tell\": \"x"] {
            assert_eq!(read(broken), None, "{broken}");
        }
        assert_eq!(read(&"{".repeat(100_000)), None);
    }
}
