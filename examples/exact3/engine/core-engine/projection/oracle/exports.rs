// Compiled in the disposable engine package with the pin's actual schema
// constants. No K output enters the Rust expectations or the selectors.
extern crate ce_bindings;
use exact_scene::{flag, state};
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Default)]
struct Calls {
    skip: String,
    want: u64,
    last: Option<&'static str>,
    counts: BTreeMap<&'static str, usize>,
}
thread_local! { static CALLS: RefCell<Calls> = RefCell::new(Calls::default()); }

fn substitute(name: &str) -> Option<u64> {
    CALLS.with_borrow(|c| (c.skip == name).then_some(c.want))
}
fn observed(name: &'static str) {
    CALLS.with_borrow_mut(|c| c.last = Some(name));
}
fn compare<T: Eq + std::fmt::Debug>(name: &'static str, want: T, raw: u64, f: impl FnOnce() -> T) {
    CALLS.with_borrow_mut(|c| {
        c.last = None;
        c.want = raw;
    });
    let got = f();
    assert_eq!(got, want, "{name}");
    CALLS.with_borrow_mut(|c| {
        assert_eq!(c.last, Some(name), "skipped ABI {name}!");
        *c.counts.entry(name).or_default() += 1;
    });
}
macro_rules! check {
    ($f:ident($($a:expr),*),$expected:expr) => {{
        let expected=$expected;
        compare(stringify!($f),expected,expected as u64,||k::$f($($a),*).unwrap());
    }};
    ($s:ident.$f:ident($($a:expr),*),$expected:expr) => {{
        let expected=$expected;
        compare(stringify!($f),expected,expected as u64,||$s.$f($($a),*).unwrap());
    }};
}
fn bit(bits: u32, i: u32) -> bool {
    bits & (1 << i) != 0
}

