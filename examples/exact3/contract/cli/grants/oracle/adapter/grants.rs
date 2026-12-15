mod literals;

use super::CompileError;
use contract_syntax::{Expr, File, Span, Stmt, TypeExpr};
use contract_types::strings::Strings;
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};

fn index(n: usize) -> u32 {
    u32::try_from(n).unwrap()
}

#[derive(Default)]
struct Store(Vec<u8>);
impl Store {
    fn add(&mut self, s: &[u8]) -> [u32; 2] {
        let start = index(self.0.len());
        self.0.extend_from_slice(s);
        [start, index(s.len())]
    }
    fn get(&self, range: &[u32]) -> &[u8] {
        let start = range[0] as usize;
        &self.0[start..][..range[1] as usize]
    }
}

fn metadata(src: &[u8], dependencies: bool) -> (usize, Vec<u8>, Vec<u32>) {
    let n = src.len();
    let mut buf = vec![0; n];
    let mut spans = vec![0; 2 * n];
    let size = cli_k::cli_grant_metadata(
        src,
        dependencies,
        &mut vec![0; 6 * (n + 1)],
        &mut buf,
        &mut spans,
    )
    .unwrap();
    (usize::try_from(size).unwrap(), buf, spans)
}

#[derive(Default)]
struct Syntax {
    data: Store,
    resources: Vec<u32>,
    statements: Vec<u32>,
    spans: Vec<Span>,
    shapes: Vec<u32>,
    fields: Vec<u32>,
    modules: Vec<u32>,
    lines: Vec<u32>,
    table: Vec<u32>,
}

impl Syntax {
    fn new(file: &File) -> Self {
        let mut x = Self::default();
        for r in file.components.iter().flat_map(|c| &c.resources) {
            x.spans.push(r.span);
            x.resources.extend(x.data.add(r.source.as_bytes()));
            let (tag, name) = match &r.shape {
                TypeExpr::Named(n, _) => (1, n.as_str()),
                _ => (0, ""),
            };
            x.resources.push(tag);
            x.resources.extend(x.data.add(name.as_bytes()));
        }
        let mut stack = vec![];
        for a in file.components.iter().flat_map(|c| &c.actions) {
            stack.extend(a.body.iter().rev());
            while let Some(stmt) = stack.pop() {
                let (tag, name, span, arg) = match stmt {
                    Stmt::Command { name, args, span } => (2, name.as_str(), *span, args.first()),
                    Stmt::Send { source, span, .. } => (1, source.as_str(), *span, None),
                    other => {
                        match other {
                            Stmt::If {
                                then, otherwise, ..
                            } => {
                                stack.extend(otherwise.iter().rev());
                                stack.extend(then.iter().rev());
                            }
                            Stmt::Match { some, none, .. } => {
                                stack.extend(none.iter().rev());
                                stack.extend(some.1.iter().rev());
                            }
                            Stmt::MatchArms { arms, .. } => {
                                for arm in arms.iter().rev() {
                                    stack.extend(arm.body.iter().rev());
                                }
                            }
                            Stmt::Call { body, .. } => stack.extend(body.iter().rev()),
                            _ => {}
                        }
                        (0, "", Span::at(0, 0, 0, 0), None)
                    }
                };
                x.spans.push(span);
                x.statements.push(tag);
                x.statements.extend(x.data.add(name.as_bytes()));
                x.statements.extend(match arg {
                    Some(Expr::Str(s, _)) => [1, index(s.len())],
                    Some(_) => [2, 0],
                    None => [0, 0],
                });
            }
        }
        x
    }

    fn uses(&mut self, file: &File) -> Vec<u32> {
        for shape in &file.shapes {
            self.shapes.extend(self.data.add(shape.name.as_bytes()));
            self.shapes.push(index(self.fields.len()));
            for field in &shape.fields {
                self.fields.extend(self.data.add(field.name.as_bytes()));
            }
            self.shapes.push(index(self.fields.len()));
        }
        for m in &file.modules {
            for s in [&m.name, &m.extension, &m.declared] {
                self.modules.extend(self.data.add(s.as_bytes()));
            }
            let (n, buf, ranges) = metadata(m.substitute.as_bytes(), false);
            self.modules.push(index(self.lines.len()));
            for r in ranges[..n].chunks_exact(2) {
                self.lines
                    .extend(self.data.add(&buf[r[0] as usize..r[1] as usize]));
            }
            self.modules.push(index(self.lines.len()));
        }
        let mut out = vec![0; 3 * (file.modules.len() + 1)];
        let n = cli_k::cli_grant_uses(
            &self.data.0,
            &self.resources,
            &self.statements,
            &self.shapes,
            &self.fields,
            &self.modules,
            &self.lines,
            &mut out,
        )
        .unwrap();
        out.truncate(usize::try_from(n).unwrap());
        out
    }
}

