use crate::desk::Order;
use crate::process::lines;
use serde_json::Value;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{Ipv4Addr, Shutdown, TcpStream};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

const PATH: &str = "/api/chat";
const PAUSE: Duration = Duration::from_millis(25);
const PATIENCE: Duration = Duration::from_secs(20);
const MOST: u64 = 4096;
const FINE: &str = "200";
const SILENT: &str = "the server does not answer";

enum Link {
    Waiting,
    Open(TcpStream),
    Closed,
}

pub struct Request {
    link: Arc<Mutex<Link>>,
}

fn is_kept(link: &Mutex<Link>, stream: Option<&TcpStream>) -> bool {
    let mut link = link.lock().unwrap_or_else(PoisonError::into_inner);
    if matches!(*link, Link::Closed) {
        return false;
    }
    if let Some(stream) = stream.and_then(|stream| stream.try_clone().ok()) {
        *link = Link::Open(stream);
    }
    true
}

fn connect(port: u16, link: &Mutex<Link>) -> Result<TcpStream, String> {
    let end = Instant::now() + PATIENCE;
    while Instant::now() < end && is_kept(link, None) {
        if let Ok(stream) = TcpStream::connect((Ipv4Addr::LOCALHOST, port)) {
            return if is_kept(link, Some(&stream)) {
                Ok(stream)
            } else {
                Err("stopped".into())
            };
        }
        thread::sleep(PAUSE);
    }
    Err(SILENT.into())
}

fn reason(answer: impl Read) -> String {
    let mut text = Vec::new();
    let _ = answer.take(MOST).read_to_end(&mut text);
    let known: Option<Value> = serde_json::from_slice(&text).ok();
    let known = known.and_then(|value| value["error"].as_str().map(str::to_owned));
    known.unwrap_or_else(|| "the server does not take the question".into())
}

fn ask(port: u16, body: &str, link: &Mutex<Link>, each: impl FnMut(String)) -> Result<(), String> {
    let mut stream = connect(port, link)?;
    let head = format!(
        "POST {PATH} HTTP/1.0\r\nHost: 127.0.0.1:{port}\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n",
        body.len()
    );
    let words = |error: std::io::Error| error.to_string();
    stream.write_all(head.as_bytes()).map_err(words)?;
    stream.write_all(body.as_bytes()).map_err(words)?;
    let mut answer = BufReader::new(stream);
    let mut first = String::new();
    answer.read_line(&mut first).map_err(words)?;
    let mut line = String::from("-");
    while !line.trim().is_empty() {
        line.clear();
        answer.read_line(&mut line).map_err(words)?;
    }
    if first.split(' ').nth(1) != Some(FINE) {
        return Err(reason(answer));
    }
    lines(answer, each).map_err(words)
}

impl Request {
    pub fn start(port: u16, number: u32, body: String, told: &Sender<Order>) -> Self {
        let link = Arc::new(Mutex::new(Link::Waiting));
        let (own, told) = (link.clone(), told.clone());
        thread::spawn(move || {
            let line = |line| {
                let _ = told.send(Order::Line(number, line));
            };
            let ended = ask(port, &body, &own, line);
            let _ = told.send(Order::Ended(number, ended.err().unwrap_or_default()));
        });
        Self { link }
    }
}

