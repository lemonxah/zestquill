use super::{Model, Store, percent};
use sha2::{Digest, Sha256};
use std::fs::{self, File};
use std::io::{self, ErrorKind, Read, Seek, Write};
use std::os::unix::fs::MetadataExt;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
use std::sync::mpsc::{Receiver, channel};
use std::sync::{Arc, Mutex, PoisonError};

const PART: usize = 64 * 1024;
const NO_PARTS: i32 = 33;
const HTTPS: &str = "=https";
const WRONG: &str = "the file is not the expected one";
const LOST: &str = "the connection was lost";
const FULL: &str = "the file can not be written, is the disk full?";
const STOPPED: &str = "it was stopped";
const DARK: &str = "the begun file can not be read";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Broken {
    Kept,
    Dropped,
}

pub struct Fetch {
    size: u64,
    shared: Arc<Watch>,
    ended: Receiver<Result<(), String>>,
}

#[derive(Default)]
struct Watch {
    got: AtomicU64,
    is_stopped: AtomicBool,
    program: Mutex<Option<Child>>,
}

struct Part<'a> {
    model: &'a Model,
    file: File,
    sum: Sha256,
    length: u64,
}

fn curl(address: &str, from: u64, protocol: &str) -> Command {
    let mut curl = Command::new("curl");
    curl.args(["--disable", "--silent", "--fail", "--location"]);
    curl.args(["--proto", protocol, "--proto-redir", protocol]);
    curl.args(["--connect-timeout", "20", "--max-redirs", "5"]);
    curl.args(["--speed-limit", "1000", "--speed-time", "30"]);
    if from > 0 {
        curl.args(["--continue-at", &from.to_string()]);
    }
    curl.arg("--").arg(address);
    curl
}

fn reason(code: Option<i32>) -> &'static str {
    match code {
        Some(5..=7 | 35 | 60) => "the server can not be reached",
        Some(22) => "the server does not have the file",
        Some(28) => "the connection is too slow",
        _ => LOST,
    }
}

impl Watch {
    fn stop(&self) {
        self.is_stopped.store(true, Relaxed);
        self.end();
    }

    fn end(&self) -> Option<i32> {
        let program = self.program.lock();
        let program = program.unwrap_or_else(PoisonError::into_inner).take();
        let mut program = program?;
        let _ = program.kill();
        program.wait().ok()?.code()
    }

    fn code(&self) -> Option<i32> {
        let program = self.program.lock();
        let program = program.unwrap_or_else(PoisonError::into_inner).take();
        program?.wait().ok()?.code()
    }

    fn start(&self, mut command: Command) -> Result<impl Read + use<>, String> {
        command.stdin(Stdio::null()).stdout(Stdio::piped());
        let program = command.stderr(Stdio::null()).spawn();
        let mut program = program.map_err(|error| match error.kind() {
            ErrorKind::NotFound => "the program curl is not installed".into(),
            _ => error.to_string(),
        })?;
        let from = program.stdout.take();
        let own = self.program.lock();
        *own.unwrap_or_else(PoisonError::into_inner) = Some(program);
        if self.is_stopped.load(Relaxed) {
            self.end();
        }
        from.ok_or(LOST.into())
    }

    fn check(&self) -> Result<(), &'static str> {
        let is_stopped = self.is_stopped.load(Relaxed);
        if is_stopped { Err(STOPPED) } else { Ok(()) }
    }
}

fn open(path: &Path) -> io::Result<File> {
    loop {
        let mut options = File::options();
        let options = options.read(true).write(true).create(true).truncate(false);
        let file = options.open(path)?;
        file.lock()?;
        if file.metadata()?.nlink() > 0 {
            return Ok(file);
        }
    }
}

fn read(from: &mut impl Read, room: &mut [u8]) -> io::Result<usize> {
    loop {
        match from.read(room) {
            Err(error) if error.kind() == ErrorKind::Interrupted => {}
            read => return read,
        }
    }
}