fn publication() {
    use exact_core_plan::{HIDDEN_TEXT, PAINT_ORDER, PROPERTY_WORDS, ROOT_FONT, WINDOWS};
    for select in [
        0,
        PAINT_ORDER,
        HIDDEN_TEXT,
        ROOT_FONT,
        PROPERTY_WORDS,
        u32::MAX,
    ] {
        for mask in [0, u32::MAX] {
            for n in 0..=18 {
                let mut needs = [0u8; 17];
                if n < 17 {
                    needs[n] = 1;
                } else if n == 18 {
                    needs.fill(1);
                }
                let has = |i: usize| needs[i] != 0;
                let actions = [
                    select & PAINT_ORDER != 0 && has(0),
                    select & mask & HIDDEN_TEXT != 0 && has(1),
                    select & ROOT_FONT != 0 && has(2),
                    (3..6).any(has),
                    select & PROPERTY_WORDS != 0 && has(6),
                    has(7),
                    (8..11).any(has),
                    has(11) && (has(12) || has(13)),
                    has(14),
                    has(15) || has(16),
                ];
                let bits = actions
                    .iter()
                    .rev()
                    .fold(0u64, |w, &b| w * 2 + u64::from(b));
                let authored = [1, 0, 0, 1, 1];
                let roots = authored
                    .iter()
                    .enumerate()
                    .filter_map(|(i, &v)| (v != 0).then_some(i as u32))
                    .collect::<Vec<_>>();
                let mut got = [0; 3];
                check!(
                    ce_sites_new(select, mask, &needs, &authored, &mut got),
                    bits << 32 | roots.len() as u64
                );
                assert_eq!(got.as_slice(), roots);
            }
        }
    }
    // Include every scrollbar width, listener, list-view exclusion and pin
    // combination absent from the engine trace, plus input bit preservation.
    for b in 0..4096 {
        let mut f = [0u32; 15];
        f[..3].copy_from_slice(&[8, 64, 256]);
        for j in 3..15 {
            f[j] = bit(b, j as u32 - 3) as u32;
        }
        for width in 0..4 {
            f[7] = width;
            let mut flags = f[0] | f[1];
            if f[4] != 0 {
                flags |= f[2];
            }
            if f[3] + f[4] != 0 && f[5] * f[6] != 0 {
                flags |= flag::LAYOUTRTL;
            }
            flags |= match width {
                1 => flag::SCROLLBARTHIN,
                2 => flag::SCROLLBARHIDDEN,
                _ => 0,
            };
            if (f[8], f[9], f[10]) == (1, 1, 0) {
                if f[11] != 0 {
                    flags |= flag::SCROLLCHANGES;
                }
                if f[12] != 0 {
                    flags |= flag::SCROLLCOMPLETION;
                }
            }
            if f[13] * f[14] != 0 {
                flags |= flag::HEIGHTDRAGPINNEDBOTTOM;
            }
            check!(ce_projection_flags(&f), flags);
        }
    }
    for b in 0..32 {
        let (a, c, d, e, z) = (bit(b, 0), bit(b, 1), bit(b, 2), bit(b, 3), bit(b, 4));
        for kind in [1, 2, 3] {
            let paint = match (kind, a, c, d, e) {
                (2, true, false, _, _) => 1,
                (2, _, _, _, _) => {
                    u32::from(a)
                        + match (d, e) {
                            (false, _) => 2,
                            (true, true) => 4,
                            _ => 6,
                        }
                }
                _ => 0,
            };
            check!(ce_projection_image_paint(kind, a, c, d, e), paint);
        }
        let select = if a { WINDOWS } else { 0 };
        let view = exact_core_plan::lists::VIEW;
        let decl = if c { view } else { view ^ 1 };
        for slot in 0..3 {
            let site = match [0].get(slot as usize) {
                Some(_) => 0,
                None if a && c => 1,
                None => 2,
            };
            check!(ce_projection_site(slot, 1, select, decl, view), site);
        }
        let mut flags = 3;
        if a {
            flags |= flag::AUTHOREDINERT;
        }
        if c {
            flags |= flag::AUTOFOCUS;
        }
        if d && e {
            flags |= flag::IMAGELAZY;
        }
        check!(ce_projection_columns(3, a, c, d, e), flags);
        let initial = if e { state::VALUED } else { 0 };
        let (mut status, value) = match (c, d) {
            (true, true) => (state::VALUED, 43u32),
            (true, false) => (0, 0),
            (false, _) => (initial, 77),
        };
        if a {
            status |= state::DISPLAYNONE;
        }
        check!(
            ce_projection_state(initial, 77, a, c, d, 43),
            u64::from(status) | (u64::from(value) << 32)
        );
        let menu_flags = if z { flag::DISABLED } else { 0 };
        let selected = b & (state::CHECKED | state::PRESSED | state::SELECTED) != 0;
        check!(
            ce_projection_menu(menu_flags, b),
            u32::from(z) + 2 * u32::from(selected)
        );
        for kind in [
            exact_scene::Kind::Head,
            exact_scene::Kind::Box,
            exact_scene::Kind::Text,
        ] {
            let action = match kind {
                exact_scene::Kind::Head => {
                    if a {
                        5
                    } else {
                        1
                    }
                }
                exact_scene::Kind::Box if c && d => 2,
                _ => 0,
            };
            check!(ce_projection_row(kind as u32, a, c, d), action);
        }
        let retained = if a && c { Some(1) } else { None };
        check!(
            ce_projection_keeps(a, c, d, e),
            retained.is_none_or(|x| d.then_some(e as u8) == Some(x))
        );
        let update = match (a, c, d) {
            (true, false, false) => 0,
            (true, _, _) => 1,
            (false, _, true) => 2,
            _ => 0,
        };
        check!(ce_projection_update_inputs(a, c as u32, d as u32), update);
        let removed = [(b % 4) as u8];
        let created = [0, 2, ((b / 4) % 4) as u8];
        let wanted = created
            .iter()
            .enumerate()
            .filter_map(|(i, &x)| (x & 2 != 0).then_some(i as u32))
            .collect::<Vec<_>>();
        let ok = z && removed == [0] && created.iter().all(|v| v & 1 == 0);
        let mut keep = [0; 3];
        check!(
            ce_projection_structure_keeps(z, &removed, &created, &mut keep),
            if ok { wanted.len() as u32 } else { u32::MAX }
        );
        if ok {
            assert_eq!(&keep[..wanted.len()], wanted);
        }
    }
}

