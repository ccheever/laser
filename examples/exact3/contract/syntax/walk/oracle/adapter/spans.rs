use std::num::NonZeroU32;
use walk_ffi as k;

pub trait VisitSpans {
    fn visit_spans(&mut self, visit: &mut impl FnMut(&mut Span));
}

impl Wire for Span {
    fn pack(&self, d: &mut Store) -> u32 {
        d.row(
            2,
            0,
            &[
                self.line,
                self.col,
                self.end_col,
                self.source_id,
                self.expression.map_or(0, NonZeroU32::get),
            ],
        )
    }
    fn apply(&mut self, d: &Store, id: u32) {
        *self = d.get(id)
    }
}
impl Store {
    fn get(&self, id: u32) -> Span {
        let x = k::cs_span_request(id, &self.rows, &self.cells).unwrap();
        Span {
            line: x.line,
            col: x.col,
            end_col: x.end_col,
            source_id: x.source_id,
            expression: NonZeroU32::new(x.expression),
        }
    }
    fn run(&mut self, root: u32, visit: &mut impl FnMut(&mut Span)) {
        let size = self.rows.len() / 4 + 1;
        let mut requests = vec![0; size];
        let mut maps = vec![0; self.ranges.len() / 2 + 1];
        // One scratch word per entry of the longest map K may rebuild.
        let longest = (0..self.ranges.len() / 2)
            .map(|i| (self.ranges[2 * i + 1] - self.ranges[2 * i]) as usize)
            .max()
            .unwrap_or(0);
        wire_append(0, longest);
        let n = k::cs_visit_spans(
            root,
            &self.rows,
            &self.cells,
            &self.ranges,
            &self.edges,
            &mut vec![0; size],
            &mut requests,
            &mut maps,
        )
        .unwrap();
        assert_ne!(n, NIL);
        requests.truncate(n as usize);
        let words = n as usize * 5;
        wire_append(0, words);
        let mut replies = Vec::with_capacity(words);
        for &id in &requests {
            let mut s = self.get(id);
            visit(&mut s);
            replies.extend([
                s.line,
                s.col,
                s.end_col,
                s.source_id,
                s.expression.map_or(0, NonZeroU32::get),
            ]);
        }
        assert!(
            k::cs_spans_commit(
                &self.rows,
                &requests,
                &replies,
                &maps,
                &mut self.cells,
                &mut self.ranges,
                &mut self.edges,
                &mut vec![0; longest]
            )
            .unwrap()
        );
    }
}
fn run<T: Wire>(v: &mut T, visit: &mut impl FnMut(&mut Span)) {
    let mut d = Store::default();
    let id = v.pack(&mut d);
    d.run(id, visit);
    v.apply(&d, id)
}
impl VisitSpans for Span {
    fn visit_spans(&mut self, f: &mut impl FnMut(&mut Span)) {
        run(self, f)
    }
}
impl Step {
    pub fn span(&self) -> Span {
        let mut d = Store::default();
        let id = self.pack(&mut d);
        d.get(k::cs_step_span(id, &d.rows, &d.cells).unwrap())
    }
}
impl Wire for ExpressionRanges {
    fn pack(&self, d: &mut Store) -> u32 {
        let ids = self
            .0
            .iter()
            .enumerate()
            .map(|(i, (&key, value))| {
                let v = value.pack(d);
                let id = d.row(175, 0, &[key, v]);
                d.pairs.insert(id, i);
                id
            })
            .collect();
        let list = d.list(ids);
        d.row(17, 0, &[list])
    }
    fn apply(&mut self, d: &Store, id: u32) {
        let mut old = std::mem::take(&mut self.0)
            .into_values()
            .map(Some)
            .collect::<Vec<_>>();
        for &pair in d.items(d.field(id, 0)) {
            let mut value = old[d.pairs[&pair]].take().unwrap();
            value.apply(d, d.field(pair, 1));
            // K removed equal keys; Rust only stores what K published.
            assert!(
                self.0.insert(d.field(pair, 0), value).is_none(),
                "K published a repeated source ID"
            );
        }
    }
}
impl VisitSpans for ExpressionRanges {
    fn visit_spans(&mut self, f: &mut impl FnMut(&mut Span)) {
        run(self, f)
    }
}

fn requests(len: usize) -> impl Iterator<Item = usize> {
    let mut i = 0;
    std::iter::from_fn(move || {
        let at = k::cs_walk_dispatch(len.try_into().unwrap(), i).unwrap();
        if at == NIL {
            return None;
        }
        i += 1;
        Some(at as usize)
    })
}
impl<T: VisitSpans> VisitSpans for Vec<T> {
    fn visit_spans(&mut self, f: &mut impl FnMut(&mut Span)) {
        for i in requests(self.len()) {
            self[i].visit_spans(f)
        }
    }
}
impl<T: VisitSpans> VisitSpans for Option<T> {
    fn visit_spans(&mut self, f: &mut impl FnMut(&mut Span)) {
        for i in requests(self.is_some() as usize) {
            self.as_mut_slice()[i].visit_spans(f)
        }
    }
}
impl<T: VisitSpans> VisitSpans for Box<T> {
    fn visit_spans(&mut self, f: &mut impl FnMut(&mut Span)) {
        for _ in requests(1) {
            (**self).visit_spans(f)
        }
    }
}
impl<A: VisitSpans, B: VisitSpans> VisitSpans for (A, B) {
    fn visit_spans(&mut self, f: &mut impl FnMut(&mut Span)) {
        for i in requests(2) {
            match i {
                0 => self.0.visit_spans(f),
                1 => self.1.visit_spans(f),
                _ => unreachable!(),
            }
        }
    }
}
impl<A: VisitSpans, B: VisitSpans, C: VisitSpans> VisitSpans for (A, B, C) {
    fn visit_spans(&mut self, f: &mut impl FnMut(&mut Span)) {
        for i in requests(3) {
            match i {
                0 => self.0.visit_spans(f),
                1 => self.1.visit_spans(f),
                2 => self.2.visit_spans(f),
                _ => unreachable!(),
            }
        }
    }
}
impl<K: VisitSpans + Ord, V: VisitSpans> VisitSpans for BTreeMap<K, V> {
    fn visit_spans(&mut self, f: &mut impl FnMut(&mut Span)) {
        let mut pairs = std::mem::take(self).into_iter().collect::<Vec<_>>();
        pairs.visit_spans(f);
        let mut order = vec![0; pairs.len()];
        let mut scratch = vec![0; pairs.len()];
        let mut cursor = k::CsWalkMap::default();
        let mut reply = 0;
        let live = loop {
            let r = k::cs_walk_map_step(&mut cursor, &mut order, &mut scratch, reply).unwrap();
            if r.status == NIL {
                assert_ne!(r.value, NIL, "K refused the map scratch");
                break r.value as usize;
            }
            reply = pairs[r.status as usize].0.cmp(&pairs[r.value as usize].0) as i32;
        };
        order.truncate(live);
        let mut slots = pairs.into_iter().map(Some).collect::<Vec<_>>();
        // K chose the order and the surviving entries. Rust checks that each
        // key is greater than the one before and only appends.
        for i in order {
            let (key, value) = slots[i as usize].take().unwrap();
            if let Some((last, _)) = self.last_key_value() {
                assert!(*last < key, "K published an unsorted map");
            }
            self.insert(key, value);
        }
    }
}