pub(crate) fn source_use(file: &File, name: &str, commands: bool) -> Option<Span> {
    let x = Syntax::new(file);
    let id = cli_k::cli_source_use(
        &x.data.0,
        &x.resources,
        &x.statements,
        name.as_bytes(),
        commands,
    )
    .unwrap();
    id.checked_sub(1).map(|p| x.spans[p as usize])
}

#[derive(Default)]
struct Source {
    text: Vec<u8>,
    lits: Vec<u32>,
}
impl Source {
    fn read(&mut self, path: &Path, ts: bool) -> Option<()> {
        let raw = std::fs::read_to_string(path).ok()?;
        for l in literals::literals(&raw, ts)? {
            let at = index(self.text.len());
            self.text.extend_from_slice(l.text.as_bytes());
            self.lits
                .extend([at, index(self.text.len()), l.joined as u32, l.grant as u32]);
        }
        Some(())
    }
}

#[derive(Default)]
struct Files {
    names: Store,
    paths: Vec<u32>,
    files: Vec<PathBuf>,
    order: Vec<u32>,
    state: [u32; 10],
}

impl Files {
    fn request(&mut self, kept: bool, status: u64, name: &[u8]) -> i32 {
        cli_k::cli_grants_check(
            kept,
            status,
            name,
            &self.names.0,
            &self.paths,
            &self.order,
            &mut self.state,
        )
        .unwrap()
    }
    fn file(&self) -> &Path {
        &self.files[self.state[5] as usize]
    }
}

/// Kept names in literal data-module grants, in declaration order.
pub fn kept_names(root: &Path) -> Vec<String> {
    let mut io = Files::default();
    let mut status = 0;
    let (path, ts) = loop {
        match io.request(true, status, &[]) {
            0 => return vec![],
            1 => status = root.join("app.ts").is_file() as u64,
            2 => status = root.join("data/Cargo.toml").is_file() as u64,
            3 => break (root.join("app.ts"), true),
            4 => break (root.join("data/src/lib.rs"), false),
            _ => unreachable!(),
        }
    };
    let mut src = Source::default();
    if src.read(&path, ts).is_none() {
        return vec![];
    }
    let mut spec = vec![0; src.text.len()];
    let mut names = vec![0; src.text.len() * 2];
    let n = 1024 + src.text.len() * 16;
    let len = cli_k::cli_kept_names(
        &src.text,
        &src.lits,
        ts,
        &mut spec,
        &mut names,
        &mut vec![0; n],
        &mut vec![0; n],
        &mut vec![0; n],
        &mut vec![0; n],
        &mut vec![0; n],
    )
    .unwrap();
    names[..usize::try_from(len).unwrap()]
        .chunks_exact(2)
        .map(|r| String::from_utf8(spec[r[0] as usize..r[1] as usize].to_vec()).unwrap())
        .collect()
}