fn media() {
    use exact_core_plan::paint::Tint;
    for b in 0..32 {
        let (a, c, d, e, z) = (bit(b, 0), bit(b, 1), bit(b, 2), bit(b, 3), bit(b, 4));
        let listed = a.then_some(7u64);
        check!(
            ce_node_generation(3, listed.unwrap_or(u64::MAX)),
            listed.unwrap_or(3)
        );
        let shown = d.then_some(if e { 7u64 } else { 8 });
        let keep = if a {
            shown == Some(7)
        } else {
            !c && shown.is_none_or(|g| g == 7)
        };
        check!(
            ce_retire_image_sizes(a, c, 7, shown.unwrap_or(u64::MAX)),
            !keep
        );
        let revision = b as u64 % 4;
        check!(
            ce_webview_policy(revision, 2, 7, shown.unwrap_or(u64::MAX)),
            (1..=2).contains(&revision) && shown == Some(7)
        );
        let declaration = if c { u32::MAX } else { 0 };
        let grant = (a && d).then_some(declaration);
        check!(
            ce_webview_grant(1, a as u64, d, declaration),
            grant.map_or(0, |n| u64::from(n) + 1)
        );
        check!(
            ce_image_scroll_visible(a, c),
            a.then_some(1).filter(|_| !c).is_some()
        );
        check!(
            ce_project_companion_snapshot(a),
            a.then_some(7).unwrap_or_default()
        );
        for mode in 0..4 {
            let required = [1, 3, 7].get(mode as usize).copied().filter(|_| a);
            check!(ce_project_tables(a, mode), required.unwrap_or_default());
        }
        let kinds = if a { vec![1, 4, 7] } else { vec![1, 7] };
        check!(ce_has_image_nodes(&kinds, 4), kinds.contains(&4));
        let row = match (d && e, a, c || z) {
            (false, _, _) => 0,
            (_, true, _) => 1,
            (_, _, true) => 2,
            _ => 0,
        };
        check!(ce_image_and_vector_rows(a, c, z, d, e), row);
        for (tag, tint) in [
            None,
            Some(Tint::Pair([27, 81])),
            Some(Tint::Role(27)),
            Some(Tint::Current),
        ]
        .into_iter()
        .enumerate()
        {
            let kind = if e { 2 } else { 1 };
            let mut role = None;
            let pair = tint.and_then(|t| match t {
                Tint::Pair(pair) => Some(pair),
                Tint::Role(id) => {
                    role = Some(id);
                    (kind != 2).then_some([0, 0])
                }
                Tint::Current => a.then(|| {
                    if c {
                        [27, 81]
                    } else if d {
                        [27, 27]
                    } else {
                        [0, 0]
                    }
                }),
            });
            let mut out = [99; 4];
            check!(
                ce_projection_tint(kind, tag as u32, 27, 81, a, c, d, &mut out),
                true
            );
            let [l, r] = pair.unwrap_or_default();
            assert_eq!(
                out,
                [
                    pair.is_some() as u32,
                    l,
                    r,
                    role.map_or(0, |r| u32::from(r) + 1)
                ]
            );
        }
    }
    let mut map = [0u64; 9];
    let mut rust = BTreeMap::new();
    for (op, node) in [
        (1, 3),
        (1, 2),
        (1, 9),
        (1, 2),
        (0, 2),
        (3, 1),
        (2, 9),
        (0, 9),
        (4, 0),
        (3, 0),
    ] {
        let old = match op {
            1 => {
                rust.insert(node, 67);
                None
            }
            2 => rust.remove_entry(&node),
            3 => rust.iter().nth(node as usize).map(|(&n, &v)| (n, v)),
            4 => {
                rust.clear();
                None
            }
            _ => rust.get(&node).map(|&v| (node, v)),
        };
        let mut result = [0; 2];
        let code = if old.is_some() || matches!(op, 1 | 4) {
            0
        } else {
            5
        };
        check!(
            ce_projection_intrinsic(&mut map, op, node, 0, 67, &mut result),
            code
        );
        if let Some((n, v)) = old {
            assert_eq!(result, [n as u64, v]);
        }
        let words = std::iter::once(rust.len() as u64)
            .chain(rust.iter().flat_map(|(&n, &v)| [n as u64, v]))
            .collect::<Vec<_>>();
        assert_eq!(&map[..words.len()], words);
    }
    let mut updates = [0; 10];
    let mut row = [
        5,
        5,
        1,
        1,
        1,
        1,
        0,
        5,
        1,
        9,
        7,
        1u64 << 32,
        1,
        1,
        7,
        7,
        u64::MAX,
        1,
        1,
        1u64 << 32,
        0,
        0,
        0,
    ];
    let accepted = [1, 5, 1, 1, 9, 7, 5, 3, 0, 1];
    check!(ce_image_sizes(&row, b"x", &mut updates), 0);
    assert_eq!(updates, accepted);
    row[4] = 0;
    updates.fill(0);
    check!(ce_image_sizes_for_scene(&row, b"x", &mut updates), 0);
    assert_eq!(updates, accepted);
    updates.fill(0);
    check!(
        ce_projection_media_batch(true, 1, 1, &[2, 2], &row, b"x", &mut updates),
        0
    );
    assert_eq!(updates, accepted);
    let mut decoded = [0; 2];
    check!(
        ce_image_sizes_raw(5, 5, 1, &[5, 1, 0, 0, 0, 0], b"", &mut decoded),
        0
    );
    assert_eq!(decoded, [1, 0]);
    for s in [b"x".as_slice(), b"", b"\xff"] {
        let valid = std::str::from_utf8(s).is_ok();
        check!(ce_image_scroll(true, s, 0, s.len() as u32), valid);
        check!(ce_webview_size_for_source(s, s), valid);
        check!(ce_projection_guard(1, 1, s, s), valid && !s.is_empty());
    }
    let w = 2f32.to_bits();
    check!(
        ce_webview_size(1, 1, w, w, w as u64),
        f32::from_bits(w) == 2.
    );
    let mut sizes = k::host::Session::new(1).unwrap();
    sizes.create(0).unwrap();
    check!(sizes.commit(0, &row, &updates), true);
    check!(sizes.length(0), 1);
    let mut pair = [0; 2];
    check!(sizes.exchange(0, 0, 9, 0, 0, &mut pair), 0);
    assert_eq!(pair, [7 << 32 | 9, 1 << 32 | 1]);
    check!(sizes.snapshot(0, &[7]), true);
    check!(sizes.retire(0, 1, &[1, 9], &[]), true);
    check!(sizes.length(0), 0);
}

