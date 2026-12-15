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
                            .map_err(|e| format!("the carrier did not start: {e}"))?,
                    )
                }
                3 => break,
                _ => unreachable!(),
            }
            state = step(state, 0)
        }
        let mut child = process.unwrap();
        let input = pipe.unwrap();
        let output = child.stdout.take().unwrap();
        let (send, recv) = mpsc::channel::<Asked>();
        let heard = Arc::new(heard);
        let notify = heard.clone();
        let writer = input.clone();
        std::thread::spawn(move || {
            for a in recv {
                let mut buf = vec![0; 80 + 6 * a.source.len() + 4 * a.args.len()];
                let n = ffi::ec_ask_line(a.key, a.source.as_bytes(), &a.args, &mut buf).unwrap();
                if let Err(e) = (&*writer).write_all(&buf[..n as usize]) {
                    return notify(Heard::WriteFailed(format!(
                        "the carrier does not read: {e}"
                    )));
                }
            }
        });
        std::thread::spawn(move || {
            let mut lines = BufReader::new(output).lines();
            loop {
                let line = lines.next().and_then(Result::ok);
                let offset = ffi::ec_hear(
                    line.as_deref().unwrap_or_default().as_bytes(),
                    line.is_some(),
                )
                .unwrap();
                match offset {
                    0 => continue,
                    1 => return heard(Heard::Ended("its output closed".into())),
                    n => match answered(&line.unwrap()[n as usize..]) {
                        Ok(a) => heard(Heard::Answered(a)),
                        Err(e) => {
                            return heard(Heard::Ended(format!(
                                "it wrote an answer that does not decode: {e}"
                            )))
                        }
                    },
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
        let error = "the carrier's writer has stopped";
        if step(self.state, 1) != 8 {
            return Err(error.into());
        }
        self.ask
            .as_ref()
            .unwrap()
            .send(asked.clone())
            .map_err(|_| error.into())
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
