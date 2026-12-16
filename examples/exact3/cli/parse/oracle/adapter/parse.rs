use crate::bridge::{library as k, pack::Loan};
use crate::spec::{FlagSpec, OpSpec};
use exact_diag::{ids, Applicability, Diagnostic, Fix, Id, Range};
use exact_op::{Arg, Request};
use std::{collections::BTreeMap, path::Path};

pub struct Grammar {
    pub ops: &'static [OpSpec],
    pub hosts: &'static [&'static str],
    pub global_flags: &'static [FlagSpec],
}

pub const COMMAND: &str = "command";
pub struct CommandLine {
    pub argv: Vec<String>,
    pub text: String,
    pub(crate) packet: Vec<u8>,
}
pub(crate) struct Reader<'a>(pub(crate) &'a [u8]);
impl<'a> Reader<'a> {
    pub(crate) fn take(&mut self, n: usize) -> &'a [u8] {
        let (a, b) = self.0.split_at(n);
        self.0 = b;
        a
    }
    pub(crate) fn num(&mut self) -> usize {
        u32::from_le_bytes(self.take(4).try_into().unwrap()) as usize
    }
    pub(crate) fn text(&mut self) -> String {
        let n = self.num();
        String::from_utf8(self.take(n).to_vec()).unwrap()
    }
    fn fix(&mut self) -> Fix {
        let level = match self.num() {
            0 => Applicability::MachineApplicable,
            1 => Applicability::PossiblyWrong,
            2 => Applicability::None,
            _ => unreachable!(),
        };
        let title = self.text();
        let argv = (0..self.num()).map(|_| self.text()).collect::<Vec<_>>();
        Fix::command(title, level, argv)
    }
    pub(crate) fn diag(&mut self) -> Diagnostic {
        let id = match self.num() {
            1 => ids::CLI_MISSING_VERB,
            2 => ids::CLI_UNKNOWN_VERB,
            3 => ids::CLI_HOST_UNSUPPORTED,
            4 => ids::CLI_MISSING_ARGUMENT,
            5 => ids::CLI_UNEXPECTED_ARGUMENT,
            6 => ids::CLI_UNKNOWN_FLAG,
            7 => ids::CLI_ARGUMENT_MALFORMED,
            8 => ids::EXPLAIN_UNKNOWN_ID,
            9 => ids::CLI_ARGUMENT_ENCODING,
            _ => unreachable!(),
        };
        let range = Range {
            file: self.text(),
            start: self.num(),
            end: self.num(),
            line: self.num(),
            column: self.num(),
        };
        let lost = self.text();
        let mut d = Diagnostic::new(id, self.text())
            .range(range)
            .lost(lost)
            .expected(self.text())
            .actual(self.text());
        if self.num() != 0 {
            d = d.host_fact(self.text(), self.text())
        }
        d.fixes = (0..self.num()).map(|_| self.fix()).collect();
        d
    }
}
fn count(n: usize) -> [u8; 4] {
    u32::try_from(n).unwrap().to_le_bytes()
}
fn words(items: &[&str]) -> Vec<u8> {
    let mut raw = Vec::with_capacity(4 + 8 * items.len());
    raw.extend(count(items.len()));
    let mut p = 4 + 4 * items.len();
    for s in items {
        raw.extend(count(p));
        p += 4 + s.len()
    }
    for s in items {
        raw.extend(count(s.len()));
        raw.extend(s.as_bytes())
    }
    raw
}
fn output(mut call: impl FnMut(&mut [u8]) -> usize) -> Vec<u8> {
    let mut buf = vec![0; 128];
    let n = call(&mut buf);
    if n > buf.len() {
        buf.resize(n, 0);
        assert_eq!(call(&mut buf), n)
    }
    buf.truncate(n);
    buf
}
impl CommandLine {
    pub fn new(args: &[String]) -> Self {
        let a = words(&args.iter().map(String::as_str).collect::<Vec<_>>());
        let packet = output(|d| k::xcli_line(&a, d).unwrap() as usize);
        let mut r = Reader(&packet);
        let n = r.num();
        let offsets = (0..n).map(|_| r.num()).collect::<Vec<_>>();
        let argv = (0..n)
            .map(|i| {
                let end = if i + 1 < n {
                    offsets[i + 1] - 1
                } else {
                    packet.len()
                };
                String::from_utf8(packet[offsets[i]..end].to_vec()).unwrap()
            })
            .collect();
        let text = String::from_utf8(r.0.to_vec()).unwrap();
        Self { argv, text, packet }
    }
    pub fn token(&self, i: usize) -> Range {
        self.span(i, i)
    }
    pub fn span(&self, first: usize, last: usize) -> Range {
        self.live_span(
            first.try_into().unwrap(),
            last.try_into().unwrap(),
            self.argv[last].len().try_into().unwrap(),
        )
    }
    fn live_span(&self, first: u32, last: u32, width: u32) -> Range {
        let mut dst = [0; 4];
        assert!(k::xcli_live_span(
            &self.packet,
            self.text.as_bytes(),
            first,
            last,
            width,
            &mut dst
        )
        .unwrap());
        Range {
            file: COMMAND.into(),
            start: dst[0] as usize,
            end: dst[1] as usize,
            line: dst[2] as usize,
            column: dst[3] as usize,
        }
    }
    pub fn end(&self) -> Range {
        self.live_span(u32::MAX, u32::MAX, 0)
    }
    fn current(&self) -> Vec<u8> {
        let a = words(&self.argv.iter().map(String::as_str).collect::<Vec<_>>());
        output(|d| k::xcli_live_line(&a, d).unwrap() as usize)
    }
    fn edit(&self, drop: &[u32], replace: u32, s: &str) -> Vec<String> {
        let line = self.current();
        let raw =
            output(|d| k::xcli_edit_line(&line, drop, replace, s.as_bytes(), d).unwrap() as usize);
        let mut r = Reader(&raw);
        let mut argv = vec![];
        while !r.0.is_empty() {
            argv.push(r.text())
        }
        argv
    }
    pub fn without(&self, drop: &[usize]) -> Vec<String> {
        self.edit(
            &drop
                .iter()
                .map(|&x| u32::try_from(x).unwrap_or(u32::MAX))
                .collect::<Vec<_>>(),
            u32::MAX,
            "",
        )
    }
    pub fn with(&self, i: usize, s: &str) -> Vec<String> {
        let _ = &self.argv[i];
        self.edit(&[], i.try_into().unwrap(), s)
    }
    pub(crate) fn target_at(&self, target: &str) -> usize {
        k::xcli_target_at(&self.packet, target.as_bytes()).unwrap() as usize
    }
}
pub fn refusal(id: Id, message: String, range: Range) -> Diagnostic {
    let lost = output(|d| k::xcli_refusal(d).unwrap() as usize);
    Diagnostic::new(id, message)
        .range(range)
        .lost(String::from_utf8(lost).unwrap())
}
pub fn help_fix(verb: Option<&str>) -> Fix {
    let mut b = vec![0; 4];
    if let Some(v) = verb {
        b.extend(count(v.len()));
        b.extend(v.as_bytes())
    }
    let raw =
        output(|d| k::xcli_help_fix(&b, if verb.is_some() { 4 } else { 0 }, d).unwrap() as usize);
    Reader(&raw).fix()
}
pub fn nearest<'a>(word: &str, candidates: impl IntoIterator<Item = &'a str>) -> Option<&'a str> {
    let items = candidates.into_iter().collect::<Vec<_>>();
    let mut row = vec![0; 1 + items.iter().map(|s| s.len()).max().unwrap_or(0)];
    let index = k::xcli_nearest(word.as_bytes(), &words(&items), &mut row).unwrap();
    if index == -1 {
        None
    } else {
        Some(items[usize::try_from(index).unwrap()])
    }
}
fn grammar(g: &Grammar) -> std::borrow::Cow<'static, [u8]> {
    use crate::table;
    use std::borrow::Cow;
    static STANDARD: std::sync::OnceLock<Vec<u8>> = std::sync::OnceLock::new();
    let project = || {
        let (Loan(bytes), _) = Loan::grammar(g.ops, g.hosts, g.global_flags);
        bytes
    };
    // Only the immutable table is shared. No argv, decision or answer survives.
    if std::ptr::eq(g.ops, table::OPERATIONS)
        && std::ptr::eq(g.global_flags, table::GLOBAL_FLAGS)
        && g.hosts == table::HOSTS
    {
        Cow::Borrowed(STANDARD.get_or_init(project))
    } else {
        Cow::Owned(project())
    }
}
pub fn unknown_verb(g: &Grammar, line: &CommandLine, i: usize) -> Diagnostic {
    let b = grammar(g);
    let current = line.current();
    let mut row = vec![0; 1 + g.ops.iter().map(|op| op.verb.len()).max().unwrap_or(0)];
    let raw = output(|d| {
        usize::try_from(
            k::xcli_unknown_verb(&b, &current, i.try_into().unwrap(), &mut row, d).unwrap(),
        )
        .unwrap()
    });
    Reader(&raw).diag().range(line.token(i))
}

