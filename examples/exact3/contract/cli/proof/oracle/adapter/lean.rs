//! Contract Lean projections through the Laser K static library.
use crate::CompileError;
use contract_syntax::{File, Span};
use contract_types::{Checked, Ty};
use std::{borrow::Cow, ffi::OsStr, os::unix::ffi::OsStrExt, path::Path};

mod document;
mod packet;
mod ty;
use cli_proof_k::{self as k, queries};

fn bytes(mut f: impl FnMut(&mut [u8]) -> Result<i64, k::ffi::LaserError>) -> Result<Vec<u8>, i64> {
    let mut dst = vec![0; 512];
    loop {
        match f(&mut dst).expect("K proof call trapped") {
            -1 => dst.resize(dst.len().checked_mul(2).unwrap(), 0),
            n if n < 0 => return Err(n),
            n => {
                assert!(n as usize <= dst.len());
                dst.truncate(n as usize);
                return Ok(dst);
            }
        }
    }
}
fn text(v: Vec<u8>) -> String {
    String::from_utf8(v).unwrap()
}
/// A quoted Lean literal.
pub fn string(s: &str) -> String {
    text(bytes(|dst| k::cli_string(s.as_bytes(), dst)).unwrap())
}
/// A checked Contract type.
pub fn ty(t: &Ty) -> String {
    let mut a = ty::Types::default();
    let id = a.add(t);
    text(bytes(|dst| k::cli_ty(id, &a.rows, &a.names, &a.text, dst)).unwrap())
}

struct Driver {
    mode: u32,
    op: u32,
    state: [u64; 101],
}
impl Driver {
    fn new(mode: u32) -> Self {
        let mut state = [0; 101];
        let op = k::cli_proof_advance(mode, 0, false, &mut state).unwrap();
        assert_ne!(op, u32::MAX);
        Self { mode, op, state }
    }
    fn completed(&mut self, failed: bool) {
        self.op = k::cli_proof_advance(self.mode, self.op, failed, &mut self.state).unwrap();
        assert_ne!(self.op, u32::MAX);
    }
    fn dispatch(
        &mut self,
        mut f: impl FnMut(u32) -> Result<(), CompileError>,
    ) -> Result<(), CompileError> {
        let op = self.op;
        let result = f(op);
        self.completed(result.is_err());
        result
    }
}

struct Output {
    data: Vec<u8>,
    info: Vec<u32>,
}
impl Output {
    fn string(self) -> String {
        text(self.data)
    }
}
fn emit(d: &mut Driver, checked: &Checked, name: &str) -> Result<Output, CompileError> {
    let mut typed = None;
    let mut result = None;
    while d.op != 0 {
        d.dispatch(|op| {
            match op {
                32 => contract_lower::check_collection_port(checked.file)?,
                33 => typed = Some(contract_syntax::expand_typed(checked.file).0),
                34 => {
                    let root = &mut typed.as_mut().unwrap().root;
                    root.view =
                        contract_lower::expand_row_deletes(&root.view, &checked.file.styles);
                }
                35..=38 => {
                    let packet = packet::Packet::new(checked);
                    let args = packet.document(
                        match op {
                            35 => Some(&typed.as_ref().unwrap().root),
                            36 => Some(&checked.expanded.root),
                            _ => None,
                        },
                        op == 38,
                    );
                    let words = if op == 38 {
                        7 + 3 * checked.expanded.thunks.len()
                    } else {
                        6
                    };
                    let mut info = vec![0; words];
                    let data = bytes(|dst| {
                        k::cli_proof_render(
                            op,
                            &args.words,
                            &args.text,
                            name.as_bytes(),
                            dst,
                            &mut info,
                        )
                    })
                    .expect("malformed traversal");
                    if info[0] != 0 {
                        return Err(CompileError {
                            pass: "lean",
                            id: "lean-unexpanded".into(),
                            message: text(data),
                            span: Span::at(info[1], info[2], info[3], info[4]),
                            file: None,
                            related: Box::new([]),
                        });
                    }
                    result = Some(Output { data, info });
                }
                _ => unreachable!(),
            }
            Ok(())
        })?;
    }
    Ok(result.unwrap())
}

