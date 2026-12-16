mod literals;

use super::CompileError;
use contract_syntax::{Expr, File, Span, Stmt, TypeExpr};
use contract_types::strings::Strings;
use std::os::unix::ffi::OsStrExt;
use std::path::Path;

fn index(n: usize) -> u32 {
    u32::try_from(n).unwrap()
}

// Scratch estimates may exceed the ABI length even when the answer fits.
fn loan(items: usize, width: usize, prefix: usize) -> usize {
    items
        .saturating_mul(width)
        .saturating_add(prefix)
        .min(u32::MAX as usize)
}

#[derive(Default)]
struct Store(Vec<u8>);
impl Store {
    fn add(&mut self, s: &[u8]) -> [u32; 2] {
        let start = index(self.0.len());
        self.0.extend_from_slice(s);
        [start, index(s.len())]
    }
}

fn metadata(src: &[u8], dependencies: bool) -> (usize, Vec<u8>, Vec<u32>) {
    let n = src.len();
    let mut buf = vec![0; n];
    let mut spans = vec![0; loan(n, 2, 0)];
    let size = cli_k::cli_grant_metadata(
        src,
        dependencies,
        &mut vec![0; loan(n, 6, 6)],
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
        // A breadth-first wire image. The K walk orders the observations.
        let mut stmts: Vec<&Stmt> = file
            .components
            .iter()
            .flat_map(|c| &c.actions)
            .flat_map(|a| &a.body)
            .collect();
        let roots = index(stmts.len());
        let mut ends = Vec::new();
        while ends.len() < stmts.len() {
            match stmts[ends.len()] {
                Stmt::If {
                    then, otherwise, ..
                } => {
                    stmts.extend(then);
                    stmts.extend(otherwise);
                }
                Stmt::Match { some, none, .. } => {
                    stmts.extend(&some.1);
                    stmts.extend(none);
                }
                Stmt::MatchArms { arms, .. } => stmts.extend(arms.iter().flat_map(|arm| &arm.body)),
                Stmt::Call { body, .. } => stmts.extend(body),
                _ => {}
            }
            ends.push(index(stmts.len()));
        }
        let mut order = vec![0; stmts.len()];
        let length = cli_k::cli_grant_walk(roots, &ends, &mut order).unwrap();
        for &id in &order[..usize::try_from(length).unwrap()] {
            let (tag, name, span, arg) = match stmts[id as usize] {
                Stmt::Command { name, args, span } => (2, name.as_str(), *span, args.first()),
                Stmt::Send { source, span, .. } => (1, source.as_str(), *span, None),
                _ => (0, "", Span::at(0, 0, 0, 0), None),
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
        let mut out = vec![0; loan(file.modules.len(), 3, 3)];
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
        let raw = std::fs::read(path).ok()?;
        let n = raw.len();
        let mut cursor = [index(self.text.len()), index(self.lits.len())];
        // At least two source bytes per emitted literal, including an
        // empty template chunk. K reserves the suffix and publishes both lengths.
        self.text.resize(loan(n, 1, self.text.len()), 0);
        self.lits.resize(loan(n, 2, self.lits.len()), 0);
        let status = cli_k::cli_grant_collect(
            &raw,
            ts,
            &mut vec![0; n],
            &mut vec![0; loan(n, 1, 1)],
            &mut vec![0; n],
            &mut vec![0; n],
            &mut vec![0; n],
            &mut self.lits,
            &mut self.text,
            &mut cursor,
        )
        .unwrap();
        self.text.truncate(cursor[0] as usize);
        self.lits.truncate(cursor[1] as usize);
        assert_ne!(status, -1, "short literal loan");
        (status >= 0).then_some(())
    }
}

#[derive(Default)]
struct Files {
    names: Vec<u8>,
    paths: Vec<u32>,
    cursor: [u32; 2],
    order: Vec<u32>,
    state: [u32; 10],
}

impl Files {
    fn request(&mut self, kept: bool, status: u64, name: &[u8]) -> i32 {
        cli_k::cli_grants_check(
            kept,
            status,
            name,
            &self.names,
            &self.paths,
            &self.order,
            &mut self.state,
        )
        .unwrap()
    }
    fn append(&mut self, path: &Path) {
        let bytes = path.as_os_str().as_bytes();
        self.names.resize(loan(bytes.len(), 1, self.names.len()), 0);
        self.paths.resize(loan(self.paths.len(), 1, 2), 0);
        let id = cli_k::cli_grant_path(bytes, &mut self.names, &mut self.paths, &mut self.cursor)
            .unwrap();
        assert!(id >= 0, "source paths exceed a K loan");
        self.names.truncate(self.cursor[0] as usize);
        self.paths.truncate(self.cursor[1] as usize * 2);
    }
    fn file(&self, id: u32) -> &Path {
        let p = id as usize * 2;
        let bytes = &self.names[self.paths[p] as usize..][..self.paths[p + 1] as usize];
        Path::new(std::ffi::OsStr::from_bytes(bytes))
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
    let mut names = vec![0; loan(src.text.len(), 2, 0)];
    let n = loan(src.text.len(), 16, 1024);
    let len = cli_k::cli_kept_names(
        &src.text,
        &src.lits,
        ts,
        &mut spec,
        &mut names,
        &mut [0; 7],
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
    // A host iterator slot per open depth. K selects the slot and when to close it.
    let mut handles = Vec::new();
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
                let slot = io.state[1] as usize;
                handles.resize_with(slot + 1, || None);
                handles[slot] = std::fs::read_dir(&path).ok();
                0
            }
            9 => match handles[io.state[1] as usize]
                .as_mut()
                .and_then(Iterator::next)
            {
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
                io.append(&path);
                0
            }
            12 => {
                handles.truncate(io.state[1] as usize + 1);
                0
            }
            13 => {
                handles.clear();
                io.order.resize(io.cursor[1] as usize, 0);
                let n = cli_k::cli_grant_order(&io.names, &io.paths, &mut io.order).unwrap();
                assert_eq!(n as usize, io.cursor[1] as usize);
                0
            }
            14 => std::fs::read(io.file(io.state[5]))
                .map_or(0, |s| cli_k::cli_child_import(&s).unwrap()),
            15 => src.read(io.file(io.state[5]), io.state[9] != 0).is_some() as u64,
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
    let mut schedule = vec![0; loan(uses.len(), 1, 4)];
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
    schedule.truncate(usize::try_from(n).unwrap());
    syntax.spans.push(Span::at(io.state[8], 0, 0, 0));
    let mut keys = vec![0; loan(src.text.len(), 2, 0)];
    let mut messages = vec![0; 768];
    let mut rows = vec![0; loan(schedule.len() / 3, 8, 0)];
    let count = loop {
        let n = cli_k::cli_grant_publish(
            &syntax.data.0,
            base.as_bytes(),
            &src.text,
            &syntax.statements,
            &syntax.modules,
            &syntax.lines,
            &syntax.table,
            &src.lits,
            &schedule,
            index(syntax.resources.len() / 5),
            io.cursor[1],
            io.state[9] != 0,
            &mut keys,
            &mut messages,
            &mut rows,
        )
        .unwrap();
        if n == -5 {
            let _ = strings.unwrap().base_table();
            unreachable!()
        }
        if n != -1 {
            break usize::try_from(n).unwrap();
        }
        let next = loan(messages.len(), 2, 0);
        assert!(next > messages.len(), "diagnostics exceed a K byte loan");
        messages.resize(next, 0);
    };
    rows[..count * 8]
        .chunks_exact(8)
        .map(|r| {
            let at = r[2] as usize * 8;
            let start = rows[at + 6] as usize;
            let bytes = &messages[start..][..rows[at + 7] as usize];
            assert_eq!(r[5], 0);
            CompileError {
                pass: ["warning"][r[0] as usize],
                id: ["grant-device-missing", "grant-missing"][r[1] as usize].into(),
                message: String::from_utf8(bytes.to_vec()).unwrap(),
                span: syntax.spans[r[3] as usize],
                file: (r[4] != u32::MAX).then(|| io.file(r[4]).into()),
                related: Box::new([]),
            }
        })
        .collect()
}
