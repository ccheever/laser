use super::*;
use crate::cst::SyntaxKind;
use crate::migrate::Edit;
use crate::params::{ComponentParam, ParamAttr, ParamValue};
use std::cell::OnceCell;
use std::collections::HashMap;
use std::rc::Rc;
const NONE: u32 = u32::MAX;

fn capacity(span: Span) -> SyntaxError {
    SyntaxError {
        id: "syntax-declaration-capacity",
        message: "declaration exceeds the K slice limit".into(),
        span,
    }
}
fn count(n: usize, span: Span) -> R<u32> {
    u32::try_from(n).map_err(|_| capacity(span))
}

// The lexer stream is immutable for the life of one Rust parser. Children
// borrow suffixes by index. The map projects authored spans back to token
// handles without searching the whole stream for each attribute.
#[derive(Clone)]
pub(super) struct Packed {
    words: Rc<Vec<u32>>,
    bytes: Rc<String>,
    index: Rc<OnceCell<HashMap<(u32, u32), u32>>>,
}

struct Rows {
    base: usize,
    a: Vec<u32>,
    root: u32,
    text: Rc<String>,
    tokens: Rc<Vec<u32>>,
    first: usize,
    index: Rc<OnceCell<HashMap<(u32, u32), u32>>>,
    expr: Vec<Expr>,
    args: Vec<Vec<Expr>>,
    targets: Vec<String>,
    stmts: Vec<Stmt>,
    attrs: Vec<Attr>,
    frame: Frame,
}

