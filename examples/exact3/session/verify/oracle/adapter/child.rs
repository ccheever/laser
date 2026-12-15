use crate::replay::Reached;
use exact_session::api::{Answer, Op, OpenVerdict, LONGEST_WAIT_MS};
use exact_session::client::Client;
use std::fs::{File, OpenOptions};
use std::io::{BufRead, BufReader, Write};
use std::path::Path;
#[cfg(test)]
use std::path::PathBuf;
use std::process::{Command, Stdio};

include!("journal_name.rs");

#[derive(Default)]
pub struct Journal {
    file: Option<File>,
    panics: Vec<(String, String)>,
    ends: Vec<(String, Reached)>,
}

fn previous<'a, T>(rows: &'a [(String, T)], path: &str) -> Option<&'a T> {
    let mut ordinal = rows.len();
    let mut current = None;
    loop {
        let name = current.map_or("", |(s, _): &(String, T)| s.as_str());
        match vfy::vfy_previous(
            ordinal.try_into().unwrap(),
            current.is_some(),
            path.as_bytes(),
            name.as_bytes(),
        )
        .unwrap()
        {
            0 => return None,
            1 => return current.map(|(_, v)| v),
            request => {
                ordinal = (request - 2) as usize;
                current = Some(&rows[ordinal]);
            }
        }
    }
}
fn render(capacity: usize, make: impl FnOnce(&mut [u8]) -> u64) -> String {
    let mut result = vec![0; capacity];
    let n = make(&mut result);
    assert!(n <= capacity as u64);
    result.truncate(n as usize);
    String::from_utf8(result).unwrap()
}
fn record(op: u32, path: &str, key: u64, checkpoint: &str) -> String {
    render(48 + path.len() + checkpoint.len(), |out| {
        vfy::vfy_record(op, path.as_bytes(), checkpoint.as_bytes(), key, out).unwrap()
    })
}
fn text(op: u32, run: u64, a: &str, b: &str, c: &str) -> String {
    render(128 + a.len() + b.len() + 10 * c.len(), |out| {
        vfy::vfy_child_text(op, run, a.as_bytes(), b.as_bytes(), c.as_bytes(), out).unwrap()
    })
}
impl Journal {
    pub fn from_env() -> Result<Journal, String> {
        let (mut journal, mut error) = (Self::default(), None);
        let (mut path, mut data) = (None, None);
        let mut op = vfy::vfy_journal_io(0, true).unwrap();
        loop {
            let ok = match op {
                1 => {
                    path = std::env::var_os(JOURNAL);
                    path.is_some()
                }
                2 => {
                    data = std::fs::read_to_string(path.as_ref().unwrap()).ok();
                    data.is_some()
                }
                3 | 4 => match Self::parse(if op == 3 { data.as_ref().unwrap() } else { "" }) {
                    Ok(j) => {
                        journal = j;
                        true
                    }
                    Err(e) => {
                        error = Some(e);
                        false
                    }
                },
                5 => match OpenOptions::new()
                    .append(true)
                    .create(true)
                    .open(path.as_ref().unwrap())
                {
                    Ok(f) => {
                        journal.file = Some(f);
                        true
                    }
                    Err(e) => {
                        error = Some(text(35, 0, &e.to_string(), "", ""));
                        false
                    }
                },
                6 => return Ok(journal),
                7 => return Err(error.unwrap()),
                _ => unreachable!(),
            };
            op = vfy::vfy_journal_io(op, ok).unwrap()
        }
    }
    pub(super) fn parse(data: &str) -> Result<Journal, String> {
        let mut j = Self::default();
        let mut row = [0; 10];
        loop {
            let op = vfy::vfy_journal(data.as_bytes(), row[0] as u32, &mut row).unwrap();
            let range = |i: usize, k: usize| &data[row[i] as usize..row[k] as usize];
            match op {
                0 => return Ok(j),
                1 => (),
                2 => j.panics.push((range(3, 4).into(), range(5, 2).into())),
                3 => {
                    let list = range(9, 2);
                    let mut inputs = Vec::new();
                    let mut start = 0;
                    loop {
                        let end = vfy::vfy_input(list.as_bytes(), start as u32).unwrap() as usize;
                        inputs.push(list[start..end].into());
                        if end == list.len() {
                            break;
                        }
                        start = end + 1;
                    }
                    j.ends.push((
                        range(3, 4).into(),
                        Reached {
                            key: row[6],
                            checkpoint: range(7, 8).into(),
                            inputs,
                        },
                    ));
                }
                4 => return Err(record(5, range(1, 2), 0, "")),
                _ => unreachable!(),
            }
        }
    }
    fn write(&self, line: String) {
        let mut op = vfy::vfy_journal_io(6, self.file.is_some()).unwrap();
        if op == 8 {
            let mut f = self.file.as_ref().unwrap();
            op = vfy::vfy_journal_io(op, writeln!(f, "{line}").is_ok()).unwrap();
        }
        assert_eq!(op, 9);
    }
    pub fn panicked(&self, path: &str) -> Option<&String> {
        previous(&self.panics, path)
    }
    pub fn ended(&self, path: &str) -> Option<&Reached> {
        previous(&self.ends, path)
    }
    pub fn fork(&self, path: &str) {
        self.write(record(1, path, 0, ""))
    }
    pub fn done(&self) {
        self.write(record(2, "", 0, ""))
    }
    pub fn reached(&self, path: &str, r: &Reached) {
        let mut line = record(3, path, r.key, &r.checkpoint);
        for (i, input) in r.inputs.iter().enumerate() {
            line += &record(4, input, i as u64, "")
        }
        self.write(line)
    }
}