fn walk() {
    for b in 0..64 {
        let (nav, key, back) = (bit(b, 0), bit(b, 1), bit(b, 2));
        let mounted = if bit(b, 3) { 4 } else { 3 };
        let held = if bit(b, 4) { 4 } else { 3 };
        let entries = if bit(b, 5) { vec![4, 3] } else { vec![4] };
        let reusable =
            mounted == 3 && held == 3 && !(nav && (key || back)) && !entries.contains(&3);
        check!(
            ce_stage(3, mounted, held, nav, key, back, &entries),
            reusable
        );
    }
    let split = 1u64 << 63;
    for id in [0, 8, split - 1, split, split + 2, u64::MAX] {
        check!(ce_projection_guards(id), id < split);
        let mut rows = [8, 0, 0, split + 2, 0, 0, split + 3, 0, 0, 8, 9, 9];
        let mut want = rows;
        for r in want.chunks_exact_mut(3) {
            if r[1] == 0 && (r[0] == id || (id == split && r[0] >= split)) {
                r[1..].copy_from_slice(&[3, 4]);
            }
        }
        check!(ce_projection_entries(id, 3, 4, &mut rows), true);
        assert_eq!(rows, want);
    }
    let mut order = [0; 6];
    check!(
        ce_project(
            &[0, 0, u64::MAX, 0, 1, 0, 1, 0, 0, 1, 0, 0],
            &[1],
            &[0],
            false,
            &mut order
        ),
        0
    );
    assert_eq!(order, [0, 1, 0, 1, 2, 0]);
    let mut pair = [0; 21];
    let mut edit = [0; 11];
    for bits in [
        0, 0x80000000, 0x7f800000, 0x7f800001, 0xff800001, 0x7fc00000,
    ] {
        pair[5] = bits;
        pair[15] = bits;
        let changed = f32::from_bits(pair[5]) != f32::from_bits(pair[15]);
        check!(ce_projection_stage_edits(&pair, &mut edit), changed as u32);
        if changed {
            assert_eq!(edit[5], bits);
        }
    }
    let mut dst = [0; 64];
    let expected = format!("{}:{}{}:{}{}:{}", "menu".len(), "menu", 0, "", 1, "x");
    check!(
        ce_projection_command(b"menu", b"", b"x", b"", &mut dst),
        expected.len() as u32
    );
    assert_eq!(&dst[..expected.len()], expected.as_bytes());
}

