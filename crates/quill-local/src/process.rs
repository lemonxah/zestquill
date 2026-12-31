use crate::desk::Order;
use rustix::process::{Pid, Signal, kill_process_group};
use std::io::{BufRead, BufReader, Read, Write};
use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;

const MOST: u64 = 4096;
const LONGEST: u64 = 4 * 1024 * 1024;
const OF_ZESTMATE: &str = "ZESTMATE_CHAT";
const KEYS: [&str; 6] = [
    "ANTHROPIC_API_KEY",
    "ANTHROPIC_AUTH_TOKEN",
    "GEMINI_API_KEY",
    "GOOGLE_API_KEY",
    "GROK_API_KEY",
    "XAI_API_KEY",
];

pub struct Process {
    child: Child,
    input: Arc<Mutex<Option<ChildStdin>>>,
}

pub fn without_keys(command: &mut Command) -> &mut Command {
    for key in KEYS {
        command.env_remove(key);
    }
    command.env(OF_ZESTMATE, "1")
}

pub fn lines(from: impl Read, mut each: impl FnMut(String)) -> std::io::Result<()> {
    let mut from = BufReader::new(from);
    loop {
        let mut line = Vec::new();
        if (&mut from).take(LONGEST).read_until(b'\n', &mut line)? == 0 {
            return Ok(());
        }
        let line = String::from_utf8_lossy(&line);
        each(line.trim_end_matches(['\n', '\r']).to_owned());
    }
}

fn reason(errors: impl Read) -> String {
    let mut text = Vec::new();
    let mut errors = errors.take(MOST);
    let _ = errors.read_to_end(&mut text);
    let _ = std::io::copy(&mut errors.into_inner(), &mut std::io::sink());
    String::from_utf8_lossy(&text).trim().to_owned()
}

impl Process {
    pub fn start(
        mut command: Command,
        folder: &Path,
        link: u32,
        told: &Sender<Order>,
        words: String,
        stays_open: bool,
    ) -> Result<Self, String> {
        std::fs::create_dir_all(folder).map_err(|error| error.to_string())?;
        without_keys(&mut command)
            .current_dir(folder)
            .process_group(0)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        let mut child = command.spawn().map_err(|error| error.to_string())?;
        let pipes = child.stdout.take().zip(child.stderr.take());
        let (output, errors) = pipes.ok_or("no pipe")?;
        let mut to = child.stdin.take().ok_or("no pipe")?;
        let input = Arc::<Mutex<Option<ChildStdin>>>::default();
        let own = Self {
            child,
            input: input.clone(),
        };
        thread::spawn(move || {
            let is_told = to.write_all(words.as_bytes()).and_then(|()| to.flush());
            if is_told.is_ok() && stays_open {
                *input.lock().unwrap_or_else(PoisonError::into_inner) = Some(to);
            }
        });
        let told = told.clone();
        let errors = thread::spawn(move || reason(errors));
        thread::spawn(move || {
            let _ = lines(output, |line| drop(told.send(Order::Line(link, line))));
            let reason = errors.join().unwrap_or_default();
            let _ = told.send(Order::Ended(link, reason));
        });
        Ok(own)
    }
}

impl Drop for Process {
    fn drop(&mut self) {
        if matches!(self.child.try_wait(), Ok(None)) {
            let _ = kill_process_group(Pid::from_child(&self.child), Signal::TERM);
        }
        let _ = self.child.kill();
        let _ = self.child.wait();
        let _ = self.input.lock().map(|mut input| input.take());
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;

    pub fn add_program(folder: &Path, program: &str, script: &str) {
        let write = r#"printf '#!/bin/sh\n%s\n' "$2" > "$1" && chmod +x "$1""#;
        let written = Command::new("/bin/sh")
            .args(["-c", write, "sh"])
            .arg(folder.join(program))
            .arg(script)
            .status();
        assert!(written.unwrap().success());
    }

    #[test]
    fn lines_have_an_end_and_a_longest_size() {
        let read = |from: &[u8]| {
            let mut all = Vec::new();
            lines(from, |line| all.push(line)).unwrap();
            all
        };
        assert_eq!(read(b"one\r\ntwo\n\nthree"), ["one", "two", "", "three"]);
        assert_eq!(read(b"\xff\n"), ["\u{fffd}"]);
        let long = vec![b'a'; LONGEST as usize + 5];
        let sizes: Vec<usize> = read(&long).iter().map(String::len).collect();
        assert_eq!(sizes, [LONGEST as usize, 5]);
    }

    #[test]
    fn no_key_is_handed_on() {
        let mut command = Command::new("claude");
        let known: Vec<_> = without_keys(&mut command).get_envs().collect();
        for key in KEYS {
            assert!(known.contains(&(key.as_ref(), None)), "{key}");
        }
    }

    #[test]
    fn a_program_that_reads_nothing_blocks_nobody() {
        let folder = tempfile::tempdir().unwrap();
        let (told, orders) = std::sync::mpsc::channel();
        let mut command = Command::new("/bin/sh");
        command.args(["-c", "exec sleep 60"]);
        let words = "word ".repeat(100_000);
        let process = Process::start(command, folder.path(), 3, &told, words, true).unwrap();
        drop(process);
        let patience = std::time::Duration::from_secs(5);
        let end = orders.recv_timeout(patience).unwrap();
        assert!(matches!(end, Order::Ended(3, _)));
    }
}
