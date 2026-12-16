use crate::bridge::library as k;
use std::io::IsTerminal;
use std::process::{Command, Stdio};

#[derive(Default)]
pub struct TerminalGuard {
    state: [u32; 4],
    saved: String,
}

fn text(op: u32, ok: bool, yes: bool, data: &[u8]) -> String {
    let mut d = vec![0; 64 + 3 * data.len()];
    let n = k::xcli_term_text(op, ok, yes, data, &mut d).unwrap();
    d.truncate(n.try_into().unwrap());
    String::from_utf8(d).unwrap()
}

fn args(op: u32) -> String {
    let mut d = [0; 64];
    let n = k::xcli_term_args(op, &mut d).unwrap();
    std::str::from_utf8(&d[..n as usize]).unwrap().to_owned()
}

fn drive<T>(
    state: &mut [u32; 4],
    saved: &mut String,
    task: u32,
    mut callback: Option<impl FnOnce() -> T>,
) -> Result<(u32, Option<T>), String> {
    let mut value = None;
    let mut error = String::new();
    let mut op = 0;
    let (mut ok, mut yes) = (true, true);
    loop {
        op = k::xcli_terminal(task, op, cfg!(unix), ok, yes, state).unwrap();
        (ok, yes) = (true, true);
        match op {
            1 => yes = std::io::stdin().is_terminal(),
            2 => yes = std::io::stdout().is_terminal(),
            3..=5 => {
                let spec = args(op);
                let mut words = spec.split('\0');
                let mut cmd = Command::new(words.next().unwrap());
                cmd.args(words).stdin(Stdio::inherit());
                if op == 3 {
                    match cmd.output() {
                        Ok(out) => {
                            yes = out.status.success();
                            if yes {
                                *saved = text(op, ok, yes, &out.stdout);
                            } else {
                                error = text(op, ok, yes, &out.stderr);
                            }
                        }
                        Err(e) => {
                            ok = false;
                            error = text(op, ok, yes, e.to_string().as_bytes());
                        }
                    }
                } else {
                    if op == 5 {
                        cmd.arg(saved.as_str());
                        if !k::xcli_raw(state).unwrap() {
                            *saved = String::new();
                        }
                    }
                    match cmd.stdout(Stdio::null()).stderr(Stdio::null()).status() {
                        Ok(status) => {
                            yes = status.success();
                            if op == 4 && !yes {
                                error = text(op, ok, yes, &[]);
                            }
                        }
                        Err(e) => {
                            ok = false;
                            if op == 4 {
                                error = text(op, ok, yes, e.to_string().as_bytes());
                            }
                        }
                    }
                }
            }
            6 => {
                let mode = saved.clone();
                let prev = std::panic::take_hook();
                std::panic::set_hook(Box::new(move |info| {
                    let _ = drive(&mut [0; 4], &mut mode.clone(), 3, None::<fn()>);
                    prev(info);
                }));
            }
            7 => value = Some(callback.take().unwrap()()),
            8 | 9 => yes = std::env::var_os(args(op)).is_some(),
            10 | 12 | 13 => return Ok((op, value)),
            11 => return Err(error),
            _ => unreachable!(),
        }
    }
}

impl TerminalGuard {
    pub fn enter() -> Result<Self, String> {
        let mut g = Self::default();
        drive(&mut g.state, &mut g.saved, 0, None::<fn()>)?;
        Ok(g)
    }
    pub fn is_raw(&self) -> bool {
        k::xcli_raw(&self.state).unwrap()
    }
    pub fn suspend<T>(&mut self, f: impl FnOnce() -> T) -> T {
        drive(&mut self.state, &mut self.saved, 1, Some(f))
            .unwrap()
            .1
            .unwrap()
    }
    pub fn restore(&mut self) {
        drive(&mut self.state, &mut self.saved, 2, None::<fn()>).unwrap();
    }
}

impl Drop for TerminalGuard {
    fn drop(&mut self) {
        self.restore();
    }
}

pub fn interactive_tty() -> bool {
    drive(&mut [0; 4], &mut String::new(), 4, None::<fn()>)
        .unwrap()
        .0
        == 12
}
