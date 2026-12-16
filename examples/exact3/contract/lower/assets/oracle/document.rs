// Project the relevant typed fields using contract-syntax's document wire
// order. K validates references, opens the file and owns the visit index.
use contract_syntax::Span;
pub const NONE: u32 = u32::MAX;

#[derive(Default)]
pub struct Document {
    pub rows: Vec<u32>,
    pub cells: Vec<u64>,
    pub ranges: Vec<u32>,
    pub kinds: Vec<u8>,
    pub edges: Vec<u32>,
    pub text: Vec<u8>,
    sites: Vec<Span>,
}

fn word(n: usize) -> u32 {
    u32::try_from(n).expect("syntax document offset")
}
impl Document {
    pub fn row(&mut self, kind: u32, tag: u32, cells: &[u32]) -> u32 {
        let id = word(self.rows.len() / 4);
        let first = word(self.cells.len());
        self.cells.extend(cells.iter().copied().map(u64::from));
        self.rows.extend([kind, tag, first, word(self.cells.len())]);
        self.sites.push(Span::default());
        id
    }
    pub fn span(&mut self, s: Span) -> u32 {
        // The fifth field is private in contract-syntax. Keep the
        // original Span itself for publication, including its hidden ID.
        let id = self.row(2, 0, &[s.line, s.col, s.end_col, s.source_id, 0]);
        self.sites[id as usize] = s;
        id
    }
    pub fn site(&self, id: u32, source: u32) -> Span {
        let s = self.sites[id as usize];
        assert_eq!(s.source_id, source);
        s
    }
    pub fn bytes(&mut self, s: &str) -> u32 {
        let id = word(self.kinds.len());
        self.kinds.push(0);
        let start = word(self.text.len());
        self.text.extend_from_slice(s.as_bytes());
        self.ranges.extend([start, word(self.text.len())]);
        id
    }
    pub fn list(&mut self, ids: &[u32]) -> u32 {
        let id = word(self.kinds.len());
        self.kinds.push(1);
        let start = word(self.edges.len());
        self.edges.extend_from_slice(ids);
        self.ranges.extend([start, word(self.edges.len())]);
        id
    }
    pub fn file(&mut self, field: usize, declarations: &[u32]) {
        let empty = self.list(&[]);
        let expressions = self.row(17, 0, &[empty]);
        let names = self.row(
            16,
            0,
            &[empty, empty, empty, empty, expressions, NONE, NONE],
        );
        let mut fields = [empty; 29];
        fields[0] = names;
        for i in [1, 15, 16, 27] {
            fields[i] = NONE;
        }
        fields[field] = self.list(declarations);
        self.row(20, 0, &fields);
    }
}