impl Rows {
    fn pack(p: &Parser, from: usize, max: usize) -> R<Packed> {
        let span = p.peek().span;
        let size = (p.tokens.len() - from).min(max);
        count(size * 11, span)?;
        // PACKED
        let mut tokens = Vec::new();
        let mut text = String::new();
        let mut lines = None;
        for t in p.tokens.iter().skip(from).take(max) {
            let at = t.span;
            let (kind, word, n, unit) = match &t.kind {
                TokenKind::Ident(s) => (0, s.as_str(), 0, 0),
                // Lookahead windows only use kind and identifier text.
                // Rebuilding the source line table here would rescan the
                // whole file for every assignment in an action.
                TokenKind::Number(n) if max==3 => (1,"",n.to_bits(),0),
                TokenKind::Number(n) => {
                    let src = lines.get_or_insert_with(|| p.source.lines().collect::<Vec<_>>());
                    let s = src
                        .get((at.line - 1) as usize)
                        .and_then(|line| line.get((at.col - 1) as usize..(at.end_col - 1) as usize))
                        .unwrap_or("");
                    (1, s, n.to_bits(), 0)
                }
                TokenKind::Unit(n, u) => (
                    2,
                    "",
                    n.to_bits(),
                    count(
                        crate::grammar_table::KNOWN_UNITS.iter().position(|v| v == u).unwrap(),
                        at,
                    )?,
                ),
                TokenKind::Str(s) => (3, s.as_str(), 0, 0),
                TokenKind::Template(s) => (4, s.as_str(), 0, 0),
                TokenKind::Punct(s) => (5, *s, 0, 0),
                TokenKind::Newline => (6, "", 0, 0),
                TokenKind::Indent => (7, "", 0, 0),
                TokenKind::Dedent => (8, "", 0, 0),
                TokenKind::Eof => (9, "", 0, 0),
            };
            let lo = text.len();
            text.push_str(word);
            tokens.extend([
                kind,
                at.line,
                at.col,
                at.end_col,
                at.source_id,
                t.raw_idx.unwrap_or(NONE),
                count(lo, at)?,
                count(text.len(), at)?,
                n as u32,
                (n >> 32) as u32,
                unit,
            ]);
        }
        Ok(Packed {
            words: Rc::new(tokens),
            bytes: Rc::new(text),
            index: Default::default(),
        })
    }
    fn new(p: &Parser, max: usize) -> R<Self> {
        let (packed, first) = if max == usize::MAX {
            if p.decl_tokens.get().is_none() {
                let _ = p.decl_tokens.set(Self::pack(p, 0, max)?);
            }
            (p.decl_tokens.get().unwrap().clone(), p.pos * 11)
        } else {
            (Self::pack(p, p.pos, max)?, 0)
        };
        let size = (packed.words.len() - first) / 11;
        let words = 512 + size.min(128) * 12;
        Ok(Self {
            base: p.pos,
            a: vec![0; words],
            root: NONE,
            tokens: packed.words,
            first,
            index: packed.index,
            text: packed.bytes,
            expr: vec![],
            args: vec![],
            targets: vec![],
            stmts: vec![],
            attrs: vec![],
            frame: Frame::default(),
        })
    }
    fn word(&self, id: u32) -> String {
        let i = self.first + id as usize * 11;
        self.text[self.tokens[i + 6] as usize..self.tokens[i + 7] as usize].into()
    }
    fn span(&self, id: u32) -> Span {
        let w = &self.tokens[self.first + id as usize * 11..];
        Span::at(w[1], w[2], w[3], w[4])
    }
    fn row(&self, r: u32) -> &[u32] {
        &self.a[r as usize + 3..]
    }
    fn tag(&self, r: u32) -> u32 {
        self.a[r as usize + 1]
    }
    fn list(&self, last: u32) -> Vec<u32> {
        let mut result = vec![];
        if last != NONE {
            let mut item = last;
            loop {
                item = self.a[item as usize + 2];
                result.push(item);
                if item == last {
                    break;
                }
                assert!(result.len() < self.a.len());
            }
        }
        result
    }
    fn pair(&self, id: u32) -> (String, Span) {
        let t = self.row(id);
        (self.word(t[0]), self.span(t[1]))
    }
    fn ty(&self, id: u32) -> TypeExpr {
        let x = self.row(id);
        let at = self.span(x[2]);
        match self.tag(id) {
            0 => TypeExpr::Enum(self.list(x[0]).iter().map(|&i| self.word(self.row(i)[0])).collect(), at),
            1 => TypeExpr::Id(
                self.word(x[0]),
                [IdCarrier::String, IdCarrier::Number][x[1] as usize],
                at,
            ),
            2 => TypeExpr::Named(if x[0] == NONE { "string".into() } else { self.word(x[0]) }, at),
            3 => TypeExpr::Option(Box::new(self.ty(x[0])), at),
            4 => TypeExpr::List(Box::new(self.ty(x[0])), at),
            5 => TypeExpr::BoundedList(Box::new(self.ty(x[0])), x[1].try_into().unwrap(), at),
            6 => TypeExpr::Action(
                (x[1] != NONE).then(|| self.list(x[0]).iter().map(|&i| self.ty(i)).collect()),
                at,
            ),
            7 => TypeExpr::Infer(at),
            _ => unreachable!(),
        }
    }
    fn number(&self, id: u32) -> f64 {
        let i = self.first + id as usize * 11;
        f64::from_bits(self.tokens[i + 8] as u64 | (self.tokens[i + 9] as u64) << 32)
    }
    fn publish(&self, p: &mut Parser) {
        for i in self.list(self.a[11]) {
            let e = self.row(i);
            let at = self.span(e[0]);
            match self.tag(i) {
                0 => {
                    p.names.names.insert(at, self.span(e[1]));
                }
                1 => {
                    p.names.sources.insert(at, self.span(e[1]));
                }
                2 => {
                    let end = p.pos;
                    p.pos = self.base + e[1] as usize;
                    p.record_extent(at);
                    p.pos = end;
                }
                _ => unreachable!(),
            }
        }
        for i in self.list(self.a[7]) {
            let e = self.row(i);
            let start = self.span(e[0]);
            match self.tag(i) {
                3 | 4 => {
                    let open = self.span(e[0] + 1);
                    let close = self.span(e[1]);
                    let retired = self.tag(i) == 4;
                    if retired {
                        let mut d = Self::new(p, 0).expect("empty loan");
                        Rc::make_mut(&mut d.tokens).extend([9, 0, 0, 0, 0, NONE, 0, 0, 0, 0, 0]);
                        d.text = Rc::new(self.ty(e[2]).to_string());
                        p.retired.push(d.lookup(303, &[], start).unwrap_err());
                    }
                    let edits = if retired {
                        Some(&mut p.edits)
                    } else {
                        p.canonical_option_edits.as_mut()
                    };
                    if let Some(edits) = edits {
                        edits.extend([
                            Edit::new(start, start, ""),
                            Edit::new(open, open, ""),
                            Edit::new(close, close, if retired { "[]" } else { "?" }),
                        ]);
                    }
                }
                tag => {
                    let at = p.pos;
                    p.pos = self.base + e[0] as usize;
                    let mark = p.mark();
                    p.pos = self.base + e[1] as usize;
                    p.finish(
                        mark,
                        match tag {
                            1 => SyntaxKind::IndentBlock,
                            2 => SyntaxKind::OptionalType,
                            8 => SyntaxKind::SlashdashItem,
                            9 => SyntaxKind::ComponentDecl,
                            _ => unreachable!(),
                        },
                    );
                    p.pos = at;
                }
            }
        }
    }
    fn expression(&self, id: u32) -> Expr {
        self.expr[id as usize].clone()
    }
    fn optional(&self, id: u32) -> Option<Expr> {
        (id != NONE).then(|| self.expression(id))
    }
    fn parse(p: &mut Parser, op: u32, owner: Span) -> R<Self> {
        Self::run(p, op, owner, "")
    }
    fn run(p: &mut Parser, op: u32, owner: Span, dirs: &str) -> R<Self> {
        let mut d = Self::new(p, usize::MAX)?;
        let mut dst = vec![0; 1024 + d.text.len().min(4096) * 3];
        let mut replies = vec![];
        if matches!(op, 39 | 139) {
            replies.push(p.recover as u32);
        }
        if op == 68 {
            replies.push(count(dirs.len(), owner)?);
            replies.push(0);
            for prev in p.names.collections.iter().flat_map(|c| &c.declarations) {
                let lo = count(d.text.len(), owner)?;
                Rc::make_mut(&mut d.text).push_str(&prev.name);
                replies.extend([lo, count(d.text.len(), owner)?, prev.span.line, prev.span.col]);
                replies[1] = count((replies.len() - 2) / 4, owner)?;
            }
            Rc::make_mut(&mut d.text).push_str(dirs);
        }
        let mut depths = vec![];
        let mut state = [0; 32];
        loop {
            count(replies.len(), owner)?;
            // START_STEP
            let r = syntax_ffi::cs_decl_step(
                op,
                &d.tokens[d.first..],
                d.text.as_bytes(),
                &replies,
                &mut d.a,
                &mut dst,
                &mut state,
            )
            .map_err(|_| capacity(owner))?;
            // VISIT_STEP
            if r.status == 3 {
                state.fill(0);
                count(d.a.len() * 2, owner)?;
                d.a.resize(d.a.len() * 2, 0);
                continue;
            }
            if r.status == 6 {
                state.fill(0);
                count(dst.len() * 2, owner)?;
                dst.resize(dst.len() * 2, 0);
                continue;
            }
            p.pos = d.base + d.a[1] as usize;
            if matches!(op, 39 | 139) {
                p.in_block = d.a[8] == 1;
            }
            if r.status == 403 {
                return Err(SyntaxError {
                    id: "syntax-declaration-input",
                    message: format!("invalid child progress at {}", r.value),
                    span: p.peek().span,
                });
            }
            if r.status == 404 {
                unreachable!()
            }
            if r.status == 402 {
                let child = d.a[4];
                let mut data = vec![];
                let response = (|| -> R<usize> {
                    Ok(match child {
                        6 | 8 => {
                            let v = p.expr()?;
                            if child == 6 {
                                d.play(&v, &mut data)?
                            } else {
                                let mut calls = vec![];
                                d.calls(&v, &mut calls);
                                data.push(count(calls.len(), owner)?);
                                data.extend(calls);
                            }
                            d.expr.push(v);
                            d.expr.len() - 1
                        }
                        7 => {
                            let row = d.row(d.a[5]);
                            let v = d.expression(row[5]);
                            let at = v.span();
                            p.built(
                                [row[5], row[8], row[9]]
                                    .into_iter()
                                    .map(|i| depths[i as usize])
                                    .max()
                                    .unwrap(),
                                at,
                            )?;
                            let mut node = Expr::Ternary(
                                Box::new(v),
                                Box::new(d.expression(row[8])),
                                Box::new(d.expression(row[9])),
                                at,
                            );
                            let start = d.base + row[10] as usize;
                            p.record_expression(start, &mut node);
                            let end = p.pos;
                            p.pos = start;
                            let mark = p.mark();
                            p.pos = end;
                            p.finish(mark, SyntaxKind::TernaryExpr);
                            d.expr.push(node);
                            d.expr.len() - 1
                        }
                        1 | 4 => {
                            let v = {
                                let read =
                                    |q: &mut Parser| if child == 1 { q.expr() } else { q.parse_duration_expr() };
                                if matches!(op, 49 | 52 | 105 | 201..=204) && d.a[10] != NONE {
                                    p.discarding(read)?
                                } else {
                                    read(p)?
                                }
                            };
                            d.expr.push(v);
                            d.expr.len() - 1
                        }
                        2 => {
                            d.args.push(p.call_args()?);
                            d.args.len() - 1
                        }
                        3 => {
                            d.targets.push(p.parse_source_target(owner)?);
                            d.targets.len() - 1
                        }
                        5 => {
                            let stmt = if d.a[10] != NONE {
                                p.discarding(|q| q.stmt(owner))?
                            } else {
                                p.stmt(owner)?
                            };
                            d.stmts.push(stmt);
                            d.stmts.len() - 1
                        }
                        9 => d.attr_child(p, &mut data)?,
                        60..=64 => {
                            if d.a[10] != NONE {
                                p.discarding(|q| d.binding_request(q, child, dirs, &mut data))?
                            } else {
                                d.binding_request(p, child, dirs, &mut data)?
                            }
                        }
                        10..=51 | 120..=141 => d.component_request(p, child)?,
                        _ => panic!("child {child}"),
                    })
                })();
                let value = match response {
                    Ok(i) => i,
                    Err(err) => {
                        d.publish(p);
                        return Err(err);
                    }
                };
                replies.extend([child, r.value, count(p.pos - d.base, owner)?, count(value, owner)?]);
                depths.resize(d.expr.len(), p.last);
                replies.extend(data);
                continue;
            }
            d.publish(p);
            if r.status != 0 {
                let raw = std::str::from_utf8(&dst[..d.a[3] as usize]).unwrap();
                let (id, message) = raw
                    .split_once('|')
                    .unwrap_or_else(|| panic!("status {} op {op} at {}", r.status, r.value));
                return Err(SyntaxError {
                    id: static_id(id),
                    message: message.into(),
                    span: d.span(r.value),
                });
            }
            d.root = r.value;
            return Ok(d);
        }
    }
}
impl Parser<'_> {
    pub(super) fn type_expr(&mut self) -> R<TypeExpr> {
        let d = Rows::parse(self, 38, self.peek().span)?;
        Ok(d.ty(d.root))
    }
    pub(super) fn clause_ahead(&mut self, word: &str, continued: &mut bool) -> bool {
        let Ok(d) = Rows::new(self, 3) else { return false };
        let Ok(flags) = syntax_ffi::cs_decl_clause(&d.tokens, d.text.as_bytes(), word.as_bytes(), *continued)
        else {
            return false;
        };
        // VISIT_CLAUSE
        self.pos += (flags & 3) as usize;
        *continued = flags & 4 != 0;
        flags & 8 != 0
    }
    pub(super) fn params_section(&mut self) -> R<Vec<ComponentParam>> {
        let d = Rows::parse(self, 142, self.peek().span)?;
        Ok(d.list(d.row(d.root)[3])
            .into_iter()
            .map(|id| {
                let x = d.row(id);
                let attrs = d
                    .list(x[4])
                    .into_iter()
                    .map(|i| {
                        let a = d.row(i);
                        let value = d.row(a[1])[0];
                        ParamAttr {
                            name: d.word(a[0]),
                            value: match d.tag(a[1]) {
                                0 => ParamValue::Str(d.word(value)),
                                1 => ParamValue::Number(d.number(value)),
                                _ => unreachable!(),
                            },
                            span: d.span(a[2]),
                        }
                    })
                    .collect();
                ComponentParam {
                    name: d.word(x[0]),
                    kind: d.text[x[1] as usize..x[6] as usize].into(),
                    default: d.word(x[2]),
                    default_span: d.span(x[3]),
                    attrs,
                    span: d.span(x[5]),
                }
            })
            .collect())
    }
    pub(super) fn mutation(&mut self) -> R<MutationDecl> {
        let d = Rows::parse(self, 46, self.peek().span)?;
        let x = d.row(d.root);
        let then = (x[4] != NONE).then(|| d.pair(x[4]));
        Ok(MutationDecl {
            name: d.word(x[0]),
            shape: d.ty(x[1]),
            mode: [MutationMode::Newest, MutationMode::Queue, MutationMode::Parallel][x[2] as usize],
            refreshes: d.list(x[3]).iter().map(|&i| d.pair(i)).collect(),
            then,
            span: d.span(x[5]),
        })
    }
    pub(super) fn source_decl(&mut self) -> R<SourceDecl> {
        let d = Rows::parse(self, 25, self.peek().span)?;
        let x = d.row(d.root);
        let params = d
            .list(x[1])
            .into_iter()
            .map(|id| {
                let v = d.row(id);
                Param {
                    name: d.word(v[0]),
                    ty: Some(d.ty(v[1])),
                    span: d.span(v[2]),
                }
            })
            .collect();
        let lines = d
            .list(x[4])
            .into_iter()
            .map(|id| {
                let v = d.row(id);
                let words = d
                    .list(v[1])
                    .into_iter()
                    .map(|w| {
                        let s = d.word(d.row(w)[0]);
                        match d.tag(w) {
                            0 => SourceWord::Bare(s),
                            1 => SourceWord::Quoted(s),
                            2 => SourceWord::Number(s),
                            _ => unreachable!(),
                        }
                    })
                    .collect();
                SourceLine {
                    key: d.word(v[0]),
                    words,
                    span: d.span(v[2]),
                }
            })
            .collect();
        Ok(SourceDecl {
            name: d.word(x[0]),
            params,
            profile: [SourceProfile::Shape, SourceProfile::RemoteX3rs][x[2] as usize],
            shape: d.ty(x[3]),
            lines,
            span: d.span(x[5]),
        })
    }
}
impl Rows {
    fn token(&self, span: Span) -> u32 {
        let index = self.index.get_or_init(|| {
            let mut ids = HashMap::new();
            for (i, w) in self.tokens.chunks_exact(11).enumerate() {
                if w[0] < 6 {
                    ids.entry((w[1], w[2]))
                        .or_insert(u32::try_from(i).expect("checked token loan"));
                }
            }
            ids
        });
        index[&(span.line, span.col)] - u32::try_from(self.first / 11).expect("checked token offset")
    }
    fn calls(&self, expr: &Expr, calls: &mut Vec<u32>) {
        if let Expr::Call(_, _, span) = expr {
            calls.push(self.token(*span));
        }
        for child in expr.operands() {
            self.calls(child, calls);
        }
    }
    fn play(&mut self, expr: &Expr, data: &mut Vec<u32>) -> R<()> {
        if let Expr::Call(_, args, span) = expr {
            data.extend([self.token(*span), count(args.len(), *span)?]);
            for arg in args {
                let (name, v) = match arg {
                    Expr::NamedArg(_, v, at) => (self.token(*at), &**v),
                    _ => (NONE, arg),
                };
                let at = self.token(v.span());
                let ident = if matches!(v, Expr::Ident(..)) { at } else { NONE };
                data.extend([name, self.token(arg.span()), ident, at, count(self.expr.len(), *span)?]);
                self.expr.push(v.clone());
            }
        } else {
            data.extend([NONE, 0]);
        }
        Ok(())
    }
    fn options(&self, last: u32) -> Vec<(String, Expr, Span)> {
        self.list(last)
            .into_iter()
            .map(|id| {
                let x = self.row(id);
                (self.word(x[0]), self.expression(x[1]), self.span(x[2]))
            })
            .collect()
    }
    fn signed(&self, id: u32) -> f64 {
        let x = self.row(id);
        f64::from_bits(x[0] as u64 | ((x[1] as u64) << 32))
    }
    fn value(&self, id: u32) -> PropertyValue {
        let v = self.row(id)[0];
        match self.tag(id) {
            0 => PropertyValue::Number(self.signed(id)),
            1 => PropertyValue::String(self.word(v)),
            2 => PropertyValue::Bool(v != 0),
            3 => PropertyValue::None,
            4 => PropertyValue::Some,
            5 => PropertyValue::EmptyList,
            _ => unreachable!(),
        }
    }
    fn values(&self, last: u32) -> Vec<PropertyValue> {
        self.list(last).into_iter().map(|v| self.value(v)).collect()
    }
    fn test(&self, id: u32) -> PropertyTest {
        let v = self.row(id)[0];
        match self.tag(id) {
            0 => PropertyTest::Equal(self.value(v)),
            1 => PropertyTest::Old,
            2 => PropertyTest::Add(self.signed(v)),
            3 => PropertyTest::Subtract(self.signed(v)),
            4 => PropertyTest::NotOld,
            5 => PropertyTest::In(self.values(v)),
            6 => PropertyTest::AtLeast(self.signed(v)),
            7 => PropertyTest::AtMost(self.signed(v)),
            8 => PropertyTest::Whole,
            9 => PropertyTest::Stays(self.value(v)),
            _ => unreachable!(),
        }
    }
    fn clause(&self, id: u32) -> RequiresClause {
        let v = self.row(id);
        RequiresClause {
            expr: self.expression(v[0]),
            span: self.span(v[1]),
        }
    }
}

