use super::{answered, ffi, Answered, Asked};
use std::io::{BufRead, BufReader, Write};
use std::process::{Child, Command, Stdio};
use std::sync::{mpsc, Arc};
mod input;
#[derive(Debug, PartialEq)]
pub enum Heard {
    Answered(Answered),
    WriteFailed(String),
    Ended(String),
}
pub struct Carrier {
    child: Child,
    input: Arc<input::Input>,
    ask: Option<mpsc::Sender<Asked>>,
    state: u32,
}
fn step(state: u32, event: u32) -> u32 {
    ffi::ec_process(state, event).unwrap()
}
pub(super) fn report(tag: u32, why: &str) -> String {
    let mut dst = vec![0; crate::extent(why.len(), 1, 80).expect("diagnostic length")];
    let n = ffi::ec_io_error(tag, why.as_bytes(), &mut dst).unwrap();
    dst.truncate(n as usize);
    String::from_utf8(dst).unwrap()
}
impl Carrier {
    pub fn start(
        mut command: Command,
        heard: impl Fn(Heard) + Send + Sync + 'static,
    ) -> Result<Self, String> {
        let mut pipe = None;
        let mut process = None;
        let mut state = step(0, 0);
        loop {
            match state {
                1 => {
                    let (writer, stdin) = input::pair().map_err(|e| e.to_string())?;
                    pipe = Some(Arc::new(writer));
                    command.stdin(stdin).stdout(Stdio::piped());
                }
                2 => {
                    process = Some(
                        command
                            .spawn()
                            .map_err(|e| report(step(2, 4), &e.to_string()))?,
                    )
                }
                3 => break,
                _ => unreachable!(),
            }
            state = step(state, 0)
        }
        let mut child = process.unwrap();
        let input = pipe.unwrap();
        let output = child.stdout.take();
        if step(3, if output.is_some() { 0 } else { 5 }) == 11 {
            panic!("piped output");
        }
        let output = output.unwrap();
        let (send, recv) = mpsc::channel::<Asked>();
        let heard = Arc::new(heard);
        let notify = heard.clone();
        let writer = input.clone();
        std::thread::spawn(move || {
            for a in recv {
                let cap = crate::extent(a.source.len(), 6, 80).and_then(|prefix| {
                    crate::extent(a.args.len(), 4, u32::try_from(prefix).unwrap())
                });
                let mut buf = vec![0; cap.expect("a call encodes")];
                let n = ffi::ec_ask_line(a.key, a.source.as_bytes(), &a.args, &mut buf).unwrap();
                let written = (&*writer).write_all(&buf[..n as usize]);
                if ffi::ec_stream(0, 1, written.is_ok()).unwrap() == 2 {
                    return notify(Heard::WriteFailed(report(
                        2,
                        &written.unwrap_err().to_string(),
                    )));
                }
            }
        });
        std::thread::spawn(move || {
            let mut lines = BufReader::new(output).lines();
            let mut stage = 0;
            loop {
                let line = lines.next().and_then(Result::ok);
                let offset = ffi::ec_hear(
                    line.as_deref().unwrap_or_default().as_bytes(),
                    line.is_some(),
                )
                .unwrap();
                if offset == 0 {
                    continue;
                }
                let answer = if offset == 1 {
                    None
                } else {
                    Some(answered(&line.unwrap()[offset as usize..]))
                };
                stage = ffi::ec_stream(
                    stage,
                    if answer.is_some() { 2 } else { 0 },
                    matches!(answer, Some(Ok(_))),
                )
                .unwrap();
                match stage {
                    1 => heard(Heard::Answered(answer.unwrap().unwrap())),
                    3 => return heard(Heard::Ended(report(stage, ""))),
                    4 => return heard(Heard::Ended(report(stage, &answer.unwrap().unwrap_err()))),
                    _ => unreachable!(),
                }
            }
        });
        Ok(Self {
            child,
            input,
            ask: Some(send),
            state,
        })
    }
    pub fn ask(&mut self, asked: &Asked) -> Result<(), String> {
        let error = || report(9, "");
        if step(self.state, 1) != 8 {
            return Err(error());
        }
        self.ask
            .as_ref()
            .unwrap()
            .send(asked.clone())
            .map_err(|_| error())
    }
    pub fn interrupt(&mut self) {
        self.state = step(self.state, 2);
        loop {
            match self.state {
                4 => {
                    self.ask.take();
                    input::stop(&self.input)
                }
                5 => {
                    let _ = self.child.kill();
                }
                6 => return,
                _ => unreachable!(),
            }
            self.state = step(self.state, 0);
        }
    }
    fn reap(&mut self) -> String {
        self.interrupt();
        match step(self.state, 3) {
            7 => match self.child.wait() {
                Ok(s) => s.to_string(),
                Err(e) => e.to_string(),
            },
            _ => unreachable!(),
        }
    }
    pub fn end(mut self) -> String {
        self.reap()
    }
}
impl Drop for Carrier {
    fn drop(&mut self) {
        self.reap();
    }
}
