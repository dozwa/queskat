//! A program run from the editor, until it ends, the author stops it or it takes too long. The one
//! way LaTeX and git are run, so that neither can hold the editor for good.
//!
//! Two things are easy to get wrong here. A program can end and leave another behind that keeps its
//! output open (the ssh of a pull keeps the connection for the next one): waiting for the end of the
//! output would then wait for that one. And a program that is killed at once leaves its lock files
//! lying: it is asked to end first.

use std::io::Read;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// How long the output of a program that has ended is waited for, where something it started still holds it.
const OUTPUT_WAIT: Duration = Duration::from_secs(2);
/// How long a program that was asked to end has for it before it is killed.
#[cfg(unix)]
const LAST_WORDS: Duration = Duration::from_secs(3);

/// How a run ended.
pub(crate) enum End {
    Done { ok: bool, out: Vec<u8>, err: Vec<u8> },
    Stopped,
    TooLong,
}

/// What a program writes, gathered while it runs.
struct Gathered {
    bytes: Arc<Mutex<Vec<u8>>>,
    ended: Receiver<()>,
}

impl Gathered {
    fn from(mut source: impl Read + Send + 'static) -> Gathered {
        let bytes = Arc::new(Mutex::new(Vec::new()));
        let (tell, ended) = channel();
        let into = bytes.clone();
        std::thread::spawn(move || {
            let mut part = [0u8; 8192];
            loop {
                match source.read(&mut part) {
                    Ok(0) => break,
                    Ok(read) => into.lock().unwrap().extend_from_slice(&part[..read]),
                    Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
                    Err(_) => break,
                }
            }
            let _ = tell.send(());
        });
        Gathered { bytes, ended }
    }

    /// All of it, or what came until `by`.
    fn until(self, by: Instant) -> Vec<u8> {
        let _ = self.ended.recv_timeout(by.saturating_duration_since(Instant::now()));
        std::mem::take(&mut *self.bytes.lock().unwrap())
    }
}

/// Runs a command with its output taken up and no input, in a group of its own, so that stopping it
/// stops what it started too. `stop` is looked at all the while; `longest` is for what nobody can stop.
pub(crate) fn run(mut command: Command, stop: &AtomicBool, longest: Option<Duration>) -> std::io::Result<End> {
    command.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        command.process_group(0);
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0800_0000); // no console window
    }
    let mut child = command.spawn()?;
    let (out, err) = (Gathered::from(child.stdout.take().expect("piped")), Gathered::from(child.stderr.take().expect("piped")));
    let started = Instant::now();
    // most looks of git end within milliseconds: the first waits are short
    let mut pause = Duration::from_millis(1);
    let status = loop {
        if let Some(status) = child.try_wait()? {
            break status;
        }
        if stop.load(Ordering::SeqCst) {
            end(&mut child);
            return Ok(End::Stopped);
        }
        if longest.is_some_and(|longest| started.elapsed() > longest) {
            end(&mut child);
            return Ok(End::TooLong);
        }
        std::thread::sleep(pause);
        pause = (pause * 2).min(Duration::from_millis(40));
    };
    let by = Instant::now() + OUTPUT_WAIT;
    Ok(End::Done { ok: status.success(), out: out.until(by), err: err.until(by) })
}

/// Ends a program and what it started: asked first, so that it can take its lock files away, then killed.
fn end(child: &mut Child) {
    #[cfg(unix)]
    {
        let group = format!("-{}", child.id());
        let signal = |name: &str| {
            let _ = Command::new("kill").args([name, "--", &group]).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status();
        };
        signal("-TERM");
        let asked = Instant::now();
        while asked.elapsed() < LAST_WORDS && matches!(child.try_wait(), Ok(None)) {
            std::thread::sleep(Duration::from_millis(20));
        }
        signal("-KILL");
    }
    #[cfg(windows)]
    let _ = Command::new("taskkill").args(["/T", "/F", "/PID", &child.id().to_string()]).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status();
    let _ = child.kill();
    let _ = child.wait();
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    fn sh(script: &str) -> Command {
        let mut command = Command::new("sh");
        command.args(["-c", script]);
        command
    }

    fn is_alive(pid: &str) -> bool {
        Command::new("kill").args(["-0", pid]).stderr(Stdio::null()).status().unwrap().success()
    }

    #[test]
    fn a_program_that_leaves_another_holding_its_output_ends_all_the_same() {
        let started = Instant::now();
        let End::Done { ok, out, err } = run(sh("echo said; echo why >&2; sleep 30 & exit 0"), &AtomicBool::new(false), None).unwrap() else { panic!("it ended") };
        assert!(ok);
        assert_eq!((out.as_slice(), err.as_slice()), (&b"said\n"[..], &b"why\n"[..]));
        assert!(started.elapsed() < Duration::from_secs(10), "waited {:?}", started.elapsed());
    }

    #[test]
    fn more_output_than_a_pipe_holds_comes_whole() {
        let End::Done { ok, out, .. } = run(sh("i=0; while [ $i -lt 20000 ]; do echo 0123456789; i=$((i+1)); done"), &AtomicBool::new(false), None).unwrap() else {
            panic!("it ended")
        };
        assert!(ok);
        assert_eq!(out.len(), 20000 * 11);
    }

    #[test]
    fn stopping_lets_a_program_tidy_up_and_ends_what_it_started() {
        let folder = std::env::temp_dir().join(format!("queskat-child-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let (lock, pid) = (folder.join("lock"), folder.join("pid"));
        let script = format!("trap 'rm -f \"{0}\"; exit 1' TERM; touch \"{0}\"; sleep 60 & echo $! > \"{1}\"; wait", lock.display(), pid.display());
        let stop = Arc::new(AtomicBool::new(false));
        let (press, seen) = (stop.clone(), pid.clone());
        std::thread::spawn(move || {
            while !std::fs::read_to_string(&seen).is_ok_and(|text| text.ends_with('\n')) {
                std::thread::sleep(Duration::from_millis(5));
            }
            press.store(true, Ordering::SeqCst);
        });
        assert!(matches!(run(sh(&script), &stop, Some(Duration::from_secs(30))).unwrap(), End::Stopped));
        assert!(!lock.exists(), "the lock was taken away");
        let left = std::fs::read_to_string(&pid).unwrap();
        // what was ended is gone once the system has cleared it away
        let by = Instant::now() + Duration::from_secs(5);
        while is_alive(left.trim()) && Instant::now() < by {
            std::thread::sleep(Duration::from_millis(20));
        }
        assert!(!is_alive(left.trim()));
        let _ = std::fs::remove_dir_all(&folder);
    }

    #[test]
    fn a_program_that_takes_too_long_is_ended() {
        let started = Instant::now();
        assert!(matches!(run(sh("sleep 60"), &AtomicBool::new(false), Some(Duration::from_millis(200))).unwrap(), End::TooLong));
        assert!(started.elapsed() < Duration::from_secs(10));
    }
}
