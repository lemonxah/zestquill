use crate::desk::Places;
use crate::partner::{Partner, is_plain};
use crate::process::without_keys;
use crate::programs::found;
use crate::wall::{Pass, pass_for_accounts};
use quill_book::Book;
use quill_files::Ring;
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc::channel;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

const PATIENCE: Duration = Duration::from_secs(15);
const AGAIN: Duration = Duration::from_secs(3);
const SIGNS_IN: Duration = Duration::from_mins(5);
const MOST_MODELS: usize = 40;
const LOW: &str = " (Low)";
const KEPT_OPEN: &str = r#""$0" "$@"; printf '\nPress Enter to close. '; read -r _"#;
const TERMINALS: [(&str, Option<&str>); 9] = [
    ("xdg-terminal-exec", None),
    ("zestterm", Some("-e")),
    ("kitty", None),
    ("alacritty", Some("-e")),
    ("foot", None),
    ("konsole", Some("-e")),
    ("gnome-terminal", Some("--")),
    ("xfce4-terminal", Some("-x")),
    ("xterm", Some("-e")),
];

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Account {
    #[default]
    Unknown,
    Missing,
    Out,
    In(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Model {
    pub id: String,
    pub name: String,
}

#[derive(Clone, Debug, Default)]
pub struct Ai {
    pub account: Account,
    pub models: Arc<[Model]>,
    pub is_signing_in: bool,
    pub is_looking: bool,
}

#[derive(Clone)]
pub struct Accounts {
    known: Arc<Mutex<[Ai; Partner::ALL.len()]>>,
    programs: Arc<[PathBuf]>,
    ring: Ring,
}

fn answer(mut command: Command) -> Option<String> {
    let child = without_keys(&mut command)
        .stdin(Stdio::null())
        .stdout(Stdio::piped());
    let mut child = child.stderr(Stdio::null()).spawn().ok()?;
    let output = child.stdout.take()?;
    let (told, words) = channel();
    std::thread::spawn(move || told.send(std::io::read_to_string(output)));
    let words = words.recv_timeout(PATIENCE).ok();
    if words.is_none() {
        let _ = child.kill();
    }
    let _ = child.wait();
    words?.ok()
}

fn named(plan: &str) -> String {
    let mut letters = plan.chars();
    let first = letters.next().map(|first| first.to_ascii_uppercase());
    first.into_iter().chain(letters).collect()
}

fn claude(words: &str) -> Account {
    let known: Value = serde_json::from_str(words).unwrap_or_default();
    if known["loggedIn"] != true {
        return Account::Out;
    }
    let name = known["email"].as_str().or(known["authMethod"].as_str());
    let plan = known["subscriptionType"].as_str().map(named);
    let parts = name.map(str::to_owned).into_iter().chain(plan);
    Account::In(parts.collect::<Vec<_>>().join(" \u{b7} "))
}

fn gemini(words: &str) -> Account {
    let name = words.trim().strip_prefix("Signed in as ");
    name.map_or(Account::Out, |name| {
        let name = name.split(" (").next().unwrap_or(name);
        Account::In(name.trim_end_matches('.').to_owned())
    })
}

fn grok(words: &str) -> Account {
    if words.contains("not authenticated") || !words.contains("models") {
        Account::Out
    } else {
        Account::In(String::new())
    }
}

fn model(id: &str, name: &str) -> Model {
    let [id, name] = [id, name].map(str::to_owned);
    Model { id, name }
}

fn gemini_models(words: &str) -> Vec<Model> {
    let models = words.lines().filter_map(|line| line.split_once('\t'));
    let low = models.filter_map(|(id, name)| Some(model(id, name.trim().strip_suffix(LOW)?)));
    low.collect()
}

fn grok_models(words: &str) -> Vec<Model> {
    let names = words.lines().filter_map(|line| {
        let line = line.trim();
        let name = line.strip_prefix("* ").or(line.strip_prefix("- "))?;
        name.split_whitespace().next()
    });
    names.map(|name| model(name, name)).collect()
}

impl Partner {
    pub fn page(self) -> &'static str {
        match self {
            Self::Claude => "https://code.claude.com/docs/en/setup",
            Self::Grok => "https://x.ai/cli",
            Self::Gemini => "https://antigravity.google/download",
        }
    }

    fn sign_in_words(self) -> &'static [&'static str] {
        match self {
            Self::Claude => &["auth", "login"],
            Self::Grok | Self::Gemini => &["login"],
        }
    }

    fn account(self, _: &Pass, folders: &[PathBuf]) -> Account {
        let Some(file) = found(self.program(), folders) else {
            return Account::Missing;
        };
        let mut command = Command::new(file);
        let (words, read): (&[&str], fn(&str) -> Account) = match self {
            Self::Claude => (&["auth", "status", "--json"], claude),
            Self::Grok => (&["models"], grok),
            Self::Gemini => (&["login", "--status"], gemini),
        };
        command.args(words);
        answer(command).map_or(Account::Out, |words| read(&words))
    }

    fn models(self, _: &Pass, folders: &[PathBuf]) -> Vec<Model> {
        if self == Self::Claude {
            let names = [("Fable", "fable"), ("Opus", "opus"), ("Sonnet", "sonnet")];
            let names = names.into_iter().chain([("Haiku", "haiku")]);
            return names.map(|(name, id)| model(id, name)).collect();
        }
        let Some(file) = found(self.program(), folders) else {
            return Vec::new();
        };
        let mut command = Command::new(file);
        command.arg("models");
        let words = answer(command).unwrap_or_default();
        let mut models = match self {
            Self::Gemini => gemini_models(&words),
            _ => grok_models(&words),
        };
        models.retain(|model| is_plain(&model.id));
        models.truncate(MOST_MODELS);
        models
    }
}

