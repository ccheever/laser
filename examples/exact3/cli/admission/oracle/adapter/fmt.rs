// Borrow the Contract formatter result and supply the operations ordered
// by K. This module contains no formatting policy or content comparison.
use crate::{bridge::library as k, parse::Reader};
use exact_diag::{Applicability, Diagnostic, FileEdit, Fix, Range, Replacement, ids};
use exact_op::{Outcome, Request};
use std::{
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
};

fn range(r: &mut Reader, target: &str) -> Range {
    Range {
        file: target.to_owned(),
        start: r.num(),
        end: r.num(),
        line: r.num(),
        column: r.num(),
    }
}

pub fn run(request: &Request) -> Outcome {
    let mut info = [
        0,
        u32::from(request.target.is_some()),
        u32::from(request.flag("canonical")),
        u32::from(request.flag("check")),
        u32::from(request.flag("stdout")),
        0,
        0,
        0,
        0,
    ];
    let mut target = request.target.clone().unwrap_or_default();
    let mut path = PathBuf::new();
    let mut file = PathBuf::new();
    let mut src = String::new();
    let mut formatted = String::new();
    let mut detail = String::new();
    let mut display = String::new();
    let mut id = String::new();
    let mut buf = vec![0; 512 + target.len()];
    loop {
        let n = k::xcli_fmt(
            target.as_bytes(),
            src.as_bytes(),
            formatted.as_bytes(),
            id.as_bytes(),
            detail.as_bytes(),
            display.as_bytes(),
            path.as_os_str().as_encoded_bytes(),
            file.as_os_str().as_encoded_bytes(),
            &info,
            &mut buf,
        )
        .unwrap();
        if n == -1 {
            buf.resize(buf.len() * 2, 0);
            continue;
        }
        let mut r = Reader(&buf[..usize::try_from(n).unwrap()]);
        let op = r.num();
        match op {
            1 => {
                target = r.text();
                path = request.cwd.join(&target);
                match fs::read_to_string(&path) {
                    Ok(text) => {
                        src = text;
                        info[0] = 1;
                    }
                    Err(error) => {
                        detail = error.to_string();
                        info[0] = 4;
                    }
                }
            }
            2 => {
                let mut b = Loan::new();
                let result = contract::format_source_at(&path, &src, r.num() != 0, |_| Ok(()));
                let row = match &result {
                    Ok(text) => k::XcliFormatCompletion {
                        formatted: b.string(text),
                        ..Default::default()
                    },
                    Err(error) => {
                        let span = error.span;
                        k::XcliFormatCompletion {
                            diagnostic: 1,
                            source: error
                                .file
                                .as_ref()
                                .map_or(0, |p| b.string(&Path::new(p).to_string_lossy())),
                            span: b.words(&[span.line, span.col, span.end_col, span.source_id]),
                            ..Default::default()
                        }
                    }
                };
                assert!(k::xcli_format_completion(row, &b.0, &mut info).unwrap());
                match info[0] {
                    2 => formatted = result.ok().unwrap(),
                    3 => {
                        let error = result.err().unwrap();
                        display = error.to_string();
                        if info[5] != 0 {
                            file = PathBuf::from(error.file.unwrap());
                        }
                        id = error.id;
                        detail = error.message;
                    }
                    _ => unreachable!(),
                }
            }
            3 => match write_atomic_source(&path, formatted.as_bytes()) {
                Ok(()) => info[0] = 5,
                Err(error) => {
                    detail = error.to_string();
                    info[0] = 6;
                }
            },
            4 => return Outcome::refused(vec![Diagnostic::new(ids::CLI_INTERNAL, r.text())]),
            0 | 5 | 6 => {
                let result = serde_json::from_str(&r.text()).unwrap();
                let mut out = Outcome::new(result, r.text());
                if op == 5 {
                    let mut d = Diagnostic::new(ids::CHECK_FINDING, r.text()).actual(r.text());
                    if r.num() != 0 {
                        d = d.range(range(&mut r, &target));
                    }
                    out.findings.push(d);
                }
                if op == 6 {
                    let msg = r.text();
                    let loc = range(&mut r, &target);
                    let title = r.text();
                    let edit = FileEdit {
                        file: target,
                        revision: r.text(),
                        replacements: vec![Replacement {
                            start: loc.start,
                            end: loc.end,
                            text: r.text(),
                        }],
                    };
                    out.findings
                        .push(Diagnostic::new(ids::FMT_UNFORMATTED, msg).range(loc).fix(
                            Fix::edit(title, Applicability::MachineApplicable, vec![edit]),
                        ));
                }
                assert!(r.0.is_empty());
                return out;
            }
            _ => unreachable!(),
        }
        assert!(r.0.is_empty());
    }
}

fn write_atomic_source(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let name = path.file_name().unwrap_or_default().as_encoded_bytes();
    let mut buf = vec![0; 3 * name.len() + 128];
    let mut state = [0; 6];
    let mut tmp = PathBuf::new();
    let mut permissions = None;
    let mut file: Option<fs::File> = None;
    let mut errors: [Option<io::Error>; 9] = std::array::from_fn(|_| None);
    let (mut reply, mut count) = (0, 0);
    loop {
        let op = k::xcli_fmt_write(
            name,
            std::process::id(),
            bytes.len() as u64,
            reply,
            count,
            &mut state,
            &mut buf,
        )
        .unwrap();
        let size = state[4] as usize;
        count = 0;
        let result = match op {
            0 => {
                return match state[3] {
                    0 => Ok(()),
                    1 => Err(errors[state[5] as usize].take().unwrap()),
                    2 | 3 => {
                        let kind = if state[3] == 2 {
                            io::ErrorKind::AlreadyExists
                        } else {
                            io::ErrorKind::WriteZero
                        };
                        Err(io::Error::new(
                            kind,
                            String::from_utf8(buf[..size].to_vec()).unwrap(),
                        ))
                    }
                    _ => unreachable!(),
                };
            }
            1 => fs::metadata(path).map(|m| permissions = Some(m.permissions())),
            2 => {
                tmp = path.with_file_name(std::str::from_utf8(&buf[..size]).unwrap());
                fs::OpenOptions::new()
                    .write(true)
                    .create_new(true)
                    .open(&tmp)
                    .map(|writer| file = Some(writer))
            }
            3 => {
                let at = state[2] as usize;
                file.as_mut()
                    .unwrap()
                    .write(&bytes[at..at + size])
                    .map(|n| count = n as u64)
            }
            4 => file
                .as_ref()
                .unwrap()
                .set_permissions(permissions.take().unwrap()),
            5 => file.as_ref().unwrap().sync_all(),
            6 => {
                drop(file.take());
                Ok(())
            }
            7 => fs::rename(&tmp, path),
            8 => fs::remove_file(&tmp),
            _ => unreachable!(),
        };
        reply = match result {
            Ok(()) => 0,
            Err(error) => {
                let kind = error.kind();
                errors[op as usize] = Some(error);
                match kind {
                    io::ErrorKind::AlreadyExists => 1,
                    io::ErrorKind::Interrupted => 2,
                    _ => 3,
                }
            }
        }
    }
}