// Iterative postorder conversion. K selects the branch, binding or
// wrapper to visit. Opaque non-family payloads need only a hole and span.
use contract_syntax::{Expr, TemplatePart};
impl Document {
    pub fn expr<'a>(&mut self, expr: &'a Expr, owners: &mut Vec<Option<&'a Expr>>) -> u32 {
        self.expr_page(expr, owners, None, &mut Vec::new())
    }

    pub fn expr_page<'a>(
        &mut self,
        expr: &'a Expr,
        owners: &mut Vec<Option<&'a Expr>>,
        window: Option<usize>,
        deferred: &mut Vec<u8>,
    ) -> u32 {
        let mut budget = 64;
        let spelling = |s: &'a str| &s[..s.floor_char_boundary(window.unwrap_or(s.len()))];
        let mut todo = vec![(expr, false)];
        let mut values = vec![];
        while let Some((x, done)) = todo.pop() {
            if !done {
                if window.is_some() {
                    if budget == 0 || matches!(x, Expr::Template(..)) {
                        let span = self.span(x.span());
                        let id = self.row(58, 19, &[span]);
                        owners.resize(id as usize + 1, None);
                        owners[id as usize] = Some(x);
                        deferred.resize(id as usize + 1, 0);
                        deferred[id as usize] = u8::from(budget == 0);
                        values.push(id);
                        continue;
                    }
                    budget -= 1;
                }
                todo.push((x, true));
                match x {
                    Expr::Ternary(cond, a, b, _) => {
                        todo.extend([(&**b, false), (&**a, false), (&**cond, false)])
                    }
                    Expr::Match {
                        subject,
                        some,
                        none,
                        ..
                    } => todo.extend([(&**none, false), (&**some, false), (&**subject, false)]),
                    Expr::Let { value, body, .. } => {
                        todo.extend([(&**body, false), (&**value, false)])
                    }
                    Expr::Typed(inner, ..) => todo.push((inner, false)),
                    Expr::Template(parts, _) => {
                        for p in parts.iter().rev() {
                            if let TemplatePart::Expr(inner) = p {
                                todo.push((inner, false));
                            }
                        }
                    }
                    _ => {}
                }
                continue;
            }
            let span = self.span(x.span());
            let id = match x {
                Expr::Str(t, _) | Expr::Ident(t, _) => {
                    let value = self.bytes(spelling(t));
                    self.row(
                        58,
                        if matches!(x, Expr::Str(..)) { 1 } else { 7 },
                        &[value, span],
                    )
                }
                Expr::Ternary(..) | Expr::Match { .. } => {
                    let right = values.pop().unwrap();
                    let left = values.pop().unwrap();
                    let cond = values.pop().unwrap();
                    if let Expr::Match { var, .. } = x {
                        let name = self.bytes(spelling(var));
                        self.row(58, 15, &[cond, name, left, right, span])
                    } else {
                        self.row(58, 14, &[cond, left, right, span])
                    }
                }
                Expr::Let { name, .. } => {
                    let name = self.bytes(spelling(name));
                    let body = values.pop().unwrap();
                    let value = values.pop().unwrap();
                    self.row(58, 22, &[name, value, body, span])
                }
                Expr::Typed(..) => {
                    let ty = self.row(38, 7, &[span]);
                    self.row(58, 23, &[values.pop().unwrap(), ty, span])
                }
                Expr::Template(parts, _) => {
                    let mut ids = Vec::new();
                    for p in parts.iter().rev() {
                        ids.push(match p {
                            TemplatePart::Text(t) => {
                                let text = self.bytes(t);
                                self.row(59, 0, &[text])
                            }
                            TemplatePart::Expr(_) => self.row(59, 1, &[values.pop().unwrap()]),
                        });
                    }
                    ids.reverse();
                    let list = self.list(&ids);
                    self.row(58, 2, &[list, span])
                }
                _ => self.row(58, 19, &[span]),
            };
            owners.resize(id as usize + 1, None);
            owners[id as usize] = Some(x);
            values.push(id);
        }
        if window.is_some() {
            deferred.resize(owners.len(), 0);
        }
        values.pop().unwrap()
    }
    pub fn function(&mut self, body: u32) {
        let name = self.bytes("");
        let params = self.list(&[]);
        let site = self.span(Span::default());
        let ret = self.row(38, 7, &[site]);
        let root = self.row(24, 0, &[name, params, ret, body, site]);
        self.file(20, &[root]);
    }
}

impl Document {
    // The longest descriptor or attribute test is 23 bytes. Cutting at
    // the previous scalar boundary still leaves at least 29 bytes.
    pub fn attributes(&mut self, page: &[contract_syntax::Attr], profile: Option<(&str, Span)>) {
        fn prefix(s: &str) -> &str {
            &s[..s.floor_char_boundary(32)]
        }
        let mut ids = Vec::new();
        for a in page {
            let name = self.bytes(prefix(&a.name));
            let location = self.span(a.value.span());
            let value = if let Expr::Str(ref s, _) = a.value {
                let t = self.bytes(prefix(s));
                self.row(58, 1, &[t, location])
            } else {
                self.row(58, 19, &[location])
            };
            let span = self.span(a.span);
            ids.push(self.row(55, 0, &[name, value, span, u32::from(a.written)]));
        }
        let attrs = self.list(&ids);
        if let Some((key, span)) = profile {
            let name = self.bytes(prefix(key));
            let site = self.span(span);
            let owner = self.row(107, 0, &[name, attrs, site]);
            self.file(14, &[owner]);
        } else {
            let name = self.bytes("");
            let empty = self.list(&[]);
            let site = self.span(Span::default());
            let owner = self.row(29, 0, &[name, NONE, empty, attrs, empty, site]);
            self.file(7, &[owner]);
        }
    }
}