fn terminal(program: &Path, words: &[&str], folders: &[PathBuf]) -> Option<Command> {
    let known = TERMINALS.iter();
    let mut known = known.filter_map(|(name, mark)| Some((found(name, folders)?, mark)));
    let (terminal, mark) = known.next()?;
    let mut command = Command::new(terminal);
    command.args(mark.iter());
    command.args(["/bin/sh", "-c", KEPT_OPEN]).arg(program);
    command.args(words);
    Some(command)
}

impl Accounts {
    pub fn new(places: &Places, ring: Ring) -> Self {
        Self {
            known: Arc::default(),
            programs: places.programs.clone().into(),
            ring,
        }
    }

    pub fn find(&self) {
        let mut known = self.known.lock().unwrap_or_else(PoisonError::into_inner);
        for (partner, ai) in Partner::ALL.into_iter().zip(known.iter_mut()) {
            let is_there = found(partner.program(), &self.programs).is_some();
            match (is_there, &ai.account) {
                (false, _) => ai.account = Account::Missing,
                (true, Account::Missing) => ai.account = Account::Unknown,
                _ => {}
            }
        }
    }

    pub fn read(&self) -> [Ai; Partner::ALL.len()] {
        self.known
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    fn change(&self, partner: Partner, change: impl FnOnce(&mut Ai)) {
        let mut known = self.known.lock().unwrap_or_else(PoisonError::into_inner);
        change(&mut known[partner as usize]);
        drop(known);
        (self.ring)();
    }

    fn look_at(&self, partner: Partner, pass: &Pass) -> bool {
        let account = partner.account(pass, &self.programs);
        let is_in = matches!(account, Account::In(_));
        self.change(partner, |ai| ai.account = account);
        if is_in {
            let models = partner.models(pass, &self.programs).into();
            self.change(partner, |ai| ai.models = models);
        }
        is_in
    }

    pub fn look(&self, partner: Partner, book: Option<&Book>) -> Result<(), String> {
        let (own, pass) = (self.clone(), pass_for_accounts(book)?);
        own.change(partner, |ai| ai.is_looking = true);
        std::thread::spawn(move || {
            own.look_at(partner, &pass);
            own.change(partner, |ai| ai.is_looking = false);
        });
        Ok(())
    }

    pub fn sign_in(&self, partner: Partner, book: Option<&Book>) -> Result<(), String> {
        let pass = pass_for_accounts(book)?;
        let Some(program) = found(partner.program(), &self.programs) else {
            let mut command = Command::new("xdg-open");
            command.arg(partner.page());
            return start(command);
        };
        if self.read()[partner as usize].is_signing_in {
            return Ok(());
        }
        let command = terminal(&program, partner.sign_in_words(), &self.programs);
        start(command.ok_or("No terminal was found.")?)?;
        let own = self.clone();
        own.change(partner, |ai| ai.is_signing_in = true);
        std::thread::spawn(move || {
            let end = Instant::now() + SIGNS_IN;
            while Instant::now() < end && !own.look_at(partner, &pass) {
                std::thread::sleep(AGAIN);
            }
            own.change(partner, |ai| ai.is_signing_in = false);
        });
        Ok(())
    }
}

fn start(mut command: Command) -> Result<(), String> {
    let started = without_keys(&mut command).stdin(Stdio::null()).spawn();
    let name = command.get_program().to_string_lossy().into_owned();
    let mut started = started.map_err(|error| format!("{name}: {error}"))?;
    std::thread::spawn(move || started.wait());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::process::tests::add_program;
    use std::sync::mpsc::Receiver;

    #[test]
    fn the_account_is_read_from_the_words_of_each_program() {
        let signed = |name: &str| Account::In(name.into());
        let words = r#"{"loggedIn":true,"email":"a@example.org","subscriptionType":"max"}"#;
        assert_eq!(claude(words), signed("a@example.org \u{b7} Max"));
        let words = r#"{"loggedIn":true,"authMethod":"api_key"}"#;
        assert_eq!(claude(words), signed("api_key"));
        assert_eq!(claude(r#"{"loggedIn":false}"#), Account::Out);
        assert_eq!(claude("no json"), Account::Out);
        let words = "Signed in as a@example.org (Google OAuth).\n";
        assert_eq!(gemini(words), signed("a@example.org"));
        assert_eq!(gemini("Not signed in.\n"), Account::Out);
        let words = "You are not authenticated.\n\nAvailable models:\n";
        assert_eq!((grok(words), grok("")), (Account::Out, Account::Out));
        assert_eq!(
            grok("Available models:\n  * grok-4.6 (default)"),
            signed("")
        );
    }

    #[test]
    fn the_models_are_read_from_the_lists() {
        let words =
            "Fetching available models...\nhelium-high\tHelium (High)\nhelium-low\tHelium (Low)\n";
        assert_eq!(gemini_models(words), [model("helium-low", "Helium")]);
        let words = "Default model: a\n\nAvailable models:\n  * a (default)\n  - b\n";
        assert_eq!(grok_models(words), [model("a", "a"), model("b", "b")]);
    }

    #[test]
    fn a_program_that_never_ends_is_not_waited_for_when_it_is_quiet() {
        let mut command = Command::new("/bin/sh");
        command.args(["-c", "echo hello"]);
        assert_eq!(answer(command).as_deref(), Some("hello\n"));
        assert_eq!(answer(Command::new("/no/such/program")), None);
    }

    #[test]
    fn the_sign_in_runs_in_a_terminal_that_stays_open() {
        let folder = tempfile::tempdir().unwrap();
        let folders = [folder.path().to_owned()];
        let program = PathBuf::from("/usr/bin/claude");
        assert!(terminal(&program, &["auth", "login"], &folders).is_none());
        std::fs::write(folder.path().join("xterm"), "").unwrap();
        let command = terminal(&program, &["auth", "login"], &folders).unwrap();
        let words: Vec<_> = command.get_args().collect();
        let wanted = [
            "-e",
            "/bin/sh",
            "-c",
            KEPT_OPEN,
            "/usr/bin/claude",
            "auth",
            "login",
        ];
        assert_eq!(words, wanted);
    }

    fn look(folder: &Path, book: Option<&Book>) -> (Result<(), String>, Accounts, Receiver<()>) {
        let (tell, told) = channel();
        let tell = Mutex::new(tell);
        let ring = Arc::new(move || {
            let _ = tell.lock().unwrap().send(());
        });
        let places = Places {
            programs: vec![folder.to_owned()],
            ..Places::inside(folder)
        };
        let accounts = Accounts::new(&places, ring);
        let looked = Partner::ALL.map(|partner| accounts.look(partner, book));
        let looked = looked.into_iter().collect();
        (looked, accounts, told)
    }

    #[test]
    fn the_state_of_every_program_is_told() {
        let folder = tempfile::tempdir().unwrap();
        let add = |name, script| add_program(folder.path(), name, script);
        add(
            "claude",
            r#"echo '{"loggedIn":true,"email":"a@example.org"}'"#,
        );
        add("grok", "echo 'You are not authenticated.'");
        let (looked, accounts, told) = look(folder.path(), None);
        looked.unwrap();
        for _ in 0..10 {
            told.recv_timeout(Duration::from_secs(5)).unwrap();
        }
        let [claude, grok, gemini] = accounts.read();
        assert_eq!(claude.account, Account::In("a@example.org".into()));
        assert_eq!(claude.models.len(), 4);
        assert_eq!(grok.account, Account::Out);
        assert_eq!(gemini.account, Account::Missing);
    }

    #[test]
    fn a_program_is_found_without_being_started() {
        let folder = tempfile::tempdir().unwrap();
        let mark = folder.path().join("started");
        add_program(folder.path(), "grok", &format!("touch {}", mark.display()));
        let places = Places {
            programs: vec![folder.path().to_owned()],
            ..Places::inside(folder.path())
        };
        let accounts = Accounts::new(&places, Arc::new(|| ()));
        accounts.find();
        let known = accounts.read().map(|ai| ai.account);
        assert_eq!(
            known,
            [Account::Missing, Account::Unknown, Account::Missing]
        );
        std::thread::sleep(Duration::from_millis(50));
        assert!(!mark.exists());
        std::fs::remove_file(folder.path().join("grok")).unwrap();
        accounts.find();
        assert_eq!(accounts.read()[1].account, Account::Missing);
    }

    #[test]
    fn a_private_book_starts_no_program_for_an_account() {
        let folder = tempfile::tempdir().unwrap();
        let mut book = Book::new("a");
        book.is_private = true;
        let (looked, accounts, told) = look(folder.path(), Some(&book));
        assert!(looked.is_err());
        assert!(accounts.sign_in(Partner::Claude, Some(&book)).is_err());
        assert!(told.recv_timeout(Duration::from_millis(50)).is_err());
        let known = accounts.read().map(|ai| ai.account);
        assert_eq!(known, [const { Account::Unknown }; 3]);
    }

    #[test]
    #[ignore = "asks the real programs"]
    fn the_real_programs_tell_their_state() {
        let accounts = Accounts::new(&Places::new(Path::new("/tmp")), Arc::new(|| ()));
        for partner in Partner::ALL {
            accounts.look(partner, None).unwrap();
        }
        std::thread::sleep(Duration::from_secs(8));
        for (partner, ai) in Partner::ALL.into_iter().zip(accounts.read()) {
            let account = match ai.account {
                Account::In(name) => format!("signed in, a name of {} letters", name.len()),
                other => format!("{other:?}"),
            };
            println!("{}: {account}, {} models", partner.name(), ai.models.len());
            assert!(!account.contains("Unknown"));
        }
    }
}