fn structure() {
    // All pairs up to length five over two IDs. Only compare suffixes
    // remaining after the prefix, including the empty/empty pair.
    let lists = (1u32..64)
        .map(|n| (0..n.ilog2()).map(|i| (n >> i) & 1).collect::<Vec<_>>())
        .collect::<Vec<_>>();
    for a in &lists {
        for b in &lists {
            let prefix = a.iter().zip(b).take_while(|(x, y)| x == y).count();
            let suffix = a[prefix..]
                .iter()
                .rev()
                .zip(b[prefix..].iter().rev())
                .take_while(|(x, y)| x == y)
                .count();
            check!(
                ce_projection_structure(a, b),
                prefix as u64 | ((suffix as u64) << 32)
            );
        }
    }
    for positions in [&[6, 5, 1, 2, 3][..], &[u32::MAX, 0, 4, 4], &[]] {
        let mut want = (0..positions.len() as u32).collect::<Vec<_>>();
        want.sort_by_key(|&i| positions[i as usize]);
        let mut got = vec![0; positions.len()];
        check!(ce_projection_retire_order(positions, &mut got), true);
        assert_eq!(got, want);
        check!(
            ce_projection_change(positions, &[], &[], &[], 0, &mut got),
            0
        );
        assert_eq!(got, want);
    }
    for end in 2..=5 {
        let mut ranges = [[4, 7, 2, 3], [1, end, 0, 1]];
        let mut sorted = ranges;
        sorted.sort_by_key(|r| r[0]);
        let valid = sorted.windows(2).all(|p| p[0][1] <= p[1][0]);
        check!(ce_projection_index(ranges.as_flattened_mut()), valid);
        if !valid {
            continue;
        }
        assert_eq!(ranges, sorted);
        for i in 0..=8 {
            let place = sorted.iter().find(|r| (r[0]..r[1]).contains(&i));
            let key = place.map_or(0, |r| {
                ((u64::from(r[2]) + 1) << 32) + u64::from(i - r[0] + r[3])
            });
            check!(ce_projection_holder(ranges.as_flattened(), i), key);
        }
    }
    for end in 4..=6 {
        for depth in 1..=3 {
            for parent in 4..=7 {
                let spans = [5, 2, end, 5, depth, 7];
                let valid = end == 5 && depth < 2 && !(5..7).contains(&parent);
                check!(ce_projection_spans(&spans, &[parent]), valid);
            }
        }
    }
    // Rebuild each move region from the old and new ranges. Edits
    // that restore the original address close a region immediately.
    for width in 0..=4 {
        for second in 0..=3 {
            let edits = [(1..3, width), (4..5, second)];
            let mut expected = Vec::new();
            let mut touched = Vec::new();
            let mut start = 1;
            let mut moved = 0i64;
            for (i, (old, n)) in edits.iter().enumerate() {
                if moved == 0 {
                    start = old.start;
                }
                let first = (old.start as i64 + moved) as u32;
                let last = first + n;
                touched.extend([first, last]);
                moved = last as i64 - old.end as i64;
                if moved != 0 {
                    let next = edits.get(i + 1).map_or(7, |r| r.0.start);
                    touched.extend([last, last + (next - old.end)]);
                    if i + 1 != edits.len() {
                        continue;
                    }
                }
                let end = if moved == 0 { old.end } else { 7 };
                expected.extend([start, end, ((end - start) as i64 + moved) as u32, i as u32]);
            }
            let (mut regions, mut visits) = ([0; 8], [0; 8]);
            check!(
                ce_projection_apply(&[1, 3, width, 4, 5, second], 7, &mut regions, &mut visits),
                expected.len() as u64 | ((touched.len() as u64) << 32)
            );
            assert_eq!(&regions[..expected.len()], expected);
            assert_eq!(&visits[..touched.len()], touched);
        }
    }
    let ancestors = [1, 1, 2, 3, 4, 2, 5, u64::MAX];
    for changes in [&[2, 4][..], &[1, 2, 3], &[]] {
        let mut seen = changes.iter().copied().collect::<BTreeSet<_>>();
        let expected = ancestors
            .iter()
            .enumerate()
            .filter_map(|(i, &v)| seen.insert(v).then_some(i as u32))
            .collect::<Vec<_>>();
        let mut extra = [0; 8];
        check!(
            ce_projection_ancestors(changes, &ancestors, &mut extra),
            expected.len() as u32
        );
        assert_eq!(&extra[..expected.len()], expected);
    }
    for parent in 4..=6 {
        for at in 4..=6 {
            let mut events = vec![
                ((9, 0, 0), [0, 0, 0]),
                ((2 * parent + 1, 0, 0), [1, 0, 0]),
                ((2 * at, usize::MAX - 1, 1), [0, 0, 1]),
            ];
            events.sort_unstable();
            let expected = events.iter().flat_map(|x| x.1).collect::<Vec<_>>();
            let mut got = [0; 9];
            let mut spans = [0; 3];
            let mut order = [0; 1];
            check!(
                ce_projection_schedule(
                    &[4, parent],
                    &[1, 2],
                    &[1, 0],
                    &[at, at, 1],
                    &[1],
                    &mut spans,
                    &mut order,
                    &mut got
                ),
                events.len() as u32
            );
            assert_eq!(got.as_slice(), expected);
            assert_eq!(spans, [at, 1, at]);
        }
    }
    let mut kept = [0; 3];
    check!(ce_projection_stays(3, &[1, 2, 3], &[1, 1, 1], &mut kept), 0);
    assert_eq!(kept, [1; 3]);
    let mut gaps = [0; 8];
    for fresh in [false, true] {
        let old = [1, 2];
        let new = [2, 9, 1];
        let valid = new.iter().all(|v| old.contains(v) || (fresh && *v == 9));
        check!(
            ce_projection_gaps(
                &old,
                &new,
                &[0, 0],
                &[0, 2 * fresh as u8, 0],
                false,
                &mut [0; 3],
                &mut [0; 3],
                &mut [0; 3],
                &mut gaps
            ),
            if valid { 2 } else { u32::MAX }
        );
    }
    let (mut slots, mut held) = ([0; 6], [0; 6]);
    check!(
        ce_projection_splice(&[1, 0, 1, 1, 1, 3], &mut slots, &mut held),
        3
    );
    assert_eq!(&slots[..3], [1, 0, 3]);
}