impl Drop for Request {
    fn drop(&mut self) {
        let mut link = self.link.lock().unwrap_or_else(PoisonError::into_inner);
        if let Link::Open(stream) = std::mem::replace(&mut *link, Link::Closed) {
            let _ = stream.shutdown(Shutdown::Both);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::io::ErrorKind;
    use std::net::TcpListener;
    use std::sync::mpsc::channel;

    const LIMIT: Duration = Duration::from_secs(20);

    fn listener() -> (TcpListener, u16) {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let port = listener.local_addr().unwrap().port();
        (listener, port)
    }

    fn taken(listener: &TcpListener) -> TcpStream {
        listener.set_nonblocking(true).unwrap();
        let until = Instant::now() + LIMIT;
        loop {
            match listener.accept() {
                Ok((stream, _)) => {
                    stream.set_nonblocking(false).unwrap();
                    stream.set_read_timeout(Some(LIMIT)).unwrap();
                    stream.set_write_timeout(Some(LIMIT)).unwrap();
                    return stream;
                }
                Err(error) if error.kind() == ErrorKind::WouldBlock => {
                    assert!(Instant::now() < until, "nobody asks");
                    thread::sleep(Duration::from_millis(5));
                }
                Err(error) => panic!("{error}"),
            }
        }
    }

    fn question(stream: &TcpStream) -> (String, String) {
        let mut reader = BufReader::new(stream);
        let (mut head, mut size) = (String::new(), 0);
        while !head.ends_with("\r\n\r\n") {
            let mut line = String::new();
            reader.read_line(&mut line).unwrap();
            if let Some(length) = line.strip_prefix("Content-Length: ") {
                size = length.trim().parse().unwrap();
            }
            head.push_str(&line);
        }
        let mut body = vec![0; size];
        reader.read_exact(&mut body).unwrap();
        (head, String::from_utf8(body).unwrap())
    }

    fn heard(answer: &'static str) -> (Vec<Order>, String, String) {
        let (listener, port) = listener();
        let server = thread::spawn(move || {
            let mut stream = taken(&listener);
            let asked = question(&stream);
            stream.write_all(answer.as_bytes()).unwrap();
            asked
        });
        let (told, events) = channel();
        let request = Request::start(port, 7, json!({"words": "h\u{e9}"}).to_string(), &told);
        let (head, body) = server.join().unwrap();
        let mut heard = Vec::new();
        while !matches!(heard.last(), Some(Order::Ended(..))) {
            heard.push(events.recv_timeout(LIMIT).unwrap());
        }
        drop(request);
        (heard, head, body)
    }

    #[test]
    fn a_question_is_sent_and_every_line_comes_back() {
        let answer = "HTTP/1.0 200 OK\r\nContent-Type: text\r\n\r\none\ntwo\n";
        let (heard, head, body) = heard(answer);
        assert!(head.starts_with("POST /api/chat HTTP/1.0\r\nHost: 127.0.0.1:"));
        assert_eq!(body, "{\"words\":\"h\u{e9}\"}");
        let [
            Order::Line(7, one),
            Order::Line(7, two),
            Order::Ended(7, reason),
        ] = heard.as_slice()
        else {
            panic!("{}", heard.len());
        };
        assert_eq!([one.as_str(), two, reason], ["one", "two", ""]);
    }

    #[test]
    fn a_refusal_is_told_with_its_reason() {
        let answer = "HTTP/1.0 404 Not Found\r\n\r\n{\"error\":\"model not found\"}";
        let (heard, ..) = heard(answer);
        let [Order::Ended(7, reason)] = heard.as_slice() else {
            panic!("{}", heard.len());
        };
        assert_eq!(reason, "model not found");
    }

    #[test]
    fn a_dropped_request_closes_the_connection_and_ends_its_thread() {
        let (listener, port) = listener();
        let (told, events) = channel();
        let request = Request::start(port, 1, "{}".into(), &told);
        let mut stream = taken(&listener);
        question(&stream);
        drop(request);
        assert_eq!(stream.read(&mut [0; 8]).unwrap(), 0);
        let end = events.recv_timeout(LIMIT).unwrap();
        assert!(matches!(end, Order::Ended(1, _)));
    }

    #[test]
    fn a_request_waits_for_a_server_that_starts_later() {
        let (first, port) = listener();
        drop(first);
        let (told, events) = channel();
        let _request = Request::start(port, 1, "{}".into(), &told);
        thread::sleep(Duration::from_millis(80));
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, port)).unwrap();
        let mut stream = taken(&listener);
        question(&stream);
        stream.write_all(b"HTTP/1.0 200 OK\r\n\r\nhi\n").unwrap();
        drop(stream);
        let line = events.recv_timeout(LIMIT).unwrap();
        assert!(matches!(line, Order::Line(1, line) if line == "hi"));
    }
}
