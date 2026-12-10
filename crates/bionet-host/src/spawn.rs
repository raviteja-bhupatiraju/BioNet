//! Child process spawning, pipe drain threads and the log tail ring buffer.
use crate::client::LogStream;
use crate::config::EngineCommand;
use crate::supervisor::Inbox;
use crate::wire::{read_line_capped, LineRead};
use std::collections::VecDeque;
use std::io::{self, BufReader, Read};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::Sender;
use std::thread;

const LOG_LINE_CAP: usize = 1024 * 1024;

pub(crate) struct LogTail {
    lines: VecDeque<String>,
    cap: usize,
}

impl LogTail {
    pub fn new(cap: usize) -> Self {
        LogTail { lines: VecDeque::new(), cap: cap.max(1) }
    }

    pub fn push(&mut self, line: String) {
        if self.lines.len() >= self.cap {
            self.lines.pop_front();
        }
        self.lines.push_back(line);
    }

    pub fn snapshot(&self) -> Vec<String> {
        self.lines.iter().cloned().collect()
    }

    pub fn last(&self, n: usize) -> Vec<String> {
        let start = self.lines.len().saturating_sub(n);
        self.lines.iter().skip(start).cloned().collect()
    }
}

fn drain<R: Read + Send + 'static>(r: R, gen: u64, stream: LogStream, tx: Sender<Inbox>) {
    let name = match stream {
        LogStream::Stdout => "bionet-stdout",
        LogStream::Stderr => "bionet-stderr",
    };
    let _ = thread::Builder::new().name(name.to_string()).spawn(move || {
        let mut rd = BufReader::with_capacity(64 * 1024, r);
        let mut buf = Vec::new();
        loop {
            match read_line_capped(&mut rd, LOG_LINE_CAP, &mut buf) {
                Ok(LineRead::Line) => {
                    let line = String::from_utf8_lossy(&buf).into_owned();
                    if tx.send(Inbox::Log { gen, stream, line }).is_err() {
                        return;
                    }
                }
                Ok(LineRead::TooLong) => {
                    if tx.send(Inbox::Log { gen, stream, line: "[line truncated]".to_string() }).is_err() {
                        return;
                    }
                }
                Ok(LineRead::Eof) | Err(_) => break,
            }
        }
        if stream == LogStream::Stdout {
            let _ = tx.send(Inbox::StdoutEof { gen });
        }
    });
}

/// Spawn the engine with piped stdin/stdout/stderr and start the two drain threads immediately.
pub(crate) fn spawn_child(cmd: &EngineCommand, gen: u64, tx: Sender<Inbox>) -> io::Result<(Child, ChildStdin)> {
    let mut c = Command::new(&cmd.program);
    c.args(&cmd.args);
    if let Some(d) = &cmd.cwd {
        c.current_dir(d);
    }
    c.envs(cmd.env.iter().map(|(k, v)| (k.as_str(), v.as_str())));
    c.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        c.creation_flags(0x0800_0000);
    }
    let mut child = c.spawn()?;
    let stdin = child.stdin.take().ok_or_else(|| io::Error::other("no stdin pipe"))?;
    if let Some(out) = child.stdout.take() {
        drain(out, gen, LogStream::Stdout, tx.clone());
    }
    if let Some(err) = child.stderr.take() {
        drain(err, gen, LogStream::Stderr, tx);
    }
    Ok((child, stdin))
}
