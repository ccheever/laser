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
    let types=[1,5,0,3,0,0,0,4,0,0,0,5,0,0,0,12,0,0,0,7,3,0,0];
    let mut directory=[0;4];
    let mut scopes=[0;15];
    let mut bindings=[0;12];
    let prop=random%3;
    let param=(prop+1)%3;
    let candidate=i+(random&1);
    assert_eq!(cl_components_scope(1,i,&types,&[1,0,0,0,0,0],&[i,prop,candidate,2,NONE,0],
        &mut directory,&mut scopes,&mut bindings).unwrap(),1);
    assert_eq!(scopes[2],1+(random&1));
    if candidate!=i {assert_eq!(bindings[4..8],[candidate,2,NONE,2]);}
    assert_eq!(cl_components_params(1,i,&directory,&types,&mut scopes,&mut bindings,&mut [i,0,0,param]).unwrap(),2);
    let mut out=[NONE];
    let mut infer=|frame,kind,key,reply:&[u32]|{
        let status=cl_components_infer(1,i,frame,i,kind,key,&directory,&scopes,&bindings,&types,&[0,1,2,4,3],reply,&mut out).unwrap();
        (status,out[0])
    };
    assert_eq!(infer(1,6,i,&[]),(2,prop));
    assert_eq!(infer(2,6,i,&[]),(2,param));
    assert_eq!(infer(1,0,NONE,&[]).0,1);
    assert_eq!(infer(1,0,NONE,&[1,1,i,NONE-1]),(3,3));
    assert_eq!(infer(2,0,NONE,&[1,2,i,random%5]),(2,random%5));
    let mut dst = vec![0; 2 * name.len() + 256];
    let mut state = [0; 5];
    let mut header = [0; 15];
    header[11] = 2;
    let mut picked = [NONE; 8];
    let flags = random % 8;
    let k = i % 9;
    assert_eq!(
        cl_components_fold(2, flags, 0, &[], &[], &[], &mut state, &mut []).unwrap(),
        1
    );
    assert_eq!(
        cl_components_fold(
            2,
            flags,
            1,
            &header,
            &[0, k, 2, 1, 8, 4],
            &[i, random % 10, 4, i],
            &mut state,
            &mut picked
        )
        .unwrap(),
        3
    );
    if k == 8 {
        assert_eq!(picked, [0, 2, i, random % 10, 1, 2, 4, i]);
    } else {
        assert_eq!(picked[..4], [1, 2, 4, i]);
    }
    assert_eq!(state[3], 1 + u32::from(k == 8));
    let mut plan = [0; 12];
    assert_eq!(
        cl_components_plan_def(i, k, random, flags, i + flags, &mut plan).unwrap(),
        1
    );
    assert_eq!(plan[..5], [i, k, flags, i, random]);
    let site = [1, 2, 3, k, i, 2, 3, 4, k, random];
    let capture = i % 2 == 0;
    assert_eq!(
        cl_components_plan_use(
            1,
            i,
            i,
            random,
            k,
            flags,
            i,
            &[0, 40, 40],
            &[2, 1, 0, 2],
            if capture { &site } else { &[] },
            &mut plan
        )
        .unwrap(),
        1
    );
    assert_eq!(
        plan,
        [
            i,
            random,
            k,
            flags,
            i,
            2,
            if capture { i } else { NONE },
            if capture { random } else { NONE },
            2,
            1,
            0,
            2
        ]
    );
    let mut cache = [0; 2];
    let mut stack = [0; 5];
    let mut saved = [i, k, 0, 0];
    let mut loans = [0];
    let mut ledger = [0; 6];
    for (op, expected) in [(0, 3), (1, 1), (0, 1)] {
        let row = if op == 1 { i } else { NONE };
        assert_eq!(
            cl_sharing_publish(
                1,
                k,
                op,
                0,
                3,
                4,
                row,
                flags,
                i,
                random,
                &mut cache,
                &mut stack,
                &mut saved,
                &mut loans,
                &mut ledger,
            )
            .unwrap(),
            expected
        );
        if expected == 1 {
            assert_eq!(saved, [i, k, i, flags]);
            assert_eq!(ledger, [1, k, i, flags, i, random]);
        }
    }
    let reader = i % 3;
    let owner = random % 4;
    let target = if owner == 3 { NONE } else { owner };
    let reach = if owner == 3 {
        reader + 2
    } else {
        (reader + 1).saturating_sub(owner)
    };
    assert_eq!(
        cl_sharing_reach(&[0, 1, 2], &[NONE, 0, 1], reader, target).unwrap(),
        reach
    );
    let route = flags & 1 != 0;
    let mut ops = vec![1, i, 5, k, 8, i];
    if capture {
        ops.extend([12, flags]);
    }
    ops.extend([14, i, 16, i + 1]);
    if route {
        ops.extend([18, k]);
    }
    let mut receipt = [0; 9];
    let prefix = 2 * (random as usize % (ops.len() / 2));
    assert_eq!(
        cl_sharing_dispatch(1, k, 0, false, capture, route, &ops[..prefix], &mut receipt).unwrap(),
        ops[prefix]
    );
    assert_eq!(
        cl_sharing_dispatch(1, k, 0, false, capture, route, &ops, &mut receipt).unwrap(),
        0
    );
    assert_eq!(
        receipt,
        [
            i,
            NONE,
            k,
            i,
            NONE,
            if capture { flags } else { NONE },
            i,
            i + 1,
            if route { k } else { NONE }
        ]
    );
    let mut svg = [0; 7];
    let reply = random % 7;
    let tag_id = i % 11;
    let belongs = random & 1 != 0;
    let overlay = i % 2 == 0;
    let active = if overlay { i } else { NONE };
    let status = cl_components_svg(
        active,
        active,
        b"path",
        &[2, 3, 2, 0, 0, tag_id, 1, 2, 0, 0, 4, 0, 1, 3, 0, 0, 4, 0],
        &[2, tag_id + u32::from(!belongs), 0],
        &[0, 0, tag_id],
        &[reply, 0, 0],
        false,
        &mut [0],
        &mut [0; 2],
        &mut [0; 6],
        &mut [0; 7],
        &mut svg,
    )
    .unwrap();
    let visible = overlay || !belongs;
    if visible && reply == 0 {
        assert_eq!((status, svg[0]), (3, 0));
    } else {
        let index = if visible && (reply == 2 || reply == 3) {
            reply - 1
        } else {
            0
        };
        let reason = if visible { reply.saturating_sub(3) } else { 0 };
        assert_eq!(status, 1);
        assert_eq!(svg[..3], [2, index, reason]);
    }
    let ctx = i % 5;
    let valid = std::str::from_utf8(name).ok();
    let expected = valid.filter(|_| ctx < 4).map(|s| {
        ContextKey {
            popover_child: ctx & 2 != 0,
            a11y_merged: ctx & 1 != 0,
        }
        .def_name(s)
    });
    let mut text = b"liblib/C".to_vec();
    text.extend(name);
    let mut meta = [0; 4];
    let mut handle = [0; 2];
    let named = cl_components_file_names(
        1,
        &text,
        &[3, 8, text.len() as u32],
        &[0],
        if capture { &[1] } else { &[] },
        &[0, NONE, 0, 2, 1, flags & 3],
        &[2, ctx],
        &mut meta,
        &mut handle,
        &mut dst,
    )
    .unwrap();
    assert_eq!(
        (named != NONE).then(|| &dst[..named as usize]),
        expected.as_deref().map(str::as_bytes)
    );
    if named != NONE {
        let bits = if capture { 1 + 2 * (flags & 1) } else { 0 };
        assert_eq!(meta, [NONE, 0, 0, bits + 2 * (flags & 2)]);
        assert_eq!(handle, [1, named]);
    }
    let mut rows = [0; 12];
    let fact = random % 2;
    assert_eq!(
        cl_components_shapes(
            1,
            &[1, 2, 0, 3, 0, 0, 0, 4, 0, 0, 0],
            &[0, 1, 1, 1],
            &[0, fact, 0, fact],
            &[1, 2, 4, 4],
            &mut [0; 4],
            &mut [0; 4],
            &mut rows
        )
        .unwrap(),
        0
    );
    assert_eq!(rows, [0, 0, 1, fact, fact, 1, 2, NONE, 0, 3, NONE, 0]);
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
    let spelled = if i % 8 == 0 { &b"auto"[..] } else { name };
    let kind = if i % 2 == 0 { 1 } else { 7 };
    let mut doc = [NONE; 8];
    let e = cl_components_document(
        1,
        NONE,
        2,
        &[2, 0, 0, 5, 58, kind, 5, 7, 55, 0, 7, 11],
        &[0, 0, 0, 0, 0, 0, 0, 0, 1, 0, (i % 2) as u64],
        &[0, spelled.len() as u32],
        &[0],
        &[],
        spelled,
        name,
        &mut dst,
        &mut doc,
    )
    .unwrap();
    assert_eq!(
        e,
        if kind == 7 {
            u32::from(spelled == name)
        } else {
            4 * u32::from(spelled == b"auto")
        }
    );
    assert_eq!(&doc[..6], &[0, 0, i % 2, 1, 0, kind]);
    let mut types = [NONE; 11];
    let mut ids = [NONE; 4];
    let (a, b) = (random % 2, i % 2);
    assert_eq!(
        cl_components_type_table(
            1,
            &[1, i, a, 0, 1, i, b, 0],
            &mut [],
            &mut types,
            &mut [],
            &mut ids
        )
        .unwrap(),
        0
    );
    assert_eq!(ids, [0, 1, u32::from(a != b), 1]);
    assert_eq!(
        cl_components_checked(1, i, i, i, 0, 1, ids[0], ids[2], &types).unwrap(),
        u32::from(a > b)
    );
    let code = i % 7;
    let mut words = [NONE; 9];
    let mut packet = vec![0; name.len() + 40];
    let source = [random, i, i + 1, random ^ i, i];
    let origin =
        cl_components_diagnostic(1, i, code, &source, name, &mut words, &mut packet).unwrap();
    if valid.is_some() && code < 6 {
        let id = [
            "lower-uninlined-use",
            "lower-uninlined-use",
            "lower-missing-prop",
            "lower-missing-prop",
            "lower-action-prop",
            "lower-unknown-action",
        ][code as usize];
        assert_eq!(origin, i);
        assert_eq!(&words[4..], &source);
        assert_eq!(&packet[..words[1] as usize], id.as_bytes());
        assert_eq!(&packet[words[2] as usize..words[3] as usize], name);
    } else {
        assert_eq!(origin, NONE);
    }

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
        if std::panic::catch_unwind(|| {
            case(i, random, tag, &bytes);
            rows(i, random);
        })
        .is_err()
        {
            panic!("seed {SEED} index {i} word {random} tag {tag:?} input {bytes:?}");
        }
        total += 1;
    }
    println!("{total}");
}