pub type Parsed = Result<(&'static OpSpec, Request), Vec<Diagnostic>>;
pub fn parse(g: &Grammar, args: &[String], cwd: &Path) -> Parsed {
    let raw = grammar(g);
    prepared(g, &raw, args, cwd)
}
pub fn prepared(g: &Grammar, raw: &[u8], args: &[String], cwd: &Path) -> Parsed {
    let line = CommandLine::new(args);
    let mut t = vec![0; 128 + 11 * line.argv.len()];
    let mut row = vec![0; 128];
    let mut d = vec![0; 1024];
    let mut history = vec![];
    loop {
        let used = k::xcli_parse(raw, &line.packet, &history, &mut t, &mut row, &mut d).unwrap();
        if used == -1 {
            t.resize(2 * t.len(), 0);
            row.resize(2 * row.len(), 0);
            continue;
        }
        assert_ne!(used, -2, "the build requires a help row");
        let n = usize::try_from(used).unwrap();
        if n > d.len() {
            d.resize(n, 0);
            continue;
        }
        let mut r = Reader(&d[..n]);
        match r.num() {
            2 => {
                let path = r.text();
                history.push(cwd.join(path).is_file() as u8);
                continue;
            }
            1 => {
                let ds = (0..r.num()).map(|_| r.diag()).collect();
                assert!(r.0.is_empty());
                return Err(ds);
            }
            0 => {
                let op = &g.ops[r.num()];
                let host = match r.num() {
                    0 => None,
                    i => Some(g.hosts[i - 1]),
                };
                let target = match r.num() {
                    n if n == u32::MAX as usize => None,
                    n => Some(String::from_utf8(r.take(n).to_vec()).unwrap()),
                };
                let flags = g
                    .global_flags
                    .iter()
                    .chain(op.flags)
                    .map(|f| (f.name, r.num() != 0))
                    .collect();
                let mut args = BTreeMap::new();
                for a in &op.args[..r.num()] {
                    let value = match r.num() {
                        0 => None,
                        1 => Some(Arg::String(r.text())),
                        2 => Some(Arg::Path(r.text().into())),
                        3 => Some(Arg::Integer(i64::from_le_bytes(
                            r.take(8).try_into().unwrap(),
                        ))),
                        _ => unreachable!(),
                    };
                    args.insert(a.name, value);
                }
                assert!(r.0.is_empty());
                return Ok((
                    op,
                    Request {
                        verb: op.verb,
                        host,
                        target,
                        flags,
                        args,
                        argv: line.argv,
                        cwd: cwd.to_owned(),
                    },
                ));
            }
            _ => unreachable!(),
        }
    }
}