impl Part<'_> {
    fn weigh(&mut self, watch: &Watch) -> Result<(), &'static str> {
        let length = self.file.metadata().map_or(0, |known| known.len());
        if length > self.model.size {
            return self.clear();
        }
        watch.got.store(length, Relaxed);
        let mut room = vec![0; PART];
        while self.length < length {
            watch.check()?;
            let count = read(&mut self.file, &mut room).map_err(|_| DARK)?;
            if count == 0 {
                break;
            }
            self.sum.update(&room[..count]);
            self.length += count as u64;
        }
        Ok(())
    }

    fn clear(&mut self) -> Result<(), &'static str> {
        (self.sum, self.length) = (Sha256::new(), 0);
        self.file.rewind().map_err(|_| FULL)?;
        self.file.set_len(0).map_err(|_| FULL)
    }

    fn add(
        &mut self,
        mut from: impl Read,
        watch: &Watch,
        ring: &dyn Fn(),
    ) -> Result<(), &'static str> {
        let mut room = vec![0; PART];
        let mut told = percent(self.length, self.model.size);
        loop {
            let count = read(&mut from, &mut room);
            watch.check()?;
            let count = count.map_err(|_| LOST)?;
            if count == 0 {
                return Ok(());
            }
            if self.length + count as u64 > self.model.size {
                return Err(WRONG);
            }
            self.file.write_all(&room[..count]).map_err(|_| FULL)?;
            self.sum.update(&room[..count]);
            self.length += count as u64;
            watch.got.store(self.length, Relaxed);
            let now = percent(self.length, self.model.size);
            if now != told {
                told = now;
                ring();
            }
        }
    }

    fn is_right(&self) -> bool {
        let sum = self.sum.clone().finalize();
        let sum: String = sum.iter().map(|part| format!("{part:02x}")).collect();
        sum == self.model.sum
    }
}

fn load(
    part: &mut Part,
    command: impl Fn(u64) -> Command,
    watch: &Watch,
    ring: &dyn Fn(),
) -> Result<(), String> {
    part.weigh(watch)?;
    let mut is_again = false;
    while part.length < part.model.size {
        let from = part.length;
        let stream = watch.start(command(from))?;
        let added = part.add(stream, watch, ring);
        if added.is_err() {
            watch.end();
        }
        added?;
        if part.length == part.model.size {
            watch.code();
            break;
        }
        let code = watch.code();
        watch.check()?;
        let has_none = code == Some(NO_PARTS) && part.length == from;
        if !has_none || std::mem::replace(&mut is_again, true) {
            return Err(reason(code).into());
        }
        part.clear()?;
    }
    if part.is_right() {
        part.file.sync_all().map_err(|_| FULL.into())
    } else {
        Err(WRONG.into())
    }
}

fn get(
    command: impl Fn(u64) -> Command,
    model: &Model,
    store: &Store,
    broken: Broken,
    watch: &Watch,
    ring: &dyn Fn(),
) -> Result<(), String> {
    fs::create_dir_all(&store.folder).map_err(|error| error.to_string())?;
    store.remove_old_parts(model);
    let path = store.part(model);
    let file = open(&path).map_err(|error| error.to_string())?;
    let mut part = Part {
        model,
        file,
        sum: Sha256::new(),
        length: 0,
    };
    let loaded = if store.has(model) {
        let _ = fs::remove_file(&path);
        return Ok(());
    } else {
        load(&mut part, command, watch, ring)
    };
    let kept = loaded.and_then(|()| {
        watch.check()?;
        fs::rename(&path, store.path(model)).map_err(|_| FULL.into())
    });
    let is_kept = broken == Broken::Kept && part.length > 0;
    if kept.as_ref().is_err_and(|problem| problem == WRONG) || kept.is_err() && !is_kept {
        let _ = fs::remove_file(&path);
    }
    kept
}

impl Fetch {
    pub fn start(
        model: &'static Model,
        store: Store,
        broken: Broken,
        ring: impl Fn() + Send + 'static,
    ) -> Self {
        let command = |from| curl(model.address, from, HTTPS);
        Self::with(command, model, store, broken, ring)
    }

    fn with(
        command: impl Fn(u64) -> Command + Send + 'static,
        model: &'static Model,
        store: Store,
        broken: Broken,
        ring: impl Fn() + Send + 'static,
    ) -> Self {
        let (tell, ended) = channel();
        let shared = Arc::<Watch>::default();
        shared.got.store(store.kept(model), Relaxed);
        let watch = shared.clone();
        std::thread::spawn(move || {
            let _ = tell.send(get(command, model, &store, broken, &watch, &ring));
            ring();
        });
        Self {
            size: model.size,
            shared,
            ended,
        }
    }

    pub fn got(&self) -> u64 {
        self.shared.got.load(Relaxed)
    }

    pub fn percent(&self) -> u8 {
        percent(self.got(), self.size)
    }

    pub fn ended(&self) -> Option<Result<(), String>> {
        self.ended.try_recv().ok()
    }
}

