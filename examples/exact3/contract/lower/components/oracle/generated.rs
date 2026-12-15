// Deterministic differential tests for the byte boundaries. This binary
// is independent of the overlay. original.rs contains the Rust source
// of ContextKey and the unmodified nested key() from project_types.
include!("original.rs");
use cl_ffi::ffi::*;
use std::collections::{BTreeMap, BTreeSet};
const NONE: u32 = u32::MAX;
const SEED: u32 = 0xcb39_1deb;
fn next(x: &mut u32) -> u32 {
    *x ^= *x << 13;
    *x ^= *x >> 17;
    *x ^= *x << 5;
    *x
}
fn case(i: u32, random: u32, tag: &[u8], name: &[u8]) {
    let mut dst = vec![0; 2 * name.len() + 256];
    let ctx = i % 5;
    let valid = std::str::from_utf8(name).ok();
    let expected = valid.filter(|_| ctx < 4).map(|s| {
        ContextKey {
            popover_child: ctx & 2 != 0,
            a11y_merged: ctx & 1 != 0,
        }
        .def_name(s)
    });
    let n = cl_components_def_name(name, ctx, &mut dst).unwrap();
    assert_eq!(
        (n != NONE).then(|| &dst[..n as usize]),
        expected.as_deref().map(str::as_bytes)
    );
    assert_eq!(
        cl_components_base(name).unwrap(),
        valid.map_or(NONE, |s| key((s, 0, 0), 0).0.len() as u32)
    );
    let parameter = [
        &b"parameter `"[..],
        name,
        format!("` is number {} of action `", u64::from(random)).as_bytes(),
        tag,
        b"`, past 65535",
    ]
    .concat();
    let n = cl_components_parameter(name, tag, random.into(), 65535, &mut dst).unwrap();
    assert_eq!(&dst[..n as usize], &parameter);
    let mode = i % 4;
    let qualified = match mode {
        0 => Some([name, b"::", tag].concat()),
        1 => Some([name, b"::action::", tag].concat()),
        2 => Some(format!("arg{random}").into_bytes()),
        _ => None,
    };
    let n = cl_components_member(name, tag, mode, random, &mut dst).unwrap();
    assert_eq!(
        (n != NONE).then(|| &dst[..n as usize]),
        qualified.as_deref()
    );
    let code = i % 7;
    let msg = valid
        .zip(std::str::from_utf8(tag).ok())
        .and_then(|(name, prop)| {
            Some(match code {
                0 => "`children` is inlined away before lowering".to_string(),
                1 => format!("component `{name}` was not inlined"),
                2 => format!("missing prop `{prop}` on `{name}`"),
                3 => format!("missing action prop `{prop}` on `{name}`"),
                4 => format!(
                    "action prop `{prop}` on `{name}` must name an action or `action(args)`"
                ),
                5 => format!("`{prop}` is not an action in scope"),
                _ => return None,
            })
        });
    let n = cl_components_failure(code, name, tag, &mut dst).unwrap();
    assert_eq!(
        (n != NONE).then(|| &dst[..n as usize]),
        msg.as_deref().map(str::as_bytes)
    );

    let mut pool = vec![];
    let mut ends = vec![];
    let names = [name, tag, b"", tag, name, b"\0", b"\xff"];
    let mut dict = BTreeMap::new();
    let mut order = vec![];
    for (j, s) in names.iter().enumerate() {
        pool.extend(*s);
        ends.push(pool.len() as u32);
        dict.entry(*s).or_insert_with(|| {
            order.push(j as u32);
            j as u32
        });
    }
    let mut answer = [NONE; 14];
    for lexical in [false, true] {
        let n = cl_components_catalog(&pool, &ends, lexical, &mut answer).unwrap() as usize;
        let reps = if lexical {
            dict.values().copied().collect()
        } else {
            order.clone()
        };
        assert_eq!(&answer[7..7 + n], &reps);
        for (j, s) in names.iter().enumerate() {
            assert_eq!(reps[answer[j] as usize], dict[s]);
        }
    }
    let coords = [i, random, NONE, random >> 8];
    let query = if random % 2 == 0 { name } else { tag };
    let mut site = vec![0, name.len() as u32];
    site.extend(coords);
    site.push(ctx % 4);
    let mut defs = vec![];
    let mut keys = BTreeMap::new();
    for (&s, &j) in &dict {
        for k in 0..4 {
            if (random >> k) & 1 == 0 {
                continue;
            }
            let start = if j == 0 { 0 } else { ends[j as usize - 1] };
            defs.extend([start, s.len() as u32, k]);
            keys.insert((s, k), defs.len() as u32 / 3);
        }
    }
    let mut span = coords;
    if i % 3 == 0 {
        span[3] ^= 1;
    }
    let context = if query == name && span == coords {
        ctx % 4
    } else {
        0
    };
    assert_eq!(
        cl_components_lookup(&pool, &site, &defs, query, &span).unwrap(),
        keys.get(&(query, context)).copied().unwrap_or(0)
    );
    let values = [random, 0, NONE, i, random, random >> 4, i, 1];
    let n = cl_components_writes(&values, &mut answer).unwrap() as usize;
    assert_eq!(
        &answer[..n],
        &values
            .into_iter()
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect::<Vec<_>>()
    );
    let sizes = [random % 5, random % 5, i % 7, 0, random >> 24];
    let mut rows = [ClCompiledDef::default(); 2];
    let mut ranges = [ClRange::default(); 10];
    let header = [random, i, NONE, 0, ctx % 4, random % 2];
    let start = NONE - sizes.iter().sum::<u32>();
    assert_eq!(
        cl_components_publish(&header, &sizes, start, NONE, 1, &mut rows, &mut ranges).unwrap(),
        0
    );
    let row = rows[1];
    assert_eq!(
        [
            row.id,
            row.ci,
            row.arm,
            row.instance,
            row.context,
            row.framed as u32
        ],
        header
    );
    assert_eq!(
        [
            row.component,
            row.props,
            row.action_props,
            row.slots,
            row.local_actions,
            row.derives
        ],
        [1, 5, 6, 7, 8, 9]
    );
    let mut pos = start;
    for (s, r) in sizes.into_iter().zip(&ranges[5..]) {
        assert_eq!((r.start, r.length), (pos, s));
        pos += s;
    }
    assert_eq!(pos, NONE);
    assert_eq!(rows[0], ClCompiledDef::default());

    let framed = random & 1 == 0;
    let mut events = Vec::new();
    let depth = random % 9;
    for _ in 0..depth {
        events.extend([4, 1, 0, 0]);
    }
    events.extend([5, 0, 0, tag.len() as u32]);
    let frame = if std::str::from_utf8(tag).is_err() {
        NONE
    } else {
        match tag {
            b"row" | b"column" | b"view" | b"text" | b"progress" | b"svg" => 1,
            b"button" | b"link" if framed => 2,
            _ => 0,
        }
    };
    assert_eq!(
        cl_components_frames(tag, &events, false, framed).unwrap(),
        frame
    );
    let mut nodes = Vec::new();
    for d in 0..depth {
        nodes.extend([d, 0, 0, 0, 0]);
    }
    nodes.extend([depth, 1, 0, tag.len() as u32, 0, depth + 1, 2, 0, 0, 0]);
    let count = cl_components_contexts(tag, &nodes, &[], framed, &mut answer).unwrap();
    if std::str::from_utf8(tag).is_err() {
        assert_eq!(count, NONE);
    } else {
        assert_eq!(count, 1);
        assert_eq!(
            answer[0],
            if matches!(tag, b"row" | b"column" | b"view") {
                0
            } else {
                NONE
            }
        );
    }
}

