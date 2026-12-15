use super::store::{Doc, NONE};
use crate::CompileError;
use contract_syntax::{TypeExpr as T, *};

impl Doc {
    pub fn run(mut self, op: u32, root: u32) -> (Self, u32, u32) {
        let mut size =
            (self.rows.len() + self.cells.len() + self.edges.len() + self.bytes.len()).max(128);
        loop {
            let mut r = [NONE; 4];
            let mut out = Doc {
                bytes: vec![0; size],
                rows: vec![0; size],
                edges: vec![0; size],
                cells: vec![0; size],
                ..Doc::default()
            };
            let status = match op {
                0 => cli_k::cli_desugar(
                    root,
                    &self.bytes,
                    &self.edges,
                    &self.rows,
                    &self.cells,
                    &mut out.bytes,
                    &mut out.edges,
                    &mut out.rows,
                    &mut out.cells,
                    &mut r,
                ),
                1 => cli_k::cli_bind(
                    root,
                    &self.bytes,
                    &self.edges,
                    &self.rows,
                    &self.cells,
                    &mut out.bytes,
                    &mut out.edges,
                    &mut out.rows,
                    &mut out.cells,
                    &mut r,
                ),
                _ => cli_k::cli_module_query(
                    op,
                    root,
                    &self.bytes,
                    &self.edges,
                    &self.rows,
                    &self.cells,
                    &mut out.bytes,
                    &mut out.edges,
                    &mut out.rows,
                    &mut out.cells,
                    &mut r,
                ),
            }
            .expect("module pass trapped");
            assert_eq!(r[0], status);
            if status == 2 {
                size = size.checked_mul(2).unwrap();
                continue;
            }
            assert!(status <= 1, "invalid module projection {r:?}");
            assert_eq!(r[2] as usize, self.rows.len() / 4);
            assert_eq!(r[3], 0);
            out.original = std::mem::take(&mut self.original);
            out.spans = std::mem::take(&mut self.spans);
            return (out, r[1], status);
        }
    }
    fn header(&self, id: u32) -> &[u32] {
        let p = id as usize * 4;
        &self.rows[p..p + 4]
    }
    fn range(&self, id: u32) -> std::ops::Range<usize> {
        let h = self.header(id);
        h[2] as usize..(h[2] + h[3]) as usize
    }
    pub fn get(&self, id: u32, i: usize) -> u32 {
        self.cells[self.range(id)][i] as u32
    }
    pub fn items(&self, id: u32) -> &[u32] {
        &self.edges[self.range(id)]
    }
    pub fn string(&self, id: u32) -> String {
        String::from_utf8(self.bytes[self.range(id)].to_vec()).unwrap()
    }
    #[allow(dead_code)]
    pub fn schema_value(&self, id: u32) -> serde_json::Value {
        use serde_json::Value;
        let h = self.header(id);
        match (h[0], h[1]) {
            (0, 0) => Value::String(self.string(id)),
            (0, 2) => Value::Array(
                self.items(id)
                    .iter()
                    .map(|&x| self.schema_value(x))
                    .collect(),
            ),
            (0, 3) => Value::Object(
                (0..h[3] as usize)
                    .map(|i| {
                        let pair = self.get(id, i);
                        (
                            self.string(self.get(pair, 0)),
                            self.schema_value(self.get(pair, 1)),
                        )
                    })
                    .collect(),
            ),
            (0, 4) => Value::from(self.cells[self.range(id)][0]),
            _ => panic!("unexpected schema row {h:?}"),
        }
    }
    fn site(&self, id: u32) -> Span {
        self.spans[&id]
    }
    fn type_at(&self, id: u32) -> T {
        let f = |i| self.get(id, i);
        let s = self.site(f(self.header(id)[3] as usize - 1));
        match self.header(id)[1] {
            0 => T::Enum(
                self.items(f(0)).iter().map(|&x| self.string(x)).collect(),
                s,
            ),
            1 => T::Id(
                self.string(f(0)),
                if f(1) == 0 {
                    IdCarrier::String
                } else {
                    IdCarrier::Number
                },
                s,
            ),
            2 => T::Named(self.string(f(0)), s),
            3 => T::Option(Box::new(self.type_at(f(0))), s),
            4 => T::List(Box::new(self.type_at(f(0))), s),
            5 => T::BoundedList(Box::new(self.type_at(f(0))), f(1).try_into().unwrap(), s),
            6 => T::Action(
                (f(0) != NONE).then(|| self.items(f(0)).iter().map(|&x| self.type_at(x)).collect()),
                s,
            ),
            7 => T::Infer(s),
            _ => unreachable!(),
        }
    }
    pub fn shape_at(&self, id: u32) -> ShapeDecl {
        ShapeDecl {
            name: self.string(self.get(id, 0)),
            fields: self
                .items(self.get(id, 1))
                .iter()
                .map(|&f| Field {
                    name: self.string(self.get(f, 0)),
                    ty: self.type_at(self.get(f, 1)),
                    span: self.site(self.get(f, 2)),
                })
                .collect(),
            span: self.site(self.get(id, 2)),
        }
    }
    fn exprs(&self, id: u32) -> Vec<Expr> {
        self.items(id).iter().map(|&x| self.expr_at(x)).collect()
    }
    fn expr_at(&self, id: u32) -> Expr {
        let f = |i| self.get(id, i);
        let s = self.site(f(self.header(id)[3] as usize - 1));
        let old = self.original.get(&id);
        match self.header(id)[1] {
            1 => Expr::Str(
                self.string(f(0)),
                match old {
                    Some(Expr::Str(_, s)) => *s,
                    _ => s,
                },
            ),
            4 if old.is_none() => Expr::None(s),
            5 => Expr::List(
                self.exprs(f(0)),
                match old {
                    Some(Expr::List(_, s)) => *s,
                    _ => s,
                },
            ),
            6 => Expr::Some(
                Box::new(self.expr_at(f(0))),
                match old {
                    Some(Expr::Some(_, s)) => *s,
                    _ => s,
                },
            ),
            10 => Expr::Call(
                self.string(f(0)),
                self.exprs(f(1)),
                match old {
                    Some(Expr::Call(_, _, s)) => *s,
                    _ => s,
                },
            ),
            11 => Expr::NamedArg(
                self.string(f(0)),
                Box::new(self.expr_at(f(1))),
                match old {
                    Some(Expr::NamedArg(_, _, s)) => *s,
                    _ => s,
                },
            ),
            _ => old.unwrap().clone(),
        }
    }
    fn write_stmts(&self, id: u32, body: &mut [Stmt]) {
        for (stmt, &x) in body.iter_mut().zip(self.items(id)) {
            match stmt {
                Stmt::Command { args, .. } => *args = self.exprs(self.get(x, 1)),
                Stmt::Send { args, .. } => *args = self.exprs(self.get(x, 2)),
                Stmt::If {
                    then, otherwise, ..
                } => {
                    self.write_stmts(self.get(x, 1), then);
                    self.write_stmts(self.get(x, 2), otherwise);
                }
                Stmt::Match { some, none, .. } => {
                    self.write_stmts(self.get(self.get(x, 1), 1), &mut some.1);
                    self.write_stmts(self.get(x, 2), none);
                }
                Stmt::MatchArms { arms, .. } => {
                    for (a, &r) in arms.iter_mut().zip(self.items(self.get(x, 2))) {
                        self.write_stmts(self.get(r, 1), &mut a.body);
                    }
                }
                Stmt::Call { body, .. } => self.write_stmts(self.get(x, 2), body),
                _ => {}
            }
        }
    }
    fn write_nodes(&self, id: u32, view: &mut [Node]) {
        for (node, &x) in view.iter_mut().zip(self.items(id)) {
            let f = |i| self.get(x, i);
            match node {
                Node::Element {
                    attrs, children, ..
                } => {
                    *attrs = self
                        .items(f(2))
                        .iter()
                        .map(|&a| Attr {
                            name: self.string(self.get(a, 0)),
                            value: self.expr_at(self.get(a, 1)),
                            span: self.site(self.get(a, 2)),
                            written: self.get(a, 3) != 0,
                        })
                        .collect();
                    self.write_nodes(f(3), children);
                }
                Node::When {
                    then, otherwise, ..
                } => {
                    self.write_nodes(f(2), then);
                    self.write_nodes(f(3), otherwise);
                }
                Node::Match { some, none, .. } => {
                    self.write_nodes(self.get(f(2), 1), &mut some.1);
                    self.write_nodes(f(3), none);
                }
                Node::MatchArms { arms, .. } => {
                    for (a, &r) in arms.iter_mut().zip(self.items(f(3))) {
                        self.write_nodes(self.get(r, 1), &mut a.body);
                    }
                }
                Node::Each { body, .. } => self.write_nodes(f(5), body),
                Node::Use { children: body, .. } | Node::Let { body, .. } => {
                    self.write_nodes(f(2), body)
                }
                Node::WithStyle { body, .. } => self.write_nodes(f(1), body),
                Node::Section { body, .. } => self.write_nodes(f(3), body),
                _ => {}
            }
        }
    }
    pub fn write_file(&self, id: u32, file: &mut File) {
        let rows = |i| self.items(self.get(id, i));
        file.shapes = rows(5).iter().map(|&x| self.shape_at(x)).collect();
        for (m, &x) in file.modules.iter_mut().zip(rows(22)) {
            m.substitute = self.string(self.get(x, 19));
            let h = self.get(x, 12);
            m.handler = (h != NONE).then(|| self.string(h));
        }
        for (c, &x) in file.components.iter_mut().zip(rows(26)) {
            for (r, &y) in c.resources.iter_mut().zip(self.items(self.get(x, 8))) {
                r.args = self.exprs(self.get(y, 2));
            }
            for (a, &y) in c.actions.iter_mut().zip(self.items(self.get(x, 10))) {
                for (p, &z) in a.params.iter_mut().zip(self.items(self.get(y, 1))) {
                    let ty = self.get(z, 1);
                    p.ty = (ty != NONE).then(|| self.type_at(ty));
                }
                self.write_stmts(self.get(y, 3), &mut a.body);
            }
            self.write_nodes(self.get(x, 16), &mut c.view);
        }
    }
    pub fn errors(&self, id: u32) -> Vec<CompileError> {
        self.items(id)
            .iter()
            .map(|&e| {
                assert_eq!(self.string(self.get(e, 0)), "use");
                assert_eq!(self.get(e, 4), NONE);
                assert!(self.items(self.get(e, 5)).is_empty());
                CompileError {
                    pass: "use",
                    id: self.string(self.get(e, 1)),
                    message: self.string(self.get(e, 2)),
                    span: self.site(self.get(e, 3)),
                    file: None,
                    related: Box::new([]),
                }
            })
            .collect()
    }
}
