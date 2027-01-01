use super::*;
use crate::mind::pretend;
use crate::process::tests::add_program;
use quill_mate::{Form, Job, Side};
use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::{Arc, Mutex};
use std::thread;

const LONG: Duration = Duration::from_secs(5);
const MIND: Mind = Mind::Nemo;
const OLLAMA: &str = r#"echo $$ >> pids
printf '%s\n' "$*" "$OLLAMA_NO_CLOUD" "$OLLAMA_MODELS" "$HOME" "$SECRET" > start
echo "$OLLAMA_HOST" > host
exec /bin/sleep 60"#;
const CLAUDE: &str = r#"printf '%s\n' "$*" >> arguments
echo $$ >> pids
say() { printf '{"type":"stream_event","event":{"delta":{"text":"%s"}}}\n' "$1"; }
read -r line
printf '%s\n' "$line" >> told
case "$line" in
*slow*) say 'One. '; exec sleep 60;;
*bad*) echo 'Please run /login' >&2; exit 1;;
*silent*) exec sleep 60;;
*tool*) echo '{"type":"assistant","message":{"content":[{"type":"tool_use"}]}}'; exec sleep 60;;
*never*) echo '{"type":"result","is_error":false,"stop_reason":"refusal"}'; exec sleep 60;;
esac
say 'The door '
say 'opened.'
echo '{"type":"result","is_error":false}'
exec sleep 60"#;
const GROK: &str = r#"cat > told
echo 'The door opened.'
echo 'Nobody came.'"#;

struct Home {
    desk: Desk,
    folder: tempfile::TempDir,
    game: Arc<Mutex<Option<String>>>,
    asked: Arc<Mutex<Vec<Value>>>,
    is_over: Arc<AtomicBool>,
}

fn answer(mut stream: TcpStream, asked: &Mutex<Vec<Value>>) -> Option<()> {
    let mut reader = BufReader::new(stream.try_clone().ok()?);
    let (mut line, mut size) = (String::new(), 0);
    while line != "\r\n" {
        line.clear();
        if reader.read_line(&mut line).ok()? == 0 {
            return None;
        }
        if let Some(length) = line.strip_prefix("Content-Length: ") {
            size = length.trim().parse().ok()?;
        }
    }
    let mut body = vec![0; size];
    reader.read_exact(&mut body).ok()?;
    let body: Value = serde_json::from_slice(&body).ok()?;
    let messages = body["messages"].as_array()?;
    let last = messages.last()?["content"].as_str()?.to_owned();
    asked.lock().unwrap().push(body);
    if last.contains("missing") {
        let words = "HTTP/1.0 404 Not Found\r\n\r\n{\"error\":\"model not found\"}";
        return stream.write_all(words.as_bytes()).ok();
    }
    stream.write_all(b"HTTP/1.0 200 OK\r\n\r\n").ok()?;
    let mut say = |words: &str| {
        let line = json!({"message": {"content": words}, "done": false});
        writeln!(stream, "{line}").ok()
    };
    say("The lamp ")?;
    if last.contains("slow") {
        let mut end = [0];
        return stream.read(&mut end).ok().map(drop);
    }
    if last.contains("quick") {
        (0..300).try_for_each(|_| say("and "))?;
    }
    say("burned.")?;
    let end = json!({"message": {"content": ""}, "done": true});
    writeln!(stream, "{end}").ok()
}

fn serve(host: PathBuf, asked: Arc<Mutex<Vec<Value>>>, is_over: Arc<AtomicBool>) {
    while !is_over.load(Relaxed) {
        thread::sleep(Duration::from_millis(5));
        let address = fs::read_to_string(&host).unwrap_or_default();
        let Some(address) = address.strip_suffix('\n') else {
            continue;
        };
        fs::remove_file(&host).unwrap();
        let listener = TcpListener::bind(address).unwrap();
        let asked = asked.clone();
        thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let asked = asked.clone();
                thread::spawn(move || answer(stream, &asked));
            }
        });
    }
}

fn is_running(id: &str) -> bool {
    let stat = fs::read_to_string(format!("/proc/{id}/stat"));
    stat.is_ok_and(|stat| !stat.contains(") Z "))
}

