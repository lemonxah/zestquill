use crate::programs::{folders, found};
use rustix::process::{Pid, Signal, kill_process_group};
use std::net::{Ipv4Addr, TcpListener};
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{Mutex, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

const PROGRAM: &str = "ollama";
const GUARD: &str = "setpriv";
const PATIENCE: Duration = Duration::from_millis(800);
const MOST_PORTS: usize = 64;
const PAUSE: Duration = Duration::from_millis(20);
const PASSED: [&str; 9] = [
    "LANG",
    "LD_LIBRARY_PATH",
    "CUDA_VISIBLE_DEVICES",
    "HIP_VISIBLE_DEVICES",
    "ROCR_VISIBLE_DEVICES",
    "HSA_OVERRIDE_GFX_VERSION",
    "GGML_VK_VISIBLE_DEVICES",
    "VK_DRIVER_FILES",
    "VK_ICD_FILENAMES",
];

pub struct Server {
    pub port: u16,
    child: Child,
}

pub fn has_ollama() -> bool {
    found(PROGRAM, &folders()).is_some()
}

pub fn trouble(name: &str, reason: &str) -> String {
    let reason = reason.to_lowercase();
    let has = |words: &[&str]| words.iter().any(|word| reason.contains(word));
    if has(&["not installed"]) {
        format!("The program \u{201c}{PROGRAM}\u{201d} is not installed.")
    } else if has(&["not here", "not found"]) {
        format!("{name} is not on this computer.")
    } else if has(&["newer version", "unknown model architecture"]) {
        format!("The program \u{201c}{PROGRAM}\u{201d} is too old for {name}.")
    } else if has(&["memory"]) {
        format!("{name} needs more memory than there is.")
    } else {
        format!("{name} does not answer right now.")
    }
}

fn guarded(program: &Path, programs: &[PathBuf]) -> Command {
    let mut command = match found(GUARD, programs) {
        Some(guard) => {
            let mut command = Command::new(guard);
            command.args(["--pdeathsig", "TERM", "--"]).arg(program);
            command
        }
        None => Command::new(program),
    };
    command.arg("serve");
    command
}

fn free_port() -> std::io::Result<u16> {
    static GIVEN: Mutex<Vec<u16>> = Mutex::new(Vec::new());
    let mut given = GIVEN.lock().unwrap_or_else(PoisonError::into_inner);
    let mut tried = Vec::new();
    loop {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?;
        let port = listener.local_addr()?.port();
        if !given.contains(&port) || tried.len() > MOST_PORTS {
            given.push(port);
            return Ok(port);
        }
        tried.push(listener);
    }
}

impl Server {
    pub fn start(folder: &Path, programs: &[PathBuf]) -> Result<Self, String> {
        let words = |error: std::io::Error| error.to_string();
        let program = found(PROGRAM, programs);
        let program = program.ok_or_else(|| format!("{PROGRAM} is not installed"))?;
        let home = folder.join("home");
        std::fs::create_dir_all(&home).map_err(words)?;
        let port = free_port().map_err(words)?;
        let path = std::env::join_paths(programs).unwrap_or_default();
        let passed = PASSED.into_iter();
        let passed = passed.filter_map(|name| Some((name, std::env::var_os(name)?)));
        let child = guarded(&program, programs)
            .env_clear()
            .envs(passed)
            .env("PATH", path)
            .env("HOME", &home)
            .env("OLLAMA_HOST", format!("{}:{port}", Ipv4Addr::LOCALHOST))
            .env("OLLAMA_MODELS", folder.join("models"))
            .env("OLLAMA_NO_CLOUD", "1")
            .env("OLLAMA_NOPRUNE", "1")
            .env("OLLAMA_NUM_PARALLEL", "1")
            .env("OLLAMA_MAX_LOADED_MODELS", "1")
            .env("OLLAMA_FLASH_ATTENTION", "1")
            .env("OLLAMA_KV_CACHE_TYPE", "q8_0")
            .current_dir(&home)
            .process_group(0)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(words)?;
        Ok(Self { port, child })
    }

    pub fn is_running(&mut self) -> bool {
        matches!(self.child.try_wait(), Ok(None))
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        if !self.is_running() {
            return;
        }
        let group = Pid::from_child(&self.child);
        let _ = kill_process_group(group, Signal::TERM);
        let end = Instant::now() + PATIENCE;
        while self.is_running() {
            if Instant::now() >= end {
                let _ = kill_process_group(group, Signal::KILL);
                let _ = self.child.wait();
                return;
            }
            thread::sleep(PAUSE);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::process::tests::add_program;

    #[test]
    fn the_server_ends_when_its_owner_is_gone_without_a_word() {
        let folder = tempfile::tempdir().unwrap();
        add_program(folder.path(), PROGRAM, "exec sleep 60");
        let programs = [folder.path().to_owned(), "/usr/bin".into()];
        let server = thread::scope(|scope| {
            let start = || Server::start(folder.path(), &programs).unwrap();
            let owner = scope.spawn(move || {
                let mut server = start();
                thread::sleep(Duration::from_millis(100));
                assert!(server.is_running());
                server
            });
            owner.join().unwrap()
        });
        let mut server = server;
        let end = Instant::now() + Duration::from_secs(5);
        while server.is_running() {
            assert!(Instant::now() < end);
            thread::sleep(PAUSE);
        }
    }

    #[test]
    fn a_problem_of_a_model_is_told_in_plain_words() {
        let told = |reason| trouble("Nemo", reason);
        assert!(told("ollama is not installed").contains("not installed"));
        assert!(told("Nemo is not here").contains("not on this computer"));
        assert!(told("model requires more system memory").contains("memory"));
        assert_eq!(told("EOF"), "Nemo does not answer right now.");
    }
}