impl Parser<'_> {
    pub(super) fn requires_clause(&mut self) -> R<RequiresClause> {
        let d = Rows::parse(self, 75, self.peek().span)?;
        Ok(d.clause(d.root))
    }
    pub(super) fn action_body(&mut self, action: Span) -> R<(Vec<RequiresClause>, Vec<Stmt>)> {
        let d = Rows::parse(self, 49, action)?;
        let x = d.row(d.root);
        Ok((
            d.list(x[0]).into_iter().map(|id| d.clause(id)).collect(),
            d.list(x[1])
                .into_iter()
                .map(|id| d.stmts[d.row(id)[0] as usize].clone())
                .collect(),
        ))
    }
    pub(super) fn property_decl(&mut self) -> R<PropertyDecl> {
        let d = Rows::parse(self, 71, self.peek().span)?;
        let x = d.row(d.root);
        let kind = match d.tag(x[1]) {
            0 => PropertyKind::Always,
            1 => PropertyKind::After(d.word(d.row(x[1])[0])),
            2 => PropertyKind::Clock,
            3 => PropertyKind::NeverRefuses,
            _ => unreachable!(),
        };
        let lines = d
            .list(x[3])
            .into_iter()
            .map(|id| {
                let line = d.row(id);
                let f = d.row(line[1]);
                let form = match d.tag(line[1]) {
                    0 => PropertyForm::Hold {
                        name: d.word(f[0]),
                        test: d.test(f[1]),
                    },
                    1 => PropertyForm::Expr(d.expression(f[0])),
                    2 => PropertyForm::OnlyWrites(d.list(f[0]).into_iter().map(|v| d.word(d.row(v)[0])).collect()),
                    3 => PropertyForm::Command {
                        name: d.word(f[0]),
                        args: d.values(f[1]),
                    },
                    _ => unreachable!(),
                };
                PropertyLine {
                    span: d.span(line[0]),
                    form,
                }
            })
            .collect();
        Ok(PropertyDecl {
            span: d.span(x[0]),
            kind,
            name: d.word(x[2]),
            lines,
        })
    }
    pub(super) fn tool(&mut self, c: &mut Component) -> R<()> {
        use crate::tool::{Consequence, Tool};
        let d = Rows::parse(self, 165, self.peek().span)?;
        let x = d.row(d.root);
        for i in d.list(x[11]) {
            let b = d.row(i);
            let name = d.word(b[0]);
            let clause = d.word(b[3]);
            let size = count(name.len() + clause.len() + 6, self.peek().span)?;
            let mut s = vec![0; size as usize];
            let size = syntax_ffi::cs_tool_derive(name.as_bytes(), clause.as_bytes(), &mut s).unwrap();
            c.derives.push(Binding {
                name: String::from_utf8(s[..size as usize].to_vec()).unwrap(),
                expr: d.expression(b[1]),
                span: d.span(b[2]),
            });
        }
        c.tools.push(Tool {
            name: d.word(x[0]),
            consequence: [Consequence::Reads, Consequence::Writes, Consequence::Destroys][x[1] as usize],
            additive: x[2] != 0,
            idempotent: x[3] != 0,
            closed: x[4] != 0,
            description: d.word(x[5]),
            action: (d.word(x[6]), d.span(x[6])),
            returns: d.optional(x[7]),
            fails: d.optional(x[8]),
            available: d.optional(x[9]),
            span: d.span(x[10]),
        });
        Ok(())
    }
    pub(super) fn sequence(&mut self) -> R<crate::Sequence> {
        let d = Rows::parse(self, 156, self.peek().span)?;
        let x = d.row(d.root);
        Ok(crate::Sequence {
            name: d.word(x[0]),
            gate: d.optional(x[1]),
            key: d.optional(x[2]),
            tracks: d.expression(x[3]),
            options: d.options(x[4]),
            ended: (x[5] != NONE).then(|| d.pair(x[5])),
            span: d.span(x[6]),
        })
    }
    pub(super) fn task(&mut self) -> R<Task> {
        let d = Rows::parse(self, 52, self.peek().span)?;
        let x = d.row(d.root);
        let t = d.row(x[4]);
        let ms = d.optional(t[0]).unwrap_or_else(|| Expr::Number(0., d.span(t[3])));
        Ok(Task {
            name: d.word(x[0]),
            kind: [TaskKind::Every, TaskKind::After, TaskKind::Frame, TaskKind::Change][x[1] as usize],
            gate: d.optional(x[2]),
            key: d.optional(x[3]),
            timer: (ms, d.word(t[1]), d.span(t[2])),
            options: d.options(x[5]),
            span: d.span(x[6]),
        })
    }
    pub(super) fn resource(&mut self) -> R<ResourceDecl> {
        let d = Rows::parse(self, 42, self.peek().span)?;
        let x = d.row(d.root);
        let mut args = d.args[x[2] as usize].clone();
        let identity = (x[3] != NONE).then_some(args.len());
        args.extend(d.list(x[3]).iter().map(|&id| d.expression(d.row(id)[0])));
        let placeholder = (x[5] != NONE).then(|| {
            let v = d.row(x[5]);
            Placeholder {
                source: d.word(v[0]),
                args: d.args[v[1] as usize].clone(),
                span: d.span(v[2]),
            }
        });
        let each = (x[6] != NONE).then(|| {
            let v = d.row(x[6]);
            ResourceEach {
                item: d.word(v[0]),
                list: d.expression(v[1]),
                key: d.optional(v[2]),
                span: d.span(v[3]),
            }
        });
        let pages = (x[7] != NONE).then(|| {
            let v = d.row(x[7]);
            ResourcePages {
                cursor: d.word(v[0]),
                cursor_ty: d.ty(v[1]),
                page: d.word(v[2]),
                params: [v[2], v[4]]
                    .into_iter()
                    .filter(|i| *i != NONE)
                    .map(|i| d.span(i))
                    .collect(),
                prev: (v[4] != NONE).then(|| d.word(v[4])),
                next: d.expression(v[5]),
                max_pages: v[6],
                span: d.span(v[7]),
            }
        });
        Ok(ResourceDecl {
            name: d.word(x[0]),
            source: d.targets[x[1] as usize].clone(),
            args,
            identity,
            shape: d.ty(x[4]),
            placeholder,
            each,
            pages,
            transient: x[8] != 0,
            keep: x[9] != 0,
            gate: d.optional(x[10]),
            span: d.span(x[11]),
        })
    }
}
impl Rows {
    fn prior(p: &Parser) -> R<(Self, Vec<u32>)> {
        let mut d = Self::new(p, 0)?;
        count(p.tokens.len() * 11, p.peek().span)?;
        let mut t = vec![];
        let mut text = String::new();
        for token in &p.tokens {
            let (kind, word) = match &token.kind {
                TokenKind::Ident(s) => (0, s.as_str()),
                TokenKind::Punct(s) => (5, *s),
                TokenKind::Newline => (6, ""),
                TokenKind::Indent => (7, ""),
                TokenKind::Dedent => (8, ""),
                TokenKind::Eof => (9, ""),
                _ => (3, ""),
            };
            let at = token.span;
            let lo = text.len();
            text.push_str(word);
            t.extend([
                kind,
                at.line,
                at.col,
                at.end_col,
                at.source_id,
                NONE,
                count(lo, at)?,
                count(text.len(), at)?,
                0,
                0,
                0,
            ]);
        }
        d.text = Rc::new(text);
        d.tokens = Rc::new(t);
        d.base = 0;
        let mut prior = vec![];
        for decl in p.names.collections.iter().flat_map(|x| &x.declarations) {
            prior.extend([
                d.token(decl.span) + 1,
                d.token(decl.key_span),
                decl.second_key.as_ref().map_or(NONE, |x| d.token(x.1)),
                decl.served.is_some() as u32,
            ]);
        }
        Ok((d, prior))
    }
}
impl Parser<'_> {
    pub(super) fn at_write(&self) -> bool {
        Rows::new(self, 3)
            .and_then(|mut d| d.lookup(300, &[], self.peek().span))
            .is_ok_and(|v| v == 1)
    }
    pub(super) fn implicit_collection_key(&mut self, list: &Expr, item: &str, span: Span) -> Option<Expr> {
        let (mut d, prior) = Rows::prior(self).ok()?;
        let at = list.span();
        let receiver = if matches!(list, Expr::Ident(..)) {
            d.token(at)
        } else {
            NONE
        };
        let mut args = vec![count(self.pos, span).ok()?, receiver, 0, 0, 0, 0];
        args.extend(prior);
        let r = d.lookup(301, &args, span).ok()?;
        if r == NONE {
            return None;
        }
        self.names.collections.get_or_insert_with(Box::default).reads.push(at);
        let member = |node| {
            Expr::Member(
                Box::new(Expr::Ident(item.into(), span)),
                d.word(d.row(node)[0]),
                at.token(),
            )
        };
        Some(match d.tag(r) {
            0 => member(r),
            1 => Expr::Call(
                COMPOSITE_KEY.into(),
                d.row(r)[..2].iter().map(|&i| member(i)).collect(),
                at.token(),
            ),
            _ => unreachable!(),
        })
    }
    pub(super) fn view_write_error(
        &self,
        error: SyntaxError,
        element: Option<(&str, Span)>,
        start: usize,
        first: bool,
    ) -> SyntaxError {
        let Ok((mut d, prior)) = Rows::prior(self) else {
            return capacity(error.span);
        };
        let (name, span) = element.unwrap_or(("", error.span));
        let Ok(offset) = count(d.text.len(), span) else {
            return capacity(span);
        };
        Rc::make_mut(&mut d.text).push_str(name);
        let Ok(mid) = count(d.text.len(), span) else {
            return capacity(span);
        };
        Rc::make_mut(&mut d.text).push_str(error.id);
        let (Ok(pos), Ok(start)) = (count(self.pos, span), count(start, span)) else {
            return capacity(span);
        };
        let mut args = vec![pos, start, first as u32, offset, mid, 0];
        args.extend(prior);
        d.lookup(302, &args, span).err().unwrap_or(error)
    }
    pub(super) fn collection_write(&mut self, action: Span) -> R<Stmt> {
        let d = Rows::parse(self, 70, action)?;
        let x = d.row(d.root);
        let span = d.span(x[0]);
        self.names.collections.get_or_insert_with(Box::default).writes.insert(
            span,
            CollectionWrite {
                action,
                target: d.word(x[1]),
                target_span: d.span(x[2]),
                op: [
                    CollectionOp::Add,
                    CollectionOp::Put,
                    CollectionOp::Set,
                    CollectionOp::Remove,
                ][x[3] as usize],
                op_span: d.span(x[4]),
                result: (x[5] != NONE).then(|| (d.word(x[5]), d.span(x[5]))),
            },
        );
        Ok(Stmt::Command {
            name: d.text[x[7] as usize..x[8] as usize].into(),
            args: d.args[x[6] as usize].clone(),
            span,
        })
    }
    pub(super) fn collection(&mut self, directions: &[(Option<&str>, bool)]) -> R<()> {
        let mut dirs = String::new();
        for &(name, desc) in directions {
            dirs.push_str(name.unwrap_or_default());
            dirs.push(char::from(desc as u8));
        }
        let d = Rows::run(self, 68, self.peek().span, &dirs)?;
        let x = d.row(d.root);
        let span = d.span(x[10]);
        let served = (x[12] != NONE).then(|| {
            let s = d.row(x[12]);
            ServedFrom {
                source: d.word(s[0]),
                span: d.span(s[1]),
                arguments: d.args[s[2] as usize].clone(),
            }
        });
        let field_paths = d
            .list(x[15])
            .into_iter()
            .map(|id| {
                let f = d.row(id);
                CollectionFieldPath {
                    field: d.word(f[0]),
                    field_span: d.span(f[1]),
                    pointer: d.word(f[2]),
                    pointer_span: d.span(f[3]),
                }
            })
            .collect();
        let decl = CollectionDecl {
            name: d.word(x[0]),
            shape: d.word(x[1]),
            shape_span: d.span(x[2]),
            key: d.word(x[3]),
            key_kw_span: d.span(x[4]),
            second_key: (x[5] != NONE).then(|| (d.word(x[5]), d.span(x[5]))),
            order: if x[6] == NONE { String::new() } else { d.word(x[6]) },
            descending: x[7] != 0,
            order_served: x[8] != 0,
            order_span: d.span(x[9]),
            span,
            origin_span: d.span(x[11]),
            served,
            partition: (x[13] != NONE).then(|| CollectionPartition { span: d.span(x[13]) }),
            key_span: d.span(x[14]),
            field_paths,
        };
        self.names
            .collections
            .get_or_insert_with(Box::default)
            .declarations
            .push(decl);
        Ok(())
    }
}
impl Rows {
    fn attr_child(&mut self, p: &mut Parser, data: &mut Vec<u32>) -> R<usize> {
        let mut positional = vec![];
        let mut attrs = vec![];
        let parse = |q: &mut Parser| q.attr_line(&mut positional, &mut attrs, self.a[5] != 0, None);
        if self.a[10] != NONE {
            p.discarding(parse)?
        } else {
            let mut parse = parse;
            parse(p)?
        }
        data.push(count(attrs.len(), p.peek().span)?);
        for a in attrs {
            let (n, bits) = match &a.value {
                Expr::Number(n, _) => (1, n.to_bits()),
                _ => (0, 0),
            };
            data.extend([
                self.token(a.span),
                count(self.attrs.len(), a.span)?,
                n,
                bits as u32,
                (bits >> 32) as u32,
            ]);
            self.attrs.push(a);
        }
        data.push(count(positional.len(), p.peek().span)?);
        for e in positional {
            data.extend([self.token(e.span()), matches!(e, Expr::Ident(..)) as u32]);
        }
        Ok(0)
    }
    fn fields(&self, last: u32) -> Vec<Attr> {
        self.list(last)
            .into_iter()
            .map(|id| self.attrs[self.row(id)[1] as usize].clone())
            .collect()
    }
    fn bytes(&self, lo: u32, hi: u32) -> String {
        String::from_utf8(self.a[lo as usize..hi as usize].iter().map(|&i| i as u8).collect()).unwrap()
    }
    fn kind(&self, id: u32, name: impl FnOnce() -> String) -> RouteParamKindAst {
        use RouteParamKindAst::*;
        match self.tag(id) {
            0 => Text,
            1 => SafeUint,
            2 => SafeInt,
            3 => Bool,
            4 => Enum(name()),
            _ => unreachable!(),
        }
    }
    fn pattern(&self, id: u32) -> (String, Vec<RoutePathParamDecl>) {
        if id == NONE {
            return Default::default();
        }
        let v = self.row(id);
        (
            self.bytes(v[0], v[1]),
            self.list(v[2])
                .into_iter()
                .map(|j| {
                    let x = self.row(j);
                    RoutePathParamDecl {
                        name: self.text[x[0] as usize..x[1] as usize].into(),
                        kind: self.kind(j, || self.text[x[2] as usize..x[3] as usize].into()),
                        span: self.span(x[4]),
                    }
                })
                .collect(),
        )
    }
    fn route(&self, id: u32) -> RouteDecl {
        let x = self.row(id);
        let (pattern, path_params) = self.pattern(x[1]);
        let query_params = self
            .list(x[9])
            .into_iter()
            .map(|j| {
                let q = self.row(j);
                let default_value = (q[2] != NONE).then(|| {
                    let b = self.row(q[2]);
                    if b[1] == NONE {
                        self.word(b[0])
                    } else {
                        self.bytes(b[0], b[1])
                    }
                });
                RouteQueryParamDecl {
                    name: self.word(q[0]),
                    kind: self.kind(j, || self.word(q[1])),
                    default_value,
                    identity: q[3] != 0,
                    span: self.span(q[4]),
                }
            })
            .collect();
        let guard = (x[10] != NONE).then(|| {
            let g = self.row(x[10]);
            RouteGuardDecl {
                condition: self.expression(g[0]),
                redirect_to: self.word(g[1]),
                span: self.span(g[2]),
            }
        });
        RouteDecl {
            name: self.word(x[0]),
            pattern,
            parent: (x[2] != NONE).then_some(x[2] as usize),
            tab: x[3] != 0,
            notfound: x[4] != 0,
            split: x[5] != 0,
            presentation: (x[6] != NONE).then(|| {
                if x[8] == 1 {
                    "modal-on-compact".into()
                } else {
                    self.word(x[6])
                }
            }),
            component: (x[7] != NONE).then(|| self.word(x[7])),
            path_params,
            query_params,
            guard,
            fields: self.fields(x[11]),
            span: self.span(x[12]),
        }
    }
}
impl Parser<'_> {
    pub(super) fn routes_decl(&mut self) -> R<RoutesDecl> {
        let d = Rows::parse(self, 105, self.peek().span)?;
        let x = d.row(d.root);
        let redirects = d
            .list(x[3])
            .into_iter()
            .map(|j| {
                let r = d.row(j);
                let (from_pattern, typed_params) = d.pattern(r[0]);
                RouteRedirectDecl {
                    from_pattern,
                    typed_params,
                    to_route: d.word(r[2]),
                    status: r[3],
                    span: d.span(r[4]),
                }
            })
            .collect();
        Ok(RoutesDecl {
            slot: d.word(x[0]),
            fields: d.fields(x[1]),
            rows: d.list(x[2]).into_iter().map(|i| d.route(i)).collect(),
            redirects,
            span: d.span(x[4]),
        })
    }
}

impl Rows {
    fn lookup(&mut self, op: u32, replies: &[u32], span: Span) -> R<u32> {
        let size = count(128 + self.text.len(), span)?;
        let mut dst = vec![0; size as usize];
        let r = syntax_ffi::cs_decl_parse(op, &self.tokens, self.text.as_bytes(), replies, &mut self.a, &mut dst)
            .map_err(|_| capacity(span))?;
        // RECORD_LOOKUP
        if r.status == 0 {
            return Ok(r.value);
        }
        let raw = std::str::from_utf8(&dst[..self.a[3] as usize]).unwrap();
        let Some((id, message)) = raw.split_once('|') else {
            return Err(SyntaxError {
                id: "syntax-declaration-input",
                message: format!("invalid lookup frame ({})", r.status),
                span,
            });
        };
        Err(SyntaxError {
            id: static_id(id),
            message: message.into(),
            span,
        })
    }
}