fn loans() {
    let mut session = k::ledger::host::Session::new(1).unwrap();
    session.create(0).unwrap();
    check!(session.offer(0, 7, 0, &[2, 1]), 1);
    check!(session.finish(0, 1, 7, true), 2);
    check!(session.active(0, 7), 1);
    check!(session.span(0, 1, 1), 2u64 << 32 | 1);
    let mut actions = [0; 4];
    check!(ce_projection_install(1, 4, 1, &[1, 3], &mut actions), 4);
    assert_eq!(actions, [1, 2, 3, 4]);
    let mut binding = [0; 2];
    check!(
        ce_projection_bind_built(&[], &[], &[], &[2], &[7, 2, 3, 1, 4], 1, &mut binding),
        1
    );
    assert_eq!(binding, [7, 3]);
    let mut rows = [k::CeRoutesVisit {
        id: 2,
        origin: 1,
        pushed: 1,
        ..Default::default()
    }];
    let mut url = [k::CeSpan::default()];
    check!(
        ce_routes_publication(
            &rows,
            &[1, 0, 0, 0, 0, 0, 0],
            &[k::CeSpan { first: 0, count: 4 }],
            4,
            &mut url
        ),
        true
    );
    assert_eq!((url[0].first, url[0].count), (0, 4));
    check!(ce_routes_visit_at(&rows, 2), 1);
    check!(ce_routes_visit_at(&rows, 3), 0);
    check!(ce_projection_find_visit(&rows, 2), 1u64 << 32 | 1);
    let mut visits = [0; 4];
    check!(
        ce_projection_visits(
            &rows,
            &[1, 0, 0, 0, 0, 0, 0],
            &[4],
            4,
            &[2, 7, 3],
            &mut [0; 3],
            &mut visits
        ),
        true
    );
    assert_eq!(visits, [0, 4, 7, 3]);
    check!(
        ce_selected_tab_orders(true, &[2, 3], &[0, 1]),
        2u64 << 32 | 5
    );
    let mut info = [0; 7];
    check!(
        ce_routes_index(false, &[0; 6], &[], &mut [], &mut rows, &mut info),
        true
    );
    check!(
        ce_routes_inspector(0, 1, 1, 1, 1, true, true, 1, 1, &mut rows, &mut info),
        0
    );
}