// Exercise the non-byte row producers independently of the overlay.
// The input word and case number reproduce the whole projection.
fn rows(i: u32, r: u32) {
    let ids = [r % 5, i % 5, (r >> 8) % 5, r % 5, (i >> 3) % 5, 0, 4];
    let bits = match i % 32 {
        0 => 0,
        1 => 1,
        2 => 1 << 63,
        3 => f64::INFINITY.to_bits(),
        4 => f64::NEG_INFINITY.to_bits(),
        5 => 0x7ff8_0000_0000_1234,
        6 => 0xfff0_0000_0000_0001,
        7 => f64::MAX.to_bits(),
        8 => f64::MIN_POSITIVE.to_bits(),
        9 => 0x000f_ffff_ffff_ffff,
        _ => ((r as u64) << 32) | i as u64,
    };
    let expr = [0, 0, 0, bits as u32, (bits >> 32) as u32];
    let mut code = [255; 10];
    let locals = r & 65535;
    assert_eq!(
        cl_sharing_subject(
            i.into(),
            i,
            i,
            locals,
            NONE,
            &expr,
            &[],
            &[],
            &mut [0; 10],
            &mut code
        )
        .unwrap(),
        10
    );
    assert_eq!(code[0], 0);
    assert_eq!(&code[1..9], &bits.to_le_bytes());
    assert_eq!(code[9], 40);
    assert_eq!(
        cl_sharing_subject(
            i.into(),
            i,
            i,
            locals,
            i,
            &expr,
            &[],
            &code,
            &mut [0; 10],
            &mut []
        )
        .unwrap(),
        i
    );
    let triples: Vec<_> = ids
        .iter()
        .enumerate()
        .flat_map(|(j, &x)| [x % 2, x, ids[(j + 1) % 7] % 2])
        .collect();
    let classes = ids.map(|x| (x ^ r) % 3);
    let mut prior = [NONE; 7];
    for exact in [false, true] {
        let eq: &[u32] = if exact { &classes } else { &[] };
        assert_eq!(
            cl_sharing_thunks(i.into(), &triples, eq, &mut [0; 28], &mut prior).unwrap(),
            0
        );
        let mut seen = Vec::new();
        for j in 0..7 {
            let key = &triples[3 * j..3 * j + 3];
            let mut expected = 0;
            for &k in &seen {
                let prev: &[u32] = &triples[3 * k..3 * k + 3];
                if exact && key == prev && classes[k] == classes[j] {
                    expected = NONE;
                    break;
                }
                if key == prev || (exact && key[..2] == prev[..2]) {
                    expected = k as u32 + 1;
                }
            }
            assert_eq!(prior[j], expected);
            if expected != NONE {
                seen.push(j);
            }
        }
    }
    let mut pairs = [0; 7];
    let mut links = [0; 7];
    let mut assigned = [NONE; 7];
    let mut slots = [0; 28];
    let mut left = NONE;
    let mut right = NONE;
    let mut equal = false;
    let mut asked = vec![];
    loop {
        let status = cl_sharing_equality(
            (1u64 << 32) + i as u64,
            i,
            r % 5,
            left,
            right,
            equal,
            &triples,
            &mut slots,
            &mut pairs,
            &mut links,
            &mut assigned,
        )
        .unwrap();
        if status == 3 {
            break;
        }
        assert_eq!(status, 1);
        left = pairs[4] as u32;
        right = pairs[5] as u32;
        assert!(right < left && left < 7 && asked.len() < 21);
        asked.push((left as usize, right as usize));
        equal = (r >> (left * 2)) & 3 == (r >> (right * 2)) & 3;
    }
    let mut expected_pairs = vec![];
    let mut expected_links = [0; 7];
    for j in 0..7 {
        let mut first = j;
        for k in (0..j).rev() {
            if triples[k * 3..k * 3 + 3] != triples[j * 3..j * 3 + 3] {
                continue;
            }
            expected_pairs.push((j, k));
            if (r >> (k * 2)) & 3 == (r >> (j * 2)) & 3 {
                first = assigned[k] as usize;
                break;
            }
        }
        assert_eq!(assigned[j], first as u32);
        expected_links[j] = if first != j {
            NONE
        } else {
            (0..j)
                .rev()
                .find(|&k| {
                    expected_links[k] != NONE
                        && triples[k * 3..k * 3 + 2] == triples[j * 3..j * 3 + 2]
                })
                .map_or(0, |k| 1 + k as u32)
        };
    }
    assert_eq!(asked, expected_pairs);
    assert_eq!(links, expected_links);
    let mut attrs = [NONE; 8];
    let split = r % 8;
    let handle = 1 + i % 3;
    let last = 1 + r % 2;
    let n = cl_components_class_rows(
        i.into(),
        handle,
        &[1, r % 4, split, last, i % 4, 7],
        &ids,
        &mut attrs,
    )
    .unwrap();
    let expected = if last == handle {
        Some((1, &ids[split as usize..]))
    } else if handle == 1 {
        Some((0, &ids[..split as usize]))
    } else {
        None
    };
    if let Some((source, values)) = expected {
        assert_eq!(n as usize, values.len() + 1);
        assert_eq!(attrs[0], source);
        assert_eq!(&attrs[1..n as usize], values);
    } else {
        assert_eq!(n, 0);
    }
    let named = cl_components_named(
        i.into(),
        handle,
        &[1, r % 4, split, last, i % 4, 7],
        &ids,
        &ids[..1],
        &mut attrs,
    )
    .unwrap();
    if let Some((source, values)) = expected {
        let start = if source == 0 { 0 } else { split };
        let filtered: Vec<_> = values
            .iter()
            .enumerate()
            .filter_map(|(j, &v)| (v != ids[0]).then_some(j as u32 + start))
            .collect();
        assert_eq!(named as usize, filtered.len());
        assert_eq!(&attrs[..filtered.len()], filtered);
    } else {
        assert_eq!(named, NONE);
    }
    let m = cl_components_measures(i.into(), handle, &[1, split, 2, 7], &ids, &mut attrs).unwrap();
    let mut stacks = vec![];
    let css = match handle {
        1 => &ids[..split as usize],
        2 => &ids[split as usize..],
        _ => &ids[..0],
    };
    for &v in css {
        if !stacks.contains(&v) {
            stacks.push(v);
        }
    }
    assert_eq!(m as usize, stacks.len() + usize::from(handle <= 2));
    assert_eq!(&attrs[..stacks.len()], stacks);
    let found = cl_components_fonts(
        i.into(),
        handle,
        &[ids[0], 1, 0, ids[1], last, 2],
        &[r % 65536, i % 2],
    )
    .unwrap();
    assert_eq!(
        found,
        if handle == 1 {
            1
        } else if handle == last {
            2
        } else {
            0
        }
    );
    let events: Vec<_> = (0..7).flat_map(|j| [ids[(j + 1) % 7], j as u32]).collect();
    let mut observed = [NONE; 14];
    let n = cl_components_frame_visits(i.into(), &events, &ids, &ids, &mut [0; 28], &mut observed)
        .unwrap();
    let mut seen = BTreeSet::new();
    let mut expected = Vec::new();
    for j in 0..7 {
        let pair = [ids[(j + 1) % 7], ids[j]];
        if seen.insert(pair) {
            expected.extend(pair);
        }
    }
    assert_eq!(&observed[..n as usize * 2], expected);
    let mut free = [9; 5];
    let mut scoped = [NONE; 6];
    let depth = i % 4;
    let tag = 1 + r % 11;
    let index = if (8..=10).contains(&tag) {
        r % (depth + 1)
    } else {
        i
    };
    for owner in [false, true] {
        let events = [1, 0, 0, 0, 0, 0, 2, 0, 0, 0, 0, 0];
        assert_eq!(
            cl_sharing_scope(
                1,
                depth,
                owner,
                &[tag, index, 0],
                &events,
                &mut [0; 27],
                &mut [0; 8],
                &mut scoped
            )
            .unwrap(),
            1
        );
    }
    assert_eq!(scoped, [0, 0, tag, index, tag, index]);
    let mut walk = [NONE; 2];
    let shape = [13, 1, 0, 0, 4, 0, 0, 1, 13, 1, 2, 2, 7, 0, 2, 3];
    assert_eq!(
        cl_components_forest(1, i, &shape, &[ids[1], 0], &ids[..3], &mut free, &mut walk).unwrap(),
        2
    );
    assert_eq!(walk, [1, 3]);
    let mut want = [0; 5];
    want[ids[0] as usize] = 1;
    if ids[2] != ids[1] {
        want[ids[2] as usize] = 1;
    }
    assert_eq!(free, want);
    let mut refs = [NONE; 6];
    let tree = [0, 0, 0, 0, 1, 1, ids[0], 1, 1, 1, ids[0], 1];
    let hidden = ids[0] == ids[1];
    let derives = i % 2 == 1;
    let n = cl_components_visits(i.into(), &tree, &ids[1..2], derives, &mut refs).unwrap();
    assert_eq!(n, if hidden && !derives { 1 } else { 2 });
    assert_eq!(
        &refs[..3],
        &[ids[0], if hidden && derives { NONE } else { 0 }, 0]
    );
    if n == 2 {
        assert_eq!(&refs[3..], &[ids[0], 0, 0]);
    }
    let input: Vec<_> = ids.iter().flat_map(|&id| [id, r, i]).collect();
    let mut sites = [NONE; 21];
    assert_eq!(
        cl_components_places(i.into(), r % 5, &input, &mut [0; 28], &mut sites).unwrap(),
        0
    );
    let mut places = Vec::new();
    for (&id, row) in ids.iter().zip(sites.chunks_exact(3)) {
        if !places.contains(&id) {
            places.push(id);
        }
        assert_eq!(
            row,
            &[places.iter().position(|&x| x == id).unwrap() as u32, r, i]
        );
    }
    let split = (r % 8) as usize;
    let mut starts = [NONE; 6];
    let mut order = [NONE; 7];
    assert_eq!(
        cl_components_groups(&ids, &mut starts, &mut order).unwrap(),
        0
    );
    let mut expected: Vec<_> = (0..7u32).collect();
    expected.sort_by_key(|&j| ids[j as usize]);
    assert_eq!(order.as_slice(), expected);
    let mut body = [NONE; 5];
    assert_eq!(
        cl_components_mark(&ids, split as u32, &mut body).unwrap(),
        0
    );
    for id in 0..5 {
        assert_eq!(body[id], ids[split..].contains(&(id as u32)) as u32);
        assert_eq!(
            starts[id],
            ids.iter().filter(|&&k| k < id as u32).count() as u32
        );
    }
    for first in [false, true] {
        let mut index = [NONE; 5];
        assert_eq!(
            cl_components_link(&ids, split as u32, first, &mut index, &mut order).unwrap(),
            0
        );
        for (&key, &actual) in ids[split..].iter().zip(&order) {
            let hit = if first {
                ids[..split].iter().position(|&x| x == key)
            } else {
                ids[..split].iter().rposition(|&x| x == key)
            };
            assert_eq!(actual, hit.map_or(0, |x| x as u32 + 1));
        }
    }
    let triples: Vec<_> = ids
        .iter()
        .enumerate()
        .map(|(j, &k)| [k, j as u32, r])
        .collect();
    let mut sorted = triples.clone();
    sorted[..split].sort_by_key(|x| x[0]);
    sorted[split..].sort_by_key(|x| x[0]);
    let mut result = [0; 21];
    assert_eq!(
        cl_components_ordered(
            &[0, split as u32, 1, 7],
            &triples.concat(),
            &mut order,
            &mut result
        )
        .unwrap(),
        0
    );
    assert_eq!(result.as_slice(), sorted.concat());

    let owners: Vec<_> = ids
        .iter()
        .enumerate()
        .map(|(j, &k)| [(r >> j) % 3, k, (r >> (j + 1)) & 255])
        .collect();
    let arms: BTreeSet<_> = owners.iter().filter(|a| a[0] == 2).map(|a| a[1]).collect();
    let mut registry = [0; 8];
    let count = cl_sharing_registry(
        &owners.concat(),
        &triples.concat(),
        &mut order,
        &mut registry,
    )
    .unwrap();
    assert_eq!(registry[0], r);
    assert_eq!(
        &registry[1..count as usize],
        arms.iter().copied().collect::<Vec<_>>()
    );
    let routes: Vec<_> = arms.iter().flat_map(|&tag| [tag, i]).collect();
    assert_eq!(
        cl_sharing_route(&routes, ids[1], r).unwrap(),
        if arms.contains(&ids[1]) { i } else { r }
    );
    assert_eq!(
        cl_sharing_alias(&owners.concat(), 0, 3, true).unwrap(),
        owners[0] == owners[3]
    );

    let runs = [
        &ids[..split],
        &ids[split..],
        &ids[..split],
        &ids[..1],
        &ids[3..4],
    ];
    let mut size = 0;
    let ends = runs.map(|run| {
        size += run.len() as u32;
        size
    });
    assert_eq!(
        cl_components_type_ids(&runs.concat(), &ends, &mut order).unwrap(),
        0
    );
    let roots = runs.concat();
    let mut values = [0; 15];
    assert_eq!(
        cl_components_shapes(
            1,
            &[1, 5, 0, 3, 0, 0, 0, 4, 0, 0, 0, 5, 0, 0, 0, 6, 0, 0, 0, 12, 0, 0, 0],
            &[0, 1, 1, 1, 2, 1, 3, 1, 4, 0],
            &roots,
            &ends,
            &mut [0; 16],
            &mut [0; 5],
            &mut values
        )
        .unwrap(),
        0
    );
    for (run, row) in runs.iter().zip(values.chunks_exact(3)) {
        let first = runs.iter().position(|x| x == run).unwrap() as u32;
        let single = if run.len() == 1 { run[0] } else { NONE };
        assert_eq!(row, [first, single, u32::from(single < 4)]);
    }
    for (run, &actual) in runs.iter().zip(&order) {
        assert_eq!(actual, runs.iter().position(|x| x == run).unwrap() as u32);
    }

    let mut headers = [0; 42];
    let mut index = BTreeMap::new();
    let mut origins = vec![0, 1, 2];
    for j in 0..3 {
        index.insert(ids[j], j as u32);
        headers[14 * j] = ids[j];
        headers[14 * j + 1] = (r >> j) & 1;
        headers[14 * j + 2 + j] = i % 3;
        headers[14 * j + 13] = [1, 3, 7][j];
    }
    let mut edges = vec![];
    let mut vertices = vec![];
    let mut events = ids;
    let mut begin = 0;
    for j in 0..3 {
        let end = headers[14 * j + 13] as usize;
        let mut flags = 1 + 2 * headers[14 * j + 1] + 4 * u32::from(i % 3 != 0);
        for t in begin..end {
            if r & (1 << t) != 0 {
                events[t] = NONE;
                flags |= 8;
                continue;
            }
            edges.push(*index.entry(events[t]).or_insert_with(|| {
                origins.push(3 + t as u32);
                origins.len() as u32 - 1
            }));
        }
        vertices.extend([flags, edges.len() as u32]);
        begin = end;
    }
    for _ in 3..origins.len() {
        vertices.extend([0, edges.len() as u32]);
    }
    let mut dest = [NONE; 20];
    let mut names = [NONE; 10];
    let n = cl_components_vertices(
        &headers,
        &events,
        &mut [0; 5],
        &mut dest,
        &mut order,
        &mut names,
    )
    .unwrap() as usize;
    assert_eq!(&names[..n], origins);
    assert_eq!(&dest[..2 * n], vertices);
    assert_eq!(&order[..edges.len()], edges);
}
