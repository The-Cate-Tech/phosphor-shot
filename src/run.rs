// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Dennis Walter Godowsky
//! Running other programs: never through a shell, always with a time limit, and stoppable.

use std::io::{BufReader, Read};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc};
use std::time::{Duration, Instant};

/// Set from another thread to stop a reading.
#[derive(Clone, Default)]
pub struct Stop(Arc<AtomicBool>);

impl Stop {
    pub fn now(&self) {
        self.0.store(true, Ordering::Relaxed);
    }
    pub fn wanted(&self) -> bool {
        self.0.load(Ordering::Relaxed)
    }
}

pub struct Done {
    pub code: Option<i32>,
    pub out: String,
    pub err: String,
    pub stopped: bool,
    pub timed_out: bool,
}

impl Done {
    pub fn ok(&self) -> bool {
        self.code == Some(0) && !self.stopped && !self.timed_out
    }
    /// The last thing the program complained about.
    pub fn last_words(&self) -> &str {
        self.err.lines().rev().map(str::trim).find(|l| !l.is_empty()).unwrap_or("it stopped without saying why")
    }
}

/// A program with English messages, whatever language the desktop uses.
pub fn program(name: &str) -> Command {
    let mut c = Command::new(name);
    c.env("LC_ALL", "C.UTF-8").stdin(Stdio::null());
    c
}

enum Said {
    Out(String),
    Err(String),
}

/// Run to the end. `line` hears every line as it comes (also ones ended by \r).
pub fn run(mut c: Command, limit: Duration, stop: &Stop, mut line: impl FnMut(&str)) -> Result<Done, String> {
    let name = c.get_program().to_string_lossy().into_owned();
    let mut child = c.stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().map_err(|e| match e.kind() {
        std::io::ErrorKind::NotFound => format!("{name} isn't installed"),
        _ => format!("{name} didn't start: {e}"),
    })?;
    let (tx, rx) = mpsc::channel();
    let (o, e) = (child.stdout.take().unwrap(), child.stderr.take().unwrap());
    let t2 = tx.clone();
    std::thread::spawn(move || lines(o, |l| drop(tx.send(Said::Out(l)))));
    std::thread::spawn(move || lines(e, |l| drop(t2.send(Said::Err(l)))));

    let started = Instant::now();
    let mut done = Done { code: None, out: String::new(), err: String::new(), stopped: false, timed_out: false };
    let mut asked: Option<Instant> = None;
    loop {
        match rx.recv_timeout(Duration::from_millis(80)) {
            Ok(Said::Out(l)) => {
                line(&l);
                done.out.push_str(&l);
                done.out.push('\n');
            }
            Ok(Said::Err(l)) => {
                line(&l);
                // Progress would fill the memory and hide the real complaint.
                if !l.starts_with("Progress:") {
                    done.err.push_str(&l);
                    done.err.push('\n');
                }
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => break,
            Err(mpsc::RecvTimeoutError::Timeout) => {
                // A grandchild can hold the pipes open after the program itself is gone.
                if matches!(child.try_wait(), Ok(Some(_))) && asked.is_some() {
                    break;
                }
            }
        }
        if asked.is_none() && (stop.wanted() || started.elapsed() > limit) {
            done.stopped = stop.wanted();
            done.timed_out = !done.stopped;
            signal(&child, libc::SIGINT);
            asked = Some(Instant::now());
        }
        if asked.is_some_and(|t| t.elapsed() > Duration::from_secs(8)) {
            let _ = child.kill();
            break;
        }
    }
    done.code = child.wait().map_err(|e| e.to_string())?.code();
    Ok(done)
}

/// Short questions: what did it print?
pub fn ask(c: Command, seconds: u64) -> Result<Done, String> {
    run(c, Duration::from_secs(seconds), &Stop::default(), |_| {})
}

fn signal(c: &Child, s: i32) {
    unsafe { libc::kill(c.id() as i32, s) };
}

fn lines(from: impl Read, mut f: impl FnMut(String)) {
    let mut buf = Vec::new();
    for b in BufReader::new(from).bytes().map_while(Result::ok) {
        if b == b'\n' || b == b'\r' {
            if !buf.is_empty() {
                f(String::from_utf8_lossy(&buf).into_owned());
                buf.clear();
            }
        } else {
            buf.push(b);
        }
    }
    if !buf.is_empty() {
        f(String::from_utf8_lossy(&buf).into_owned());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hears_both_and_knows_the_end() {
        let mut c = program("sh");
        c.args(["-c", "printf 'a\\rb\\n'; echo oops >&2; exit 3"]);
        let d = ask(c, 5).unwrap();
        assert_eq!((d.code, d.out.as_str(), d.last_words()), (Some(3), "a\nb\n", "oops"));
        assert!(ask(program("no-such-program-here"), 1).err().unwrap().contains("isn't installed"));
    }

    #[test]
    fn stops_when_told_and_when_late() {
        let sleep = || {
            let mut c = program("sleep");
            c.arg("30");
            c
        };
        let stop = Stop::default();
        let s = stop.clone();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(150));
            s.now();
        });
        let t = Instant::now();
        assert!(run(sleep(), Duration::from_secs(20), &stop, |_| {}).unwrap().stopped);
        assert!(run(sleep(), Duration::from_millis(100), &Stop::default(), |_| {}).unwrap().timed_out);
        assert!(t.elapsed() < Duration::from_secs(5));
    }
}