fn main() {
    let mut seed = SEED;
    let mut total = 0;
    let tags: &[&[u8]] = &[
        b"row",
        b"column",
        b"view",
        b"text",
        b"progress",
        b"svg",
        b"link",
        b"button",
        b"input",
        b"ul",
        b"table",
        b"g",
        b"dialog",
        b"list",
        b"",
    ];
    for i in 0..1_000_000u32 {
        let random = next(&mut seed);
        let byte = [(i / 2) as u8];
        let tag = if i % 2 == 0 {
            &byte[..]
        } else {
            tags[random as usize % tags.len()]
        };
        let mut bytes = match i % 13 {
            0 => vec![],
            1 => vec![random as u8],
            2 => vec![0xf0, 0x80, 0x89, 0x80],
            3 => "Å中\n\r\0".as_bytes().to_vec(),
            4 => vec![
                b'a';
                if i % 8191 == 0 {
                    65535
                } else {
                    random as usize % 90
                }
            ],
            _ => format!("C#{i}#{}", random).into_bytes(),
        };
        let suffix: &[u8] = match random % 8 {
            0 => b"#",
            1 => b"#4294967295",
            2 => b"#4294967296",
            3 => b"#+012",
            4 => b"#-1",
            5 => b"# 0",
            _ => b"",
        };
        bytes.extend(suffix);
        if std::panic::catch_unwind(|| case(i, random, tag, &bytes)).is_err() {
            panic!("seed {SEED} index {i} word {random} tag {tag:?} input {bytes:?}");
        }
        total += 1;
    }
    println!("{total}");
}