pub(crate) fn check(file: &File, root: &Path, strings: Option<&Strings>) -> Vec<CompileError> {
    let mut io = Files::default();
    let mut stack = Vec::new();
    let mut path = root.to_owned();
    let mut name = Vec::new();
    let mut syntax = Syntax::default();
    let mut uses = vec![];
    let mut src = Source::default();
    let mut reply = 0;
    loop {
        reply = match io.request(false, reply, &name) {
            0 => return vec![],
            5 => root.join("app.json").is_file() as u64,
            6 => {
                syntax = Syntax::new(file);
                uses = syntax.uses(file);
                uses.len() as u64
            }
            7 => {
                std::fs::read(root.join("package.json")).map_or(0, |s| metadata(&s, true).0 as u64)
            }
            8 => {
                stack.push(std::fs::read_dir(&path).ok());
                0
            }
            9 => match stack.last_mut().unwrap().as_mut().and_then(Iterator::next) {
                None => 0,
                Some(Err(_)) => 2,
                Some(Ok(entry)) => {
                    path = entry.path();
                    name = entry.file_name().as_bytes().to_vec();
                    1
                }
            },
            10 => path.is_dir() as u64,
            11 => {
                io.paths.extend(io.names.add(path.as_os_str().as_bytes()));
                io.files.push(path.clone());
                0
            }
            12 => {
                stack.pop();
                0
            }
            13 => {
                stack.clear();
                io.order.resize(io.files.len(), 0);
                let n = cli_k::cli_grant_order(&io.names.0, &io.paths, &mut io.order).unwrap();
                assert_eq!(n as usize, io.files.len());
                0
            }
            14 => std::fs::read(io.file()).map_or(0, |s| cli_k::cli_child_import(&s).unwrap()),
            15 => src.read(io.file(), io.state[9] != 0).is_some() as u64,
            16 => root.join("app.ts").is_file() as u64,
            17 => break,
            other => panic!("invalid K grant request {other}"),
        }
    }
    let mut locales = vec![];
    let mut tables = vec![];
    if let Some(strings) = strings {
        for (locale, keys) in &strings.tables {
            locales.extend(syntax.data.add(locale.as_bytes()));
            tables.push(keys);
        }
    }
    let mut schedule = vec![0; 4 + uses.len()];
    let n = cli_k::cli_grant_schedule(
        strings.is_some(),
        strings.map_or("", |s| s.base.as_str()).as_bytes(),
        &syntax.data.0,
        &locales,
        &io.state,
        &uses,
        &mut schedule,
    )
    .unwrap();
    let base = match schedule[0] {
        0 => "en",
        u32::MAX => strings.unwrap().base.as_str(),
        id => {
            for key in tables[id as usize - 1].keys() {
                syntax.table.extend(syntax.data.add(key.as_bytes()));
            }
            strings.unwrap().base.as_str()
        }
    };
    let valid = schedule[0] != u32::MAX;
    let mut out = vec![];
    let mut keys = vec![0; src.text.len() * 2];
    for r in schedule[1..usize::try_from(n).unwrap()].chunks_exact(3) {
        let (kind, p, q) = (r[0], r[1] as usize, r[2] as usize);
        let mut lines = &[][..];
        let mut path = None;
        let (call, span, id): (&[u8], Span, &str) = match kind {
            1 => (b"exactMIDI()", syntax.spans[p - 1], "grant-device-missing"),
            2 => {
                let at = (p - 1 - syntax.resources.len() / 5) * 5;
                (
                    syntax.data.get(&syntax.statements[at + 1..]),
                    syntax.spans[p - 1],
                    "grant-device-missing",
                )
            }
            3..=5 => {
                path = Some(io.files[q].clone().into_boxed_path());
                (b"", Span::at(r[1], 0, 0, 0), "grant-missing")
            }
            6 => {
                let m = &syntax.modules[q..];
                lines = &syntax.lines[m[6] as usize..m[7] as usize];
                (
                    syntax.data.get(&m[4..]),
                    syntax.spans[p - 1],
                    "grant-missing",
                )
            }
            _ => unreachable!(),
        };
        let mut dst = vec![0; 768];
        let len = loop {
            let n = cli_k::cli_grant_warning(
                kind,
                call,
                &syntax.data.0,
                base.as_bytes(),
                &src.text,
                lines,
                &syntax.table,
                &src.lits,
                io.state[9] != 0,
                valid,
                &mut keys,
                &mut dst,
            )
            .unwrap();
            if n == -5 {
                let _ = strings.unwrap().base_table();
                unreachable!()
            }
            if n != -1 {
                break usize::try_from(n).unwrap();
            }
            dst.resize(dst.len() * 2, 0);
        };
        if len > 0 {
            dst.truncate(len);
            out.push(CompileError {
                pass: "warning",
                id: id.into(),
                message: String::from_utf8(dst).unwrap(),
                span,
                file: path,
                related: Box::new([]),
            });
        }
    }
    out
}