pub(super) fn note(data: &str, printed: &str) -> String {
    let mut tmp = vec![0; printed.len()];
    render(64 + data.len() + printed.len(), |out| {
        vfy::vfy_noted(data.as_bytes(), printed.as_bytes(), &mut tmp, out).unwrap()
    })
}

fn append(journal: &Path, line: &str) -> Result<(), String> {
    let mut f = OpenOptions::new()
        .append(true)
        .open(journal)
        .map_err(|e| e.to_string())?;
    writeln!(f, "{line}").map_err(|e| e.to_string())
}

#[cfg(test)]
fn noted(journal: &Path, printed: &str) -> Result<bool, String> {
    let line = note(
        &std::fs::read_to_string(journal).unwrap_or_default(),
        printed,
    );
    if line.is_empty() {
        return Ok(false);
    }
    append(journal, &line)?;
    Ok(true)
}

pub fn served(
    app: &Path,
    depth: Option<u32>,
    states: Option<u64>,
    merge: Option<String>,
) -> Result<OpenVerdict, String> {
    let mut run = [0];
    let mut op = vfy::vfy_child(0, true, &[], &mut run).unwrap();
    let (mut exe, mut dir) = (None, None);
    let (mut journal, mut session, mut printed) = (
        std::path::PathBuf::new(),
        std::path::PathBuf::new(),
        std::path::PathBuf::new(),
    );
    let mut stderr = None;
    let mut child = None;
    let mut stdout = None;
    let mut client = None;
    let mut handle = None;
    let mut verdict = None;
    let mut detail = String::new();
    let mut why = String::new();
    let mut line = String::new();
    let mut status = String::new();
    let mut log = String::new();
    loop {
        let mut ok = true;
        macro_rules! receive {
            ($dst:ident,$value:expr) => {
                match $value {
                    Ok(value) => $dst = Some(value),
                    Err(e) => {
                        ok = false;
                        detail = e.to_string();
                    }
                }
            };
        }
        match op {
            1 => receive!(exe, std::env::current_exe()),
            2 => {
                receive!(dir, crate::replay::fresh().map(crate::replay::Dir));
                if let Some(d) = &dir {
                    journal = d.0.join("journal");
                }
            }
            3 => {
                session = dir.as_ref().unwrap().0.join(text(3, run[0], "", "", ""));
                if let Err(e) = std::fs::create_dir(&session) {
                    ok = false;
                    detail = e.to_string();
                }
            }
            4 => {
                printed = dir.as_ref().unwrap().0.join(text(4, run[0], "", "", ""));
                receive!(stderr, File::create(&printed));
            }
            5 => {
                let cmd = Command::new(exe.as_ref().unwrap())
                    .arg("--session")
                    .args([app.as_os_str(), session.as_os_str()])
                    .env(JOURNAL, &journal)
                    .stdin(Stdio::null())
                    .stdout(Stdio::piped())
                    .stderr(stderr.take().unwrap())
                    .spawn();
                receive!(child, cmd);
            }
            6 => {
                stdout = child.as_mut().unwrap().stdout.take();
                ok = stdout.is_some();
            }
            7 => {
                detail.clear();
                let _ = BufReader::new(stdout.take().unwrap()).read_line(&mut detail);
            }
            8 => receive!(client, Client::connect(&session)),
            9 => match client.as_mut().unwrap().call(Op::StartVerify {
                depth,
                states,
                merge: merge.clone(),
            }) {
                Ok(Answer::Handle(h)) => handle = Some(h.handle),
                other => {
                    ok = false;
                    detail = format!("{other:?}");
                }
            },
            10 => match client.take().unwrap().call(Op::WaitHandle {
                handle: handle.take().unwrap(),
                within_ms: LONGEST_WAIT_MS,
            }) {
                Ok(Answer::OpenDone(v)) => verdict = Some(v),
                other => {
                    ok = false;
                    detail = format!("{other:?}");
                }
            },
            11 => {
                let _ = exact_session::close(&session);
            }
            12 => {
                let _ = child.take().unwrap().wait();
            }
            13 => match child.take().unwrap().wait() {
                Ok(s) => status = s.to_string(),
                Err(e) => {
                    ok = false;
                    detail = e.to_string();
                }
            },
            14 => {
                log = std::fs::read_to_string(&printed).unwrap_or_default();
                line = note(&std::fs::read_to_string(&journal).unwrap_or_default(), &log);
                ok = !line.is_empty();
            }
            15 => {
                if let Err(e) = append(&journal, &line) {
                    ok = false;
                    detail = e;
                }
            }
            16 => return Ok(verdict.unwrap()),
            20..=23 => {
                client = None;
                why = text(op, 0, &detail, "", "");
            }
            34 => return Err(text(op, 0, &status, &why, &log)),
            30..=33 => return Err(text(op, 0, &detail, "", "")),
            _ => unreachable!(),
        }
        op = vfy::vfy_child(op, ok, detail.as_bytes(), &mut run).unwrap();
    }
}
