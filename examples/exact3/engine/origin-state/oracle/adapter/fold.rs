use super::*;
use exact_core_eval::same;
use exact_plan::Items;

// The unit tests build private structures directly. Marshal each such
// fixture into a fresh owner, preserving row identities and Made links.
impl Vm {
    fn shape(&self, s: Shape) {
        self.set(OS_KEY, self.index(s.key));
        self.set(OS_LIMIT, self.size(s.limit));
        self.set(
            OS_ORDER,
            s.projected.map_or(u32::MAX, |p| self.index(p.0.index)),
        );
        self.set(OS_DESC, s.projected.is_some_and(|p| p.0.descending) as u32);
    }
    fn import(&self, r: &Run) -> u32 {
        let v = self.vec(0, r.rows.iter().map(|x| self.put_value(x)));
        let p = self.call(30, &[v, u32::MAX]);
        match &r.frontier {
            Frontier::Open => {}
            Frontier::Key(k) => {
                let mut fields = vec![Value::Unit; self.get(OS_KEY) as usize];
                fields.push(Value::str(k));
                self.set(p + 3, self.put_value(&Value::record(fields)));
            }
            Frontier::Projected { cutoff, known } => {
                self.set(
                    p + 3,
                    cutoff
                        .as_ref()
                        .map_or(0, |f| self.put_value(&Value::Record(f.clone()))),
                );
                self.set(p + 4, self.size(*known));
            }
        }
        p
    }
    fn export(&self, p: u32) -> Run {
        let cut = self.get(p + 3);
        let frontier = if self.get(OS_ORDER) != u32::MAX {
            Frontier::Projected {
                known: self.get(p + 4) as usize,
                cutoff: (cut != 0).then(|| match self.value(cut) {
                    Value::Record(r) => r,
                    _ => unreachable!(),
                }),
            }
        } else if cut == 0 {
            Frontier::Open
        } else if cut == u32::MAX {
            Frontier::Key("".into())
        } else {
            Frontier::Key(self.string(self.call(40, &[cut])).into())
        };
        Run {
            rows: self.rows(p),
            frontier,
        }
    }
    fn steps(&self, steps: &[Step]) -> u32 {
        self.vec(
            0,
            steps.iter().map(|s| match s {
                Step::Remove(k) => self.call(39, &[4, self.text(k)]),
                Step::Add(row) | Step::Put(row) => {
                    let data = self.put_value(row);
                    self.call(
                        39,
                        &[
                            if matches!(s, Step::Add(_)) { 1 } else { 2 },
                            self.call(40, &[data]),
                            data,
                        ],
                    )
                }
                Step::Set(k, f, m) => {
                    let fields = self.vec(0, f.iter().flat_map(|(i, x)| [*i, self.put_value(x)]));
                    let p = self.call(39, &[3, self.text(k), fields]);
                    if let Some((from, to)) = &*m.0.borrow() {
                        self.set(p + 3, self.put_value(from));
                        self.set(p + 4, self.put_value(to));
                    }
                    p
                }
            }),
        )
    }
    fn caches(&self, v: u32, steps: &[Step]) {
        for (p, s) in self.items(v).zip(steps) {
            if let Step::Set(_, _, m) = s {
                let a = self.get(p + 3);
                if a != 0 {
                    m.0.replace(Some((self.value(a), self.value(self.get(p + 4)))));
                }
            }
        }
    }
}
impl Run {
    fn whole(rows: Vec<Value>) -> Self {
        let v = Vm::new();
        let items = v.vec(0, rows.iter().map(|x| v.put_value(x)));
        v.export(v.call(30, &[items, OS_NONE]))
    }
    fn end(&self) -> Option<&str> {
        let v = Vm::new();
        let cut = v.get(v.import(self) + 3);
        match &self.frontier {
            Frontier::Key(k) if cut != 0 => Some(k.as_ref()),
            _ => None,
        }
    }
    fn shown(&self, limit: usize) -> &[Value] {
        let v = Vm::new();
        if matches!(self.frontier, Frontier::Projected { .. }) {
            v.set(OS_ORDER, 1)
        }
        let p = v.import(self);
        &self.rows[..v.call(32, &[p, v.size(limit)]) as usize]
    }
}
impl Shape {
    fn key_of(self, row: &Value) -> &str {
        let v = Vm::new();
        v.shape(self);
        let key = v.call(40, &[v.put_value(row)]);
        if key == 0 {
            return "";
        }
        match row {
            Value::Record(r) => r[self.key].as_str().unwrap_or_default(),
            _ => "",
        }
    }
    fn base(self, rows: Vec<Value>, asked: usize) -> Run {
        let v = Vm::new();
        v.shape(self);
        let src = v.vec(0, rows.iter().map(|x| v.put_value(x)));
        v.export(v.call(30, &[src, v.size(asked)]))
    }
    fn projected_base(rows: Vec<Value>, asked: usize) -> Run {
        Self {
            key: 0,
            limit: asked,
            projected: Some((
                Order {
                    index: 1,
                    descending: false,
                },
                &ProjectedOrderLinks::PROJECTED,
            )),
        }
        .base(rows, asked)
    }
    fn apply(self, r: &mut Run, s: &[Step]) -> Moved {
        let (next, moved) = self.send(r, [s], false);
        *r = next;
        moved
    }
    fn fold<'a>(self, r: &Run, edits: impl IntoIterator<Item = &'a [Step]>) -> (Run, Moved) {
        self.send(r, edits, true)
    }
    fn send<'a>(
        self,
        r: &Run,
        edits: impl IntoIterator<Item = &'a [Step]>,
        copy: bool,
    ) -> (Run, Moved) {
        let v = Vm::new();
        v.shape(self);
        let p = v.import(r);
        if copy {
            v.set(83, v.call(33, &[p]))
        }
        for edit in edits {
            let steps = v.steps(edit);
            v.call(31, &[p, steps]);
            v.caches(steps, edit);
        }
        let n = |i| v.get(i) as usize;
        (
            v.export(p),
            Moved {
                probes: n(82),
                copied: n(83),
                shifts: n(84),
                entering: n(85),
                changed: n(86),
                leaving: n(87),
            },
        )
    }
}
impl OriginState {
    fn based(&self, head: Head, incoming: &[Value]) -> Run {
        let v = &self.vm;
        v.set(OS_BASE, v.import(&self.base));
        let ids = self
            .admitted
            .iter()
            .map(|e| {
                v.block(&[
                    v.put_op(e.op),
                    v.steps(&e.steps),
                    0,
                    e.posted.map_or(0, |h| v.put_head(h)),
                    e.committed as u32,
                    e.covered as u32,
                ])
            })
            .collect::<Vec<_>>();
        v.set(OS_EDITS, v.vec(0, ids.iter().copied()));
        let rows = v.vec(0, incoming.iter().map(|x| v.put_value(x)));
        let p = v.call(34, &[v.put_head(head), rows]);
        for (id, e) in ids.into_iter().zip(&self.admitted) {
            v.caches(v.get(id + 1), &e.steps)
        }
        v.export(p)
    }
    fn stamp_rows(
        &self,
        points: &mut [Point],
        rows: &[Value],
        field: usize,
        floor: f64,
    ) -> Result<(), &'static str> {
        let v = &self.vm;
        let steps = v.vec(
            0,
            points.iter().map(|p| {
                let (Point::Add(f) | Point::Put(f)) = p else {
                    return v.call(39, &[3, 0, 0]);
                };
                let row = v.vec(
                    4,
                    f.iter().map(|x| match x {
                        Field::Number(n) => v.number(*n),
                        Field::Bool(b) => v.put_value(&Value::Bool(*b)),
                        Field::Text(s) => v.text(s),
                    }),
                );
                v.call(
                    39,
                    &[if matches!(p, Point::Add(_)) { 1 } else { 2 }, 0, row],
                )
            }),
        );
        let r = v.vec(0, rows.iter().map(|x| v.put_value(x)));
        let status = v.wide(
            35,
            &[steps, r, v.size(rows.len()), v.index(field)],
            floor.to_bits(),
        );
        Vm::stamp_status(status);
        for (p, x) in v.items(steps).zip(points) {
            *x = v.point(p)
        }
        if status == 0 {
            Ok(())
        } else {
            Err(message(status))
        }
    }
}
#[path = "fold_tests.rs"]
mod tests;