fn wait(is_true: impl Fn() -> bool) {
    let end = Instant::now() + LONG;
    while !is_true() {
        assert!(Instant::now() < end, "it did not happen");
        thread::sleep(Duration::from_millis(5));
    }
}

impl Home {
    fn new() -> Self {
        Self::with(|_| ())
    }

    fn with(change: impl FnOnce(&mut Ways)) -> Self {
        let folder = tempfile::tempdir().unwrap();
        let programs = folder.path().join("programs");
        fs::create_dir(&programs).unwrap();
        add_program(&programs, "ollama", OLLAMA);
        add_program(&programs, "claude", CLAUDE);
        add_program(&programs, "grok", GROK);
        let data = folder.path().join("data");
        pretend(&data.join("mind"), MIND);
        let game = Arc::<Mutex<Option<String>>>::default();
        let playing = game.clone();
        let mut ways = Ways {
            places: Places {
                programs: vec![programs],
                ..Places::inside(&data)
            },
            ring: Arc::new(|| ()),
            playing: Box::new(move || playing.lock().unwrap().clone()),
            patience: LONG,
            unused: LONG,
            looks: Duration::from_millis(20),
        };
        change(&mut ways);
        let (asked, is_over) = (Arc::<Mutex<Vec<Value>>>::default(), Arc::default());
        let host = data.join("mind/home/host");
        let (own, over) = (asked.clone(), Arc::clone(&is_over));
        thread::spawn(move || serve(host, own, over));
        Self {
            desk: Desk::with(ways),
            folder,
            game,
            asked,
            is_over,
        }
    }

    fn mind(&self) -> PathBuf {
        self.folder.path().join("data/mind/home")
    }

    fn hosted(&self, file: &str) -> String {
        let path = self.folder.path().join("data/hosted").join(file);
        fs::read_to_string(path).unwrap_or_default()
    }

    fn servers(&self) -> Vec<String> {
        let ids = fs::read_to_string(self.mind().join("pids")).unwrap_or_default();
        ids.lines().map(str::to_owned).collect()
    }

    fn news(&self) -> (u32, News) {
        self.desk.news.recv_timeout(LONG).unwrap()
    }

    fn ask(&self, who: &Who, number: u32, words: &str) {
        let book = Book::new("a");
        self.desk
            .ask(who, &question(number, words), &book, false)
            .unwrap();
    }

    fn plays(&self, game: Option<&str>) {
        *self.game.lock().unwrap() = game.map(str::to_owned);
    }
}

impl Drop for Home {
    fn drop(&mut self) {
        self.is_over.store(true, Relaxed);
    }
}

fn question(number: u32, words: &str) -> Question {
    Question {
        number,
        job: Job::Tell,
        system: "You write a book.".into(),
        turns: vec![
            (Side::Asks, "She lit the lamp.".into()),
            (Side::Answers, "It was cold.".into()),
        ],
        words: words.into(),
        form: None,
        length: 120,
        heat: 0.75,
        can_leave: false,
    }
}

fn own() -> Who {
    Who::Own { mind: MIND }
}

fn hosted(partner: Partner) -> Who {
    Who::Hosted {
        partner,
        model: Some("neon".into()),
    }
}

fn piece(words: &str) -> News {
    News::Piece(words.into())
}

#[test]
fn a_local_model_answers_piece_by_piece() {
    let home = Home::new();
    home.ask(&own(), 7, "Go on.");
    let news = [home.news(), home.news(), home.news()];
    let end = News::End("The lamp burned.".into());
    let wanted = [piece("The lamp "), piece("burned."), end];
    assert_eq!(news, wanted.map(|news| (7, news)));
    let form = Form::default().text("title", "a title");
    let asks = Question {
        form: Some(form.clone()),
        ..question(8, "Name it.")
    };
    let book = Book::new("a");
    home.desk.ask(&own(), &asks, &book, true).unwrap();
    wait(|| home.asked.lock().unwrap().len() == 2);
    let asked = home.asked.lock().unwrap().clone();
    assert_eq!(asked[0]["model"], "mistral-nemo:12b");
    assert_eq!(asked[0]["options"]["num_predict"], 120);
    assert_eq!(asked[0]["options"]["temperature"], 0.75);
    assert_eq!(asked[0]["messages"].as_array().unwrap().len(), 4);
    assert!(asked[0]["format"].is_null() && asked[0]["think"] == false);
    assert_eq!(asked[1]["format"], form.schema());
    assert_eq!(home.servers().len(), 1);
    let start = fs::read_to_string(home.mind().join("start")).unwrap();
    let models = home.folder.path().join("data/mind/models");
    let own = home.mind();
    let wanted = format!("serve\n1\n{}\n{}\n\n", models.display(), own.display());
    assert_eq!(start, wanted);
}