fn io_error(path: &Path, subject: &Path, e: std::io::Error, root: bool) -> CompileError {
    let (pass, id) = if root {
        ("use", "contract-use-unreadable")
    } else {
        ("io", "contract-unreadable")
    };
    CompileError {
        pass,
        id: id.into(),
        message: text(
            bytes(|dst| {
                k::cli_proof_io(
                    subject.as_os_str().as_bytes(),
                    e.to_string().as_bytes(),
                    dst,
                )
            })
            .unwrap(),
        ),
        span: Span::default(),
        file: Some(path.into()),
        related: Box::new([]),
    }
}

fn run(mode: u32, source: &str, path: Option<&Path>, name: &str) -> Result<Output, CompileError> {
    let mut d = Driver::new(mode);
    let mut src = Cow::Borrowed(source);
    let mut file: Option<File> = None;
    let mut root = None;
    let mut strings = None;
    while d.op != 31 {
        d.dispatch(|op| {
            match op {
                21 => {
                    let p = path.unwrap();
                    src = Cow::Owned(
                        std::fs::read_to_string(p).map_err(|e| io_error(p, p, e, false))?,
                    );
                }
                22 => {
                    crate::compile(&src)?;
                }
                23 => {
                    crate::compile_path_source(path.unwrap(), &src)?;
                }
                24 => file = Some(contract_syntax::parse(&src)?),
                25 => contract_syntax::resolve_clock_timelines(file.as_mut().unwrap())?,
                26 => crate::params(file.as_mut().unwrap())?,
                27 => {
                    crate::vars(file.as_mut().unwrap())?;
                }
                28 => {
                    let p = path.unwrap();
                    let raw =
                        bytes(|dst| k::cli_proof_parent(p.as_os_str().as_bytes(), dst)).unwrap();
                    let parent = Path::new(OsStr::from_bytes(&raw));
                    root = Some(
                        parent
                            .canonicalize()
                            .map_err(|e| io_error(p, parent, e, true))?,
                    );
                }
                29 => {
                    file = Some(
                        crate::sources::load(path.unwrap(), &src, root.as_ref().unwrap())
                            .map_err(|mut e| e.swap_remove(0))?
                            .0,
                    )
                }
                30 => {
                    strings = crate::strings::load(root.as_ref().unwrap(), path.unwrap())
                        .map_err(|mut e| e.swap_remove(0))?
                }
                _ => unreachable!(),
            }
            Ok(())
        })?;
    }
    let checked = contract_types::check_all(
        file.as_ref().unwrap(),
        false,
        contract_lower::tags::style,
        strings,
    );
    d.completed(checked.is_err());
    emit(
        &mut d,
        &checked.map_err(|mut e| CompileError::from(e.swap_remove(0)))?,
        name,
    )
}

/// Emit a checked program.
pub fn emit_checked(c: &Checked, name: &str) -> Result<String, CompileError> {
    emit(&mut Driver::new(8), c, name).map(Output::string)
}
/// Compile and emit a source program.
pub fn lean(src: &str, name: &str) -> Result<String, CompileError> {
    run(0, src, None, name).map(Output::string)
}
/// Emit the plain expansion.
pub fn lean_plain(src: &str, name: &str) -> Result<String, CompileError> {
    run(1, src, None, name).map(Output::string)
}
/// Emit the component tree.
pub fn lean_components(src: &str, name: &str) -> Result<String, CompileError> {
    run(2, src, None, name).map(Output::string)
}
/// Compile a file and emit a program.
pub fn lean_path(p: &Path, name: &str) -> Result<String, CompileError> {
    run(4, "", Some(p), name).map(Output::string)
}
/// Emit a file's plain expansion.
pub fn lean_path_plain(p: &Path, name: &str) -> Result<String, CompileError> {
    run(5, "", Some(p), name).map(Output::string)
}
/// Emit a file's component tree.
pub fn lean_components_path(p: &Path, name: &str) -> Result<String, CompileError> {
    run(6, "", Some(p), name).map(Output::string)
}
/// Return the checked thunk names and their Lean expressions.
pub fn shared_expressions(
    src: &str,
    path: Option<&Path>,
) -> Result<Vec<(String, String)>, CompileError> {
    let Output { data, info } = run(if path.is_some() { 7 } else { 3 }, src, path, "")?;
    let rows = &info[7..];
    assert_eq!(rows.len(), info[6] as usize * 3);
    Ok(rows
        .chunks_exact(3)
        .map(|row| {
            let [a, b, c] = [row[0] as usize, row[1] as usize, row[2] as usize];
            (text(data[a..b].to_vec()), text(data[b..c].to_vec()))
        })
        .collect())
}
