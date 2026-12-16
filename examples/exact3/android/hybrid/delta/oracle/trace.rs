fn words(x: &[u32]) -> Vec<u8> {
    x.iter().flat_map(|w| w.to_le_bytes()).collect()
}
fn trace(tag: u32, x: &[u32], want: &[u8]) {
    crate::ah_trace::emit(tag, &words(x), want);
}
pub fn wire_role(role: Role) -> u8 {
    let r = orig_wire_role(role);
    trace(1, &[role as u32, cfg!(exact_canvas_images) as u32], &[r]);
    r
}
pub(crate) fn rgba_to_argb(v: u32) -> u32 {
    let r = orig_rgba_to_argb(v);
    trace(2, &[v], &r.to_le_bytes());
    r
}
fn child_authored_inert(s: &Snapshot, entries: &BTreeSet<u32>, id: u32, parent: bool) -> bool {
    let r = orig_child_authored_inert(s, entries, id, parent);
    trace(3, &loan::inert(s, entries, id, parent), &[r as u8]);
    r
}
fn scroll_extent(s: &Snapshot, ids: &[u32], ox: f32, oy: f32) -> (f32, f32) {
    let r = orig_scroll_extent(s, ids, ox, oy);
    let mut x = vec![ox.to_bits(), oy.to_bits()];
    x.extend(loan::tree(s, ids, true, false, &[], None));
    trace(4, &x, &words(&[r.0.to_bits(), r.1.to_bits()]));
    r
}
fn push_str(buf: &mut Vec<u8>, s: &str) {
    let start = buf.len();
    orig_push_str(buf, s);
    crate::ah_trace::emit(5, s.as_bytes(), &buf[start..]);
}
fn encode_motion(buf: &mut Vec<u8>, s: &Snapshot, p: Option<&Revision>, nodes: &[(u32, u8)]) {
    let pos = buf.len();
    orig_encode_motion(buf, s, p, nodes);
    trace(6, &loan::motion(s, p, nodes), &buf[pos..]);
}

fn record_moves(st: &Session, previous: &[u32], children: &[u32], result: &[u32]) {
    let mut row = vec![previous.len() as u32];
    row.extend(previous);
    row.extend(move_loan(st, children));
    trace(20, &row, &words(result))
}

fn record_sets(a: &BTreeSet<u32>, b: &BTreeSet<u32>, xor: bool) {
    let mut x = vec![xor as u32];
    for set in [a, b] {
        x.push(set.len() as u32);
        for id in set {
            x.extend([*id, 0]);
        }
    }
    let ids: Vec<u32> = if xor {
        a.symmetric_difference(b).copied().collect()
    } else {
        a.union(b).copied().collect()
    };
    trace(24, &x, &words(&ids));
}

#[test]
fn ah_delta_set_orders() {
    for l in 0..16 {
        for r in 0..16 {
            let set = |mask: u32| {
                [0, 1, 7, u32::MAX]
                    .into_iter()
                    .enumerate()
                    .filter_map(|(i, id)| (mask & (1 << i) != 0).then_some(id))
                    .collect::<BTreeSet<u32>>()
            };
            let a = set(l);
            let b = set(r);
            record_sets(&a, &b, false);
            record_sets(&a, &b, true);
        }
    }
}

fn record_gestures(
    whole: bool,
    snap: &Snapshot,
    rev: Option<&Revision>,
    nodes: &[(u32, u8)],
    updates: &[(u32, String)],
    removed: &[u32],
) {
    let mut input = vec![whole as u32];
    input.extend(gesture_loan(snap, rev, nodes));
    let mut data = vec![updates.len() as u32, removed.len() as u32];
    for (id, spec) in updates {
        data.extend([*id, spec.len() as u32]);
    }
    data.extend(removed);
    trace(26, &input, &words(&data));
}