// The shared reader boundary also accepts a byte pool. Compare that
// entry itself, including offsets and malformed names, for both modes.
fn media_bytes() {
    let mut seed = 0x61bb27a5u32;
    let mut draw = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        seed
    };
    let mut buf = [0u8; 32];
    for i in 0..1_000_000 {
        let n = (draw() % 33) as usize;
        for b in &mut buf[..n] {
            *b = (draw() >> 24) as u8;
            if i % 3 == 0 {
                *b &= 127;
            }
        }
        let pool = &buf[..n];
        let at = match i % 6 {
            0 | 1 => 0,
            2 => n,
            3 => u32::MAX as usize,
            _ => (draw() % 32) as usize,
        };
        let len = match i % 5 {
            0 => 0,
            1 | 2 => n.saturating_sub(at),
            3 => u32::MAX as usize,
            _ => (draw() % 32) as usize,
        };
        let source = pool
            .get(at..)
            .and_then(|s| s.get(..len))
            .and_then(|s| std::str::from_utf8(s).ok());
        let span = at as u64 | ((len as u64) << 32);
        let packet = [
            5,
            5,
            1,
            1,
            (i % 2) as u64,
            1,
            0,
            5,
            1,
            9,
            7,
            span,
            1,
            1,
            7,
            7,
            u64::MAX,
            1,
            1,
            span,
            0,
            0,
            0,
        ];
        let mut result = [0; 10];
        let verdict = if source.is_some_and(|s| !s.is_empty()) {
            0
        } else {
            16
        };
        let got =
            k::ce_projection_media_batch(true, 7, 7, &[2, 2], &packet, pool, &mut result).unwrap();
        assert_eq!(got, verdict, "media {i} {at} {len} {pool:?}");
        if got == 0 {
            assert_eq!(result, [1, 5, 1, 1, 9, 7, 5, 3, 0, 1], "media {i} {pool:?}");
        }
        CALLS.with_borrow_mut(|c| {
            assert_eq!(c.last.take(), Some("ce_projection_media_batch"));
            *c.counts.entry("ce_projection_media_batch").or_default() += 1;
        });
    }
}

#[test]
fn compare_projection_exports() {
    CALLS.with_borrow_mut(|c| c.skip = std::env::var("SKIP_EXPORT").unwrap_or_default());
    publication();
    media();
    walk();
    structure();
    loans();
    media_bytes();
    CALLS.with_borrow(|c| {
        for (name, count) in &c.counts {
            println!("compared {name} {count}");
        }
    });
}
