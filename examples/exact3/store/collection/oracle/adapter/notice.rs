use super::view_index::Index;
use crate::storage::{catalog, spec, RecordLoan};
use col_boundary as k;

fn projected(c: &Collection<'_>, prefix: &[Value], cut: &Cut) -> Option<Vec<u8>> {
    crate::coverage::projection(c, prefix, &[cut], None)
        .ok()
        .map(|s| s.lo)
}
fn starts(order: &[Value], prefix: &[Value]) -> bool {
    let mut input = RecordLoan::default();
    input.values(order);
    input.values(prefix);
    let mut h = vec![0; 64 + input.meta.len() * 4 + input.bytes.len() / 8];
    k::col_notice_position(&input.meta, &input.bytes, &mut h).unwrap()
}
pub(super) fn equal(order: &[Value], prefix: &[Value]) -> bool {
    let mut meta = [0; 32];
    let mut bytes = [0; 1024];
    if let Some((m, b)) = RecordLoan::pair(order, prefix, &mut meta, &mut bytes) {
        return k::col_values_equal(m, b, &mut [0; 320]).unwrap();
    }
    let mut input = RecordLoan::default();
    input.values(order);
    input.values(prefix);
    let mut h = vec![0; 64 + input.meta.len() * 4 + input.bytes.len() / 8];
    k::col_values_equal(&input.meta, &input.bytes, &mut h).unwrap()
}
impl ViewObserver for Lease {
    fn notice(&mut self, schema: &Descriptor<'_>, tickets: &Tickets, input: ViewNotice<'_>) {
        let id = self.selection.0;
        let (kind, target) = match &input {
            ViewNotice::Tickets => (1, 0),
            ViewNotice::Mark(c, _) => (2, *c),
            ViewNotice::Commit(b, _, _) => (3, b.source),
        };
        let words = catalog(schema.collections, schema.sources);
        let mut h = vec![0; 128 + 4 * words.len()];
        let action = k::col_notice(&words, id, kind, target, &mut h).unwrap();
        if action == 0 {
            return;
        }
        let c = &schema.collections[h[5] as usize];
        let mut spans = vec![];
        let batch = match (action, input) {
            (1, _) => return self.edges(c, tickets),
            (2, ViewNotice::Mark(_, s)) => {
                spans.push(s);
                None
            }
            (3, ViewNotice::Commit(b, batch, seq)) => {
                self.head = Some(seq);
                for delta in &b.deltas {
                    let (kind, s) = match &delta.edit {
                        DeltaEdit::Mark(m) => (3, &m.span),
                        DeltaEdit::Replace(p) => (4, &p.ticket.span),
                        _ => continue,
                    };
                    if k::col_notice_span(id, delta.collection, kind).unwrap() {
                        spans.push(s)
                    }
                }
                Some(batch)
            }
            _ => unreachable!(),
        };
        let mut cur = [0; 2];
        let mut overlap;
        let mut action = k::col_notice_walk(
            &mut cur,
            spans.len() as u64,
            false,
            self.h[10] != 0,
            batch.is_some(),
        )
        .unwrap();
        if action == 1 {
            self.edges(c, tickets);
            action = k::col_notice_walk(
                &mut cur,
                spans.len() as u64,
                false,
                self.h[10] != 0,
                batch.is_some(),
            )
            .unwrap();
        }
        let (Some(low), Some(high)) = (
            projected(c, &self.selection_prefix, &self.view.low.cut),
            projected(c, &self.selection_prefix, &self.view.high.cut),
        ) else {
            return;
        };
        loop {
            match action {
                0 => return,
                2 => {
                    let span = spans[cur[1] as usize];
                    overlap = crate::coverage::SpanKeys::new(c, span).is_ok_and(|keys| {
                        k::col_notice_overlap(
                            &keys.prefix,
                            &self.selection.1,
                            &keys.lo,
                            &keys.hi,
                            &low,
                            &high,
                        )
                        .unwrap()
                    });
                }
                3 => return self.invalidate(),
                4 => break,
                _ => unreachable!(),
            }
            action = k::col_notice_walk(
                &mut cur,
                spans.len() as u64,
                overlap,
                self.h[10] != 0,
                batch.is_some(),
            )
            .unwrap();
        }
        let batch = batch.unwrap();
        let tracked = match &self.demand.anchor {
            Anchor::At(at)
                if k::col_notice_track(
                    id,
                    self.demand.collection,
                    equal(&self.demand.prefix, &self.selection_prefix),
                    true,
                )
                .unwrap() =>
            {
                primary_key(c, &at.identity.key).ok()
            }
            _ => None,
        };
        let mut entering = Index::new();
        let mut fields = Index::new();
        let spec = spec(c);
        h.resize(1024 + 4 * spec.len(), 0);
        let mut dst = [0; 1032];
        let mut index = batch.entries();
        let mut points = batch.entries();
        let mut pass = k::col_notice_visit(0, false).unwrap();
        while pass != 0 {
            let pair = match pass {
                1 => index.next(),
                2 => points.next(),
                _ => unreachable!(),
            };
            let action = pass;
            pass = k::col_notice_visit(pass, pair.is_some()).unwrap();
            let Some((key, value)) = pair else { continue };
            if action == 1 {
                let offset =
                    k::col_notice_enter(id, &self.selection.1, key, &low, &high, value.is_some())
                        .unwrap();
                if offset != 0 {
                    entering.insert(
                        primary_from_position(c, &key[offset as usize..]).expect("staged position"),
                        (),
                    )
                }
                if k::col_notice_field_put(id, key, value.is_some()).unwrap() {
                    fields.insert(key.to_vec(), value.unwrap());
                }
                continue;
            }
            let code = k::col_notice_key(
                key,
                tracked.as_deref().unwrap_or_default(),
                self.view.keys.contains(key),
                entering.contains(key),
                self.points.contains(key),
            )
            .unwrap();
            if code == 0 {
                continue;
            }
            self.refresh = true;
            let n = k::col_notice_field(&spec, key, &mut h, &mut dst).unwrap() as usize;
            let puts = if n == 0 {
                vec![]
            } else {
                vec![fields.get(&dst[..n]).map(|b| b.to_vec())]
            };
            self.record(marker(c), key, value, puts, code == 2);
        }
    }
}
impl Lease {
    fn invalidate(&mut self) {
        self.refresh = true;
        self.coverage = true;
        self.points.clear();
        self.point_bytes = 0
    }
    fn edges(&mut self, c: &Collection<'_>, tickets: &Tickets) {
        for forward in [false, true] {
            let edge = if forward {
                &self.view.high
            } else {
                &self.view.low
            };
            let state = match edge.state {
                EdgeState::Hole => 0,
                EdgeState::Loading => 1,
                _ => 2,
            };
            if k::col_notice_edge(state, false, false).unwrap() != 1 {
                continue;
            }
            let Some(cut) = projected(c, &self.selection_prefix, &edge.cut) else {
                continue;
            };
            let covered = tickets.covers(c.id, &self.selection.1, &cut, forward);
            if k::col_notice_edge(state, true, covered).unwrap() == 2 {
                self.invalidate()
            }
        }
    }
    fn record(
        &mut self,
        apart: Option<&Apart>,
        key: &[u8],
        value: Option<&[u8]>,
        mut fields: Vec<Option<Vec<u8>>>,
        tracked: bool,
    ) {
        let old = self.points.remove(key);
        let mut position = None;
        let mut prior = 0;
        let mut older = None;
        if let Some(old) = old {
            position = old.position;
            if let Body::Ready(v, f) = old.body {
                prior = k::col_notice_bytes(true, v.len() as u64, one(&f)).unwrap();
                older = Some(f);
            }
        }
        let record =
            value.map(|bytes| PrimaryRecord::decode(bytes, apart).expect("staged primary"));
        let update = k::col_notice_update(
            tracked,
            matches!(self.demand.anchor, Anchor::At(_)),
            position.is_some(),
            record
                .as_ref()
                .is_some_and(|r| starts(&r.position.order, &self.selection_prefix)),
        )
        .unwrap();
        if update & 1 != 0 {
            position = Some(record.unwrap().position)
        }
        if update & 2 != 0 {
            if let (Anchor::At(anchor), Some(p)) = (&mut self.demand.anchor, &position) {
                anchor.position.clone_from(p)
            }
        }
        let mut count = [self.point_bytes as u64];
        let code = k::col_notice_body(
            &mut count,
            prior,
            value.map_or(0, |v| v.len() as u64),
            one(&fields),
            older.as_deref().map_or(0, one),
            older.is_some(),
            value.is_some(),
            fields.first().is_some_and(Option::is_some),
        )
        .unwrap();
        self.point_bytes = count[0] as usize;
        let body = match code {
            1 => Body::Deleted,
            2 | 3 => {
                if code == 3 {
                    fields = older.unwrap()
                }
                Body::Ready(value.unwrap().to_vec(), fields)
            }
            4 => Body::Gather,
            _ => unreachable!(),
        };
        self.points.insert(key.to_vec(), Point { position, body });
    }
}
fn one(fields: &[Option<Vec<u8>>]) -> u64 {
    fields
        .first()
        .and_then(Option::as_ref)
        .map_or(0, |v| v.len() as u64)
}