#[test]
fn words_that_come_quickly_are_told_together_and_none_is_lost() {
    let home = Home::new();
    home.ask(&own(), 1, "A quick one.");
    let (mut told, mut pieces, start) = (String::new(), 0, Instant::now());
    let end = loop {
        match home.news().1 {
            News::Piece(words) => (pieces, _) = (pieces + 1, told.push_str(&words)),
            other => break other,
        }
    };
    let whole = format!("The lamp {}burned.", "and ".repeat(300));
    assert_eq!((told, end), (whole.clone(), News::End(whole)));
    let most = start.elapsed().as_millis() / PAUSE.as_millis() + 3;
    assert!((2..=most).contains(&pieces), "{pieces} of {most}");
}

#[test]
fn the_own_server_ends_with_the_desk_and_when_it_is_not_used() {
    let home = Home::with(|ways| ways.unused = Duration::from_millis(100));
    home.ask(&own(), 1, "Go on.");
    wait(|| !home.servers().is_empty());
    let first = home.servers().remove(0);
    wait(|| !is_running(&first));
    let news = [home.news(), home.news(), home.news()];
    assert!(matches!(news[2].1, News::End(_)));
    home.ask(&own(), 2, "A slow one.");
    wait(|| home.servers().len() == 2);
    let second = home.servers().remove(1);
    thread::sleep(Duration::from_millis(200));
    assert!(is_running(&second));
    drop(home);
    assert!(!is_running(&second));
}

#[test]
fn a_question_waits_while_a_game_runs_and_goes_on_after_it() {
    let home = Home::new();
    home.plays(Some("Wow"));
    home.ask(&own(), 1, "Go on.");
    assert_eq!(home.news(), (1, News::Waits("Wow".into())));
    thread::sleep(Duration::from_millis(100));
    assert!(home.servers().is_empty() && home.desk.take().is_empty());
    home.plays(None);
    let news = [home.news(), home.news(), home.news()];
    assert_eq!(news[2], (1, News::End("The lamp burned.".into())));
}

#[test]
fn the_model_leaves_the_card_when_a_game_starts() {
    let home = Home::new();
    home.ask(&own(), 1, "A slow one.");
    assert_eq!(home.news(), (1, piece("The lamp ")));
    let server = home.servers().remove(0);
    assert!(is_running(&server));
    home.plays(Some("Wow"));
    assert_eq!(home.news(), (1, News::Waits("Wow".into())));
    wait(|| !is_running(&server));
    home.ask(&hosted(Partner::Claude), 2, "Go on.");
    assert_eq!(home.news(), (2, piece("The door ")));
    home.plays(None);
    wait(|| home.servers().len() == 2);
    home.plays(Some("Wow"));
    wait(|| home.desk.take().contains(&(1, News::Waits("Wow".into()))));
    home.desk.wait_for_games(false);
    assert_eq!(home.news(), (1, piece("The lamp ")));
}

#[test]
fn a_stopped_question_says_nothing_more() {
    let home = Home::new();
    home.ask(&own(), 1, "A slow one.");
    home.ask(&hosted(Partner::Claude), 2, "A slow one.");
    let mut news = [home.news(), home.news()];
    news.sort_by_key(|(number, _)| *number);
    assert_eq!(news, [(1, piece("The lamp ")), (2, piece("One. "))]);
    let program = home.hosted("pids").trim().to_owned();
    home.desk.stop(2);
    wait(|| !is_running(&program));
    home.desk.stop_all();
    home.ask(&own(), 3, "Go on.");
    assert_eq!(home.news(), (3, piece("The lamp ")));
}