impl Drop for Fetch {
    fn drop(&mut self) {
        self.shared.stop();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{BufRead, BufReader};
    use std::net::{Ipv4Addr, TcpListener};
    use std::time::Duration;

    const PATIENCE: Duration = Duration::from_secs(5);
    const ENDLESS: &str = "while printf h; do sleep 0.01; done";

    static TINY: Model = Model {
        address: "https://example.net/tiny.bin",
        file: "tiny.bin",
        size: 6,
        sum: "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824",
    };
    static HELLO: Model = Model {
        file: "hello.bin",
        size: 5,
        ..TINY
    };
    static BIGGER: Model = Model {
        file: "bigger.bin",
        size: 1000,
        ..TINY
    };

    fn shell(script: &str) -> impl Fn(u64) -> Command + Send + use<> {
        let script = script.to_owned();
        move |from| {
            let mut shell = Command::new("sh");
            shell.args(["-c", &script, "sh", &from.to_string()]);
            shell
        }
    }

    fn files(store: &Store) -> Vec<(String, String)> {
        let files = fs::read_dir(&store.folder).unwrap().flatten().map(|file| {
            let name = file.file_name().to_string_lossy().into_owned();
            (name, fs::read_to_string(file.path()).unwrap())
        });
        files.collect()
    }

    fn end(fetch: &Fetch) -> Result<(), String> {
        fetch.ended.recv_timeout(PATIENCE).unwrap()
    }

    fn wait(is_true: impl Fn() -> bool) {
        while !is_true() {
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    struct Place {
        _data: tempfile::TempDir,
        store: Store,
    }

    impl Place {
        fn new(begun: &str) -> Self {
            let data = tempfile::tempdir().unwrap();
            let store = Store::new(data.path().join("speech"));
            if !begun.is_empty() {
                fs::create_dir(&store.folder).unwrap();
                fs::write(store.part(&HELLO), begun).unwrap();
            }
            Self { _data: data, store }
        }

        fn start(&self, script: &str, model: &'static Model, broken: Broken) -> Fetch {
            Fetch::with(shell(script), model, self.store.clone(), broken, || ())
        }
    }

    fn named(name: &str, words: &str) -> Vec<(String, String)> {
        vec![(name.to_owned(), words.to_owned())]
    }

    #[test]
    fn only_the_whole_and_right_file_is_kept() {
        let run = |script, model| {
            let place = Place::new("");
            let fetch = place.start(script, model, Broken::Dropped);
            (end(&fetch), files(&place.store), fetch.percent())
        };
        let kept = (Ok(()), named("hello.bin", "hello"), 100);
        assert_eq!(run("printf hello", &HELLO), kept);
        for (script, model, problem) in [
            ("printf hallo", &HELLO, WRONG),
            ("printf 'hello there'", &HELLO, WRONG),
            ("printf hel; exit 18", &HELLO, LOST),
            ("exit 6", &HELLO, "the server can not be reached"),
            ("exit 22", &HELLO, "the server does not have the file"),
            ("printf hello; exit 28", &TINY, "the connection is too slow"),
        ] {
            let (ended, files, _) = run(script, model);
            assert_eq!((ended, files), (Err(problem.into()), vec![]), "{script}");
        }
    }

    #[test]
    fn a_broken_download_goes_on_where_it_was() {
        let place = Place::new("");
        let run = |script| {
            let fetch = place.start(script, &HELLO, Broken::Kept);
            let before = fetch.percent();
            (before, end(&fetch), files(&place.store))
        };
        let lost = || Err(LOST.to_owned());
        let part = |words| named("hello.bin.part", words);
        assert_eq!(run("exit 18"), (0, lost(), vec![]));
        assert_eq!(run("printf he; exit 18"), (0, lost(), part("he")));
        let rest = "[ $1 = 2 ] && printf l; exit 56";
        assert_eq!(run(rest), (40, lost(), part("hel")));
        let slow = "[ $1 = 3 ] && exit 28";
        let told = Err("the connection is too slow".to_owned());
        assert_eq!(run(slow), (60, told, part("hel")));
        let rest = "[ $1 = 3 ] && printf lo";
        assert_eq!(run(rest), (60, Ok(()), named("hello.bin", "hello")));
    }

    #[test]
    fn a_begun_file_is_checked_as_well() {
        let run = |begun, script| {
            let place = Place::new(begun);
            let fetch = place.start(script, &HELLO, Broken::Kept);
            (end(&fetch), files(&place.store))
        };
        let whole = || (Ok(()), named("hello.bin", "hello"));
        let wrong = || (Err(WRONG.to_owned()), vec![]);
        assert_eq!(run("hello", "exit 1"), whole());
        assert_eq!(run("hallo", "exit 1"), wrong());
        assert_eq!(run("ha", "printf llo"), wrong());
        assert_eq!(run("hello there", "[ $1 = 0 ] && printf hello"), whole());
        let no_parts = "[ $1 = 0 ] && printf hello || exit 33";
        assert_eq!(run("he", no_parts), whole());
        assert_eq!(run("he", "exit 33").0, Err(LOST.into()));
    }

    #[test]
    fn a_stopped_download_ends_the_program_at_once() {
        for (broken, count) in [(Broken::Dropped, 0), (Broken::Kept, 1)] {
            let place = Place::new("");
            let script = "printf hello; exec sleep 60";
            let fetch = place.start(script, &BIGGER, broken);
            wait(|| fetch.got() == 5);
            fetch.shared.stop();
            assert_eq!(end(&fetch), Err(STOPPED.into()));
            assert_eq!(files(&place.store).len(), count);
            assert_eq!(place.store.kept(&BIGGER), 5 * count as u64);
        }
    }

    #[test]
    fn a_stopped_download_does_not_harm_the_next_one() {
        for broken in [Broken::Dropped, Broken::Kept] {
            let place = Place::new("");
            let old = place.start(ENDLESS, &BIGGER, broken);
            wait(|| old.got() > 2);
            old.shared.is_stopped.store(true, Relaxed);
            let script = "head -c $((1000 - $1)) /dev/zero | tr '\\0' h";
            let new = place.start(script, &BIGGER, broken);
            assert_eq!(end(&old), Err(STOPPED.into()));
            assert_eq!(end(&new), Err(WRONG.into()));
            assert_eq!((new.got(), files(&place.store)), (1000, vec![]));
        }
    }

    fn serve(has_ranges: bool) -> (u16, Receiver<Option<usize>>) {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let port = listener.local_addr().unwrap().port();
        let (tell, told) = channel();
        std::thread::spawn(move || {
            for mut stream in listener.incoming().map_while(Result::ok) {
                let lines = BufReader::new(&stream).lines().map_while(Result::ok);
                let lines: Vec<String> = lines.take_while(|line| !line.is_empty()).collect();
                let range = lines
                    .iter()
                    .find_map(|line| line.strip_prefix("Range: bytes="));
                let range = range.map(|range| range.trim_end_matches('-').parse().unwrap());
                if tell.send(range).is_err() {
                    return;
                }
                let from = range.filter(|_| has_ranges).unwrap_or(0);
                let head = if from > 0 {
                    format!("206 Partial Content\r\nContent-Range: bytes {from}-4/5")
                } else {
                    "200 OK".into()
                };
                let left = 5 - from;
                let count = if range.is_none() && has_ranges {
                    2
                } else {
                    left
                };
                let body = &"hello"[from..from + count];
                let _ = write!(
                    stream,
                    "HTTP/1.1 {head}\r\nContent-Length: {left}\r\nConnection: close\r\n\r\n{body}"
                );
            }
        });
        (port, told)
    }

    #[test]
    fn curl_goes_on_at_a_server_that_breaks_off() {
        let (port, asked) = serve(true);
        let place = Place::new("");
        let run = |port| {
            let address = format!("http://127.0.0.1:{port}/hello.bin");
            let command = move |from| curl(&address, from, "=http");
            let fetch = Fetch::with(command, &HELLO, place.store.clone(), Broken::Kept, || ());
            (end(&fetch), files(&place.store))
        };
        let begun = (Err(LOST.to_owned()), named("hello.bin.part", "he"));
        assert_eq!(run(port), begun);
        let whole = (Ok(()), named("hello.bin", "hello"));
        assert_eq!(run(port), whole);
        assert_eq!(asked.try_iter().collect::<Vec<_>>(), [None, Some(2)]);
        place.store.remove(&HELLO).unwrap();
        fs::write(place.store.part(&HELLO), "he").unwrap();
        let (port, asked) = serve(false);
        assert_eq!(run(port), whole);
        assert_eq!(asked.try_iter().collect::<Vec<_>>(), [Some(2), None]);
    }

    #[test]
    fn a_missing_program_is_told() {
        let place = Place::new("");
        let none = place.store.path(&TINY);
        let command = move |_| Command::new(&none);
        let store = place.store.clone();
        let fetch = Fetch::with(command, &HELLO, store, Broken::Kept, || ());
        let told = Err("the program curl is not installed".to_owned());
        assert_eq!((end(&fetch), files(&place.store)), (told, vec![]));
    }

    #[test]
    fn curl_only_asks_for_the_rest() {
        let words = |from| {
            let curl = curl(HELLO.address, from, HTTPS);
            let words = curl.get_args().map(|word| word.to_string_lossy());
            words.collect::<Vec<_>>().join(" ")
        };
        assert!(!words(0).contains("continue"));
        let end = " --continue-at 7 -- https://example.net/tiny.bin";
        assert!(words(7).ends_with(end) && words(7).contains("--proto =https"));
    }
}
