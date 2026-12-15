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

fn emit(d: &mut Driver, checked: &Checked, name: &str) -> Result<Vec<u8>, CompileError> {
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
                    let mut info = [0; 6];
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
                    result = Some(data);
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

fn run(mode: u32, source: &str, path: Option<&Path>, name: &str) -> Result<Vec<u8>, CompileError> {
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
    emit(&mut Driver::new(8), c, name).map(text)
}
/// Compile and emit a source program.
pub fn lean(src: &str, name: &str) -> Result<String, CompileError> {
    run(0, src, None, name).map(text)
}
/// Emit the plain expansion.
pub fn lean_plain(src: &str, name: &str) -> Result<String, CompileError> {
    run(1, src, None, name).map(text)
}
/// Emit the component tree.
pub fn lean_components(src: &str, name: &str) -> Result<String, CompileError> {
    run(2, src, None, name).map(text)
}
/// Compile a file and emit a program.
pub fn lean_path(p: &Path, name: &str) -> Result<String, CompileError> {
    run(4, "", Some(p), name).map(text)
}
/// Emit a file's plain expansion.
pub fn lean_path_plain(p: &Path, name: &str) -> Result<String, CompileError> {
    run(5, "", Some(p), name).map(text)
}
/// Emit a file's component tree.
pub fn lean_components_path(p: &Path, name: &str) -> Result<String, CompileError> {
    run(6, "", Some(p), name).map(text)
}
/// Return the checked thunk names and their Lean expressions.
pub fn shared_expressions(
    src: &str,
    path: Option<&Path>,
) -> Result<Vec<(String, String)>, CompileError> {
    let data = run(if path.is_some() { 7 } else { 3 }, src, path, "")?;
    let mut b = data.as_slice();
    let mut rows = vec![];
    while !b.is_empty() {
        let n = u32::from_le_bytes(b[..4].try_into().unwrap()) as usize;
        let m = u32::from_le_bytes(b[4..8].try_into().unwrap()) as usize;
        rows.push((
            text(b[8..8 + n].to_vec()),
            text(b[8 + n..8 + n + m].to_vec()),
        ));
        b = &b[8 + n + m..];
    }
    Ok(rows)
}