#[test]
fn a_hosted_program_gets_the_words_and_no_tools() {
    let home = Home::new();
    home.ask(&hosted(Partner::Claude), 1, "Go on.");
    let news = [home.news(), home.news(), home.news()];
    let end = News::End("The door opened.".into());
    let wanted = [piece("The door "), piece("opened."), end];
    assert_eq!(news, wanted.map(|news| (1, news)));
    let told: Value = serde_json::from_str(&home.hosted("told")).unwrap();
    let words = "She lit the lamp.\n\nIt was cold.\n\nGo on.";
    assert_eq!(told["message"]["content"], words);
    let arguments = home.hosted("arguments");
    assert!(arguments.contains("--tools  --system-prompt You write a book. --model neon"));
    let program = home.hosted("pids").trim().to_owned();
    wait(|| !is_running(&program));
    home.ask(&hosted(Partner::Grok), 2, "Go on.");
    let news = [home.news(), home.news(), home.news()];
    let text = "The door opened.\nNobody came.\n";
    assert_eq!(news[2], (2, News::End(text.into())));
    assert_eq!(home.hosted("told"), format!("{words}\n"));
    assert!(home.servers().is_empty());
}

#[test]
fn problems_are_told_in_plain_words() {
    let home = Home::with(|ways| ways.patience = Duration::from_millis(400));
    let failed = |who: &Who, words: &str| {
        home.ask(who, 1, words);
        match home.news() {
            (1, News::Failed(words)) => words,
            (_, news) => panic!("{news:?}"),
        }
    };
    let claude = hosted(Partner::Claude);
    assert_eq!(failed(&claude, "bad"), "Claude is not signed in.");
    assert_eq!(failed(&claude, "silent"), "Claude gave no answer.");
    let told = failed(&claude, "tool");
    assert!(told.starts_with("Claude wanted to use a tool"));
    let gemini = hosted(Partner::Gemini);
    let told = failed(&gemini, "Go on.");
    assert_eq!(told, "The program \u{201c}agy\u{201d} is not installed.");
    let bolt = Who::Own { mind: Mind::Bolt };
    let told = failed(&bolt, "Go on.");
    assert_eq!(told, "Nemotron 3.5 Bolt E2B is not on this computer.");
    let told = failed(&own(), "missing");
    assert_eq!(told, "Mistral Nemo 12B is not on this computer.");
    home.ask(&claude, 2, "never");
    assert_eq!(home.news(), (2, News::Declined));
}

#[test]
fn a_private_book_reaches_no_hosted_program() {
    let home = Home::new();
    let mut book = Book::new("a");
    let ask = |partner, book: &Book, is_local| {
        let who = hosted(partner);
        home.desk.ask(&who, &question(1, "Go on."), book, is_local)
    };
    for partner in Partner::ALL {
        assert_eq!(ask(partner, &book, true).unwrap_err(), crate::wall::LOCAL);
    }
    book.is_private = true;
    for partner in Partner::ALL {
        for is_local in [false, true] {
            let told = ask(partner, &book, is_local);
            assert_eq!(told.unwrap_err(), crate::wall::WALLED);
        }
    }
    thread::sleep(Duration::from_millis(100));
    assert!(home.desk.take().is_empty());
    assert!(!home.folder.path().join("data/hosted").exists());
    let local = home.desk.ask(&own(), &question(1, "Go on."), &book, true);
    local.unwrap();
    assert_eq!(home.news(), (1, piece("The lamp ")));
}

#[test]
fn a_book_that_becomes_private_ends_the_hosted_answers() {
    let home = Home::new();
    let mut book = Book::new("a");
    home.ask(&hosted(Partner::Claude), 1, "A slow one.");
    assert_eq!(home.news(), (1, piece("One. ")));
    home.desk.keep_to(&book);
    thread::sleep(Duration::from_millis(50));
    assert!(home.desk.take().is_empty());
    book.is_private = true;
    home.desk.keep_to(&book);
    assert_eq!(home.news(), (1, News::Failed(crate::wall::WALLED.into())));
    let program = home.hosted("pids").trim().to_owned();
    wait(|| !is_running(&program));
}

#[test]
fn a_new_question_with_the_same_number_replaces_the_old_one() {
    let home = Home::new();
    home.ask(&own(), 1, "A slow one.");
    assert_eq!(home.news(), (1, piece("The lamp ")));
    home.ask(&own(), 1, "Go on.");
    let news = [home.news(), home.news(), home.news()];
    assert_eq!(news[2], (1, News::End("The lamp burned.".into())));
}
