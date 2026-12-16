// Reproducible differentials against the private-method accessors in the
// reference crate. No generated answers are used to implement the adapter.
mod generated {
    use cl_abi::*;
    use exact_core::layout_seam::LayoutKind;
    use exact_core_layout::{copy_trace, option_case, poll_trace, reservation_trace};
    const SEED: u64 = 0xd05f_134c_27a8_9eb1;
    fn draw(s: &mut u64) -> u32 {
        *s ^= *s << 13;
        *s ^= *s >> 7;
        *s ^= *s << 17;
        *s as u32
    }
    fn section_checks() -> usize {
        let mut seed = SEED;
        for i in 0..4096 {
            let mut items = vec![];
            let mut src = vec![];
            for _ in 0..i%19 {
                let kind = 16+draw(&mut seed)%5;
                let children = if (17..=19).contains(&kind) {draw(&mut seed)%4} else {0};
                src.push(kind | children<<8);
                items.push(ClSection{kind,children,slot:items.len() as u32+2,generation:0});
                for _ in 0..children {
                    items.push(ClSection{kind:20,children:0,slot:items.len() as u32+2,generation:0});
                }
            }
            let mut plan=vec![0;items.len()*3+4];
            let n=cl_order(15,items.len() as u32,&items,&mut plan).unwrap();
            let mut words=plan[..n as usize].iter().copied();
            let mut got=vec![];
            let mut y=0;
            let count=words.next().unwrap();
            for cap in words.by_ref().take(count as usize) {
                got.extend([items[cap as usize].slot,y,1]);
                y+=1;
            }
            while let Some(group)=words.next() {
                let len=words.next().unwrap();
                if group!=u32::MAX {got.extend([items[group as usize].slot,y,len]);}
                for index in words.by_ref().take(len as usize) {
                    got.extend([items[index as usize].slot,y,1]);
                    y+=1;
                }
            }
            assert_eq!(got,exact_core_layout::section_order(&src),"{i} {src:?}");
        }
        4096
    }
    fn size_checks() -> usize {
        let mut seed=SEED;
        let mut model=exact_core_layout::size_driver();
        let mut table=sizes::host::Session::new(1).unwrap();
        table.create(0).unwrap();
        let edges=[0,0x80000000,0x7f800000,0xff800000,0x7fc00001,1,0x7f7fffff,0xbf800000,0x3f800000];
        for i in 0..1_000_000 {
            let x=draw(&mut seed);
            let slot=x%33;
            let node=if slot==0 {0} else {1+(x>>9)%3};
            let op=match x>>26 {0=>3,1=>4,2..=5=>2,_=>1};
            let kind=if x&256==0 {(x>>15)%35} else {[2,5,12,14,23,26][(x as usize>>15)%6]};
            let present=x&64!=0;
            let w=if i<90_000 {edges[i%9]} else {draw(&mut seed)};
            let h=if i<90_000 {edges[(i/9)%9]} else {draw(&mut seed)};
            let expected=model(op,slot,node,kind,present,w,h);
            let code=table.step(0,op,true,slot,9,node,kind,present,w,h).unwrap();
            let pair=table.step(0,0,false,slot,9,0,0,false,0,0).unwrap();
            let state=table.step(0,5,false,0,0,0,0,false,0,0).unwrap();
            assert_eq!((code,pair,state),expected,"{i} {op} {slot} {node} {kind} {present} {w:x} {h:x}");
        }
        1_000_000
    }
    fn line_checks() -> usize {
        let mut seed = SEED;
        let mut owner = lines::host::Session::new(2).unwrap();
        owner.create(1).unwrap();
        owner.step(1, 1, false, 1, 2, 3).unwrap();
        for round in 0..1000 {
            owner.create(0).unwrap();
            assert_eq!(owner.step(0, 5, false, 0, 0, 0).unwrap(), 0);
            let mut reference = exact_core_layout::line_driver();
            for i in 0..1000 {
                let x = draw(&mut seed);
                let slot = match x % 32 { 0 => u32::MAX, s => s };
                let gen = match (x >> 6) % 4 { 3 => u32::MAX, g => g };
                let line = match (x >> 8) % 8 { 0 => 0, 1 => u32::MAX, _ => draw(&mut seed) };
                let op = match (x >> 13) & 15 { 0 => 3, 1 => 4, 2..=5 => 2, 6..=9 => 0, _ => 1 };
                let txn = i >= 25;
                let expected = reference(op, txn, slot, gen, line);
                let result = owner.step(0, op, txn, slot, gen, line).unwrap();
                if op < 3 {assert_eq!(result,expected,"{round} {i}");}
                assert_eq!(owner.step(0, 0, false, slot, gen, 0).unwrap(),expected,"{round} {i}");
            }
            owner.destroy(0).unwrap();
            assert_eq!(owner.step(1, 0, false, 1, 2, 0).unwrap(),(1<<32)|3);
        }
        1_000_000
    }
    fn check_copy(value: &str, grid: bool) {
        let b = value.as_bytes();
        let mut hist = vec![0; cl_hist_words(b.len() as u32).unwrap() as usize];
        let mut part = [0; 4096];
        let mut state = [0; 6];
        let mut trace = vec![];
        let expected = copy_trace(value, grid);
        let total = b.len() as u64;
        let slots = cl_window_slots(total).unwrap() as usize;
        let mut keys = vec![0; slots];
        let mut totals = vec![0; slots];
        let mut wide = [0; 6];
        let mut other = [0; 4096];
        loop {
            let start = state[0] as usize;
            let status = cl_copy_edit(b, grid, &mut state, &mut hist, &mut part).unwrap();
            assert!(status <= 1 && trace.len() < expected.len());
            let end = state[0] as usize;
            assert_eq!(&b[start..end], &part[..end - start]);
            let actual = cl_copy_window(
                &b[start..b.len().min(start + 4097)],
                total,
                grid,
                &mut wide,
                &mut keys,
                &mut totals,
                &mut other,
            )
            .unwrap();
            assert_eq!(actual, status);
            assert_eq!(wide, state.map(u64::from));
            assert_eq!(&other[..end - start], &b[start..end]);
            for i in 0..state[4] as usize {
                assert_eq!(
                    (keys[i], totals[i]),
                    (hist[2 * i] as u64, hist[2 * i + 1] as u64)
                );
            }
            trace.extend([status, state[0], state[5]]);
            if status == 1 {
                break;
            }
        }
        trace.push(state[2]);
        trace.extend(&hist[..2 * state[4] as usize]);
        assert_eq!(trace, expected);
    }
    fn check_poll(v: &str, old: Option<&str>, grid: bool) {
        let b = v.as_bytes();
        let prev = old.unwrap_or("").as_bytes();
        let expected = poll_trace(v, old, grid);
        let mut hist = vec![0; cl_hist_words(b.len() as u32).unwrap() as usize];
        let mut state = [0; 6];
        let mut part = [0; 4096];
        let (mut copying, mut offset) = (false, 0);
        let mut trace = vec![];
        loop {
            assert!(trace.len() < expected.len());
            let r = cl_edit_poll(
                b,
                prev,
                old.is_some(),
                !trace.is_empty(),
                copying,
                true,
                true,
                offset,
            )
            .unwrap();
            let action = r >> 32;
            let mut pos = [offset as u64];
            let start = offset as usize;
            let prior = prev.get(start..).unwrap_or_default();
            let wide = cl_edit_window(
                &b[start..b.len().min(start + 4096)],
                &prior[..prior.len().min(4096)],
                b.len() as u64,
                prev.len() as u64,
                old.is_some(),
                !trace.is_empty(),
                copying,
                true,
                true,
                &mut pos,
            )
            .unwrap();
            assert_eq!(action, wide as u64);
            offset = r as u32;
            assert_eq!(offset as u64, pos[0]);
            assert!(action <= 6);
            copying |= action >= 3;
            let mut status = if action == 1 || action == 2 {
                action as u32
            } else {
                0
            };
            if action == 3 || action >= 5 {
                let done =
                    cl_copy_edit(b, grid && action != 3, &mut state, &mut hist, &mut part).unwrap();
                assert!(done < 2);
                if done == 1 {
                    status = 2
                }
            }
            trace.extend(match status {
                0 => [0, offset, if copying { state[0] + 1 } else { 0 }],
                1 => [1, 0, 0],
                _ => [2, state[0], state[5]],
            });
            if status != 0 {
                break;
            }
        }
        assert_eq!(trace, expected);
    }
    fn labels(i: u32, v: &str, other: &str) {
        let title = if i & 1 == 0 { "" } else { v };
        let current = match i % 3 {
            0 => other,
            1 => v,
            _ => "none",
        };
        let items = [(true, title, other), (false, "", ""), (true, other, "")];
        let count = if i % 31 == 0 { 0 } else { 1 + i as usize % 3 };
        let expected = option_case(LayoutKind::Select, true, true, current, &items[..count]);
        // Force byte windows through the middle of UTF-8 scalars.
        let mut wide=vec![1];
        let mut state=[0];
        let mut chunk=[0;8];
        let mut feed=|finish:bool,a:&str,b:&str| {
            let total=if finish {current.len()} else {a.len().max(b.len())}.max(1);
            for pos in (0..total).step_by(7) {
                let range=|s:&str|pos.min(s.len())..(pos+7).min(s.len());
                let limit=pos+7+usize::from(!finish && pos+7>=total);
                let n=cl_label_chunk(finish,pos+7>=total,!a.is_empty(),!b.is_empty(),
                    &a.as_bytes()[range(a)],&b.as_bytes()[range(b)],&current.as_bytes()[pos.min(current.len())..limit.min(current.len())],
                    &mut state,&mut chunk).unwrap();
                wide.extend(chunk[..n as usize].iter().copied().map(u32::from));
            }
        };
        for &(live,a,b) in &items[..count] {if live {feed(false,a,b);}}
        feed(true,"","");
        assert_eq!(wide,expected);
        let mut rows = vec![];
        let mut bytes = vec![];
        for &(live, a, b) in &items[..count] {
            rows.extend([live as u32, a.len() as u32, b.len() as u32]);
            bytes.extend(a.bytes());
            bytes.extend(b.bytes());
        }
        let mut out = vec![0; bytes.len() + current.len() + count];
        let n =
            cl_option_labels(29, true, true, current.as_bytes(), &rows, &bytes, &mut out).unwrap();
        assert_eq!(expected[0], 1);
        assert_eq!(n as usize, expected.len() - 1);
        assert!(out[..n as usize]
            .iter()
            .map(|&x| x as u32)
            .eq(expected[1..].iter().copied()));
    }
    fn reservation(i: u32, v: &str, other: &str) {
        let old = (i % 4 != 0).then_some(if i % 5 == 0 { v } else { other });
        let op = if i % 7 == 0 { i % 2 } else { 2 };
        let text = if op == 2 { v.as_bytes() } else { &[] };
        let mut ops = Vec::new();
        let mut store = Vec::new();
        if let Some(prev) = old {
            ops.extend([7, 2, prev.len() as u32]);
            ops.extend(prev.bytes().map(u32::from));
            for word in [7u32, 0, prev.len() as u32] {
                store.extend(word.to_le_bytes())
            }
            store.extend(prev.bytes());
        }
        ops.extend([7, op, text.len() as u32]);
        ops.extend(text.iter().copied().map(u32::from));
        let reference = reservation_trace(&ops);
        let start = old.map_or(0, |p| 5 + p.len());
        let r = &reference[start..];
        let flags = 168 + 64 * u32::from(old.is_some());
        let action = cl_res_change(
            1,
            flags,
            op,
            old.is_some(),
            old.unwrap_or("").as_bytes(),
            text,
        )
        .unwrap();
        let prev=old.unwrap_or("").as_bytes();
        let total=prev.len().max(text.len()).max(1);
        let mut wide=6;
        for pos in (0..total).step_by(5) {
            let range=|s:&[u8]|pos.min(s.len())..(pos+5).min(s.len());
            wide=cl_res_chunk(1,flags,op,old.is_some(),pos+5>=total,
                &prev[range(prev)],&text[range(text)]).unwrap();
            if wide!=6 {break;}
        }
        assert_eq!(wide,action);
        // Combine the K address and the two in-page offsets. The
        // original slot/generation pair must be recoverable losslessly.
        let generation=i.wrapping_mul(0x9e3779b9);
        let page=cl_res_page(i,generation).unwrap();
        assert_eq!((((page>>18)<<14) as u32 | i&16383,
                    ((page&262143)<<14) as u32 | generation&16383),(i,generation));
        let mut out = vec![0; text.len() + 12];
        let written = cl_reservation_write(&store, 7, 0, 1, flags, op, text, &mut out).unwrap();
        assert_eq!(written >> 32, action as u64);
        assert_eq!(r[0], u32::from(action & 15 == 3));
        assert_eq!(r[1], u32::from(old.is_some() || action & 16 != 0));
        if action != 0 {
            assert_eq!(action & 15, if op == 0 { 1 } else { 3 });
            store = out[..written as u32 as usize].to_vec();
        }
        let loc = cl_reservation_at(&store, 7, 0).unwrap();
        assert_eq!(loc, u64::from(r[2] != 0) << 32);
        if loc != 0 {
            assert_eq!(store.len(), 11 + r[2] as usize);
            assert!(store[12..]
                .iter()
                .map(|&x| x as u32)
                .eq(r[3..r.len() - 2].iter().copied()));
        }
    }
    fn invalid(raw: &[u8]) {
        if std::str::from_utf8(raw).is_ok() {
            return;
        }
        let mut out = [99; 128];
        assert_eq!(
            cl_copy_window(
                raw,
                raw.len() as u64,
                true,
                &mut [0; 6],
                &mut [0; 32],
                &mut [0; 32],
                &mut out
            )
            .unwrap(),
            3
        );
        assert_eq!(
            cl_copy_edit(raw, true, &mut [0; 6], &mut [0; 64], &mut out).unwrap(),
            3
        );
        assert_eq!(
            cl_option_labels(
                29,
                true,
                true,
                b"",
                &[1, raw.len() as u32, 0],
                raw,
                &mut out
            )
            .unwrap(),
            (1 << 32) + 1
        );
        assert_eq!(
            cl_reservation_write(&[], 7, 0, 1, 168, 2, raw, &mut out).unwrap(),
            5 << 32
        );
        assert_eq!(cl_res_change(1, 168, 2, false, b"", raw).unwrap(), 5);
        assert_eq!(out, [99; 128]);
    }
    fn wide_cursor() {
        // Resume at the last byte of a virtual run of 2^32 ASCII letters.
        let n = 1u64 << 32;
        let slots = cl_window_slots(n + 1).unwrap() as usize;
        let mut keys = vec![0; slots];
        let mut totals = vec![0; slots];
        let mut state = [n - 1, n - 1, n - 1, 1, 0, 0];
        let mut part = [0; 2];
        for (data, status) in [(&b"x\n"[..], 0), (&b""[..], 1)] {
            assert_eq!(
                cl_copy_window(
                    data,
                    n + 1,
                    true,
                    &mut state,
                    &mut keys,
                    &mut totals,
                    &mut part
                )
                .unwrap(),
                status
            );
        }
        assert_eq!(part, *b"x\n");
        assert_eq!(state, [n + 1, 0, n, 0, 2, 2]);
        assert_eq!(&keys[..2], &[0, n]);
        assert_eq!(&totals[..2], &[1, 1]);
        // n newlines produce n+1 empty lines, including the trailing one.
        state = [n - 1, 0, 0, 0, 1, 0];
        totals[0] = n - 1;
        assert_eq!(
            cl_copy_window(
                b"\n",
                n,
                true,
                &mut state,
                &mut keys,
                &mut totals,
                &mut part
            )
            .unwrap(),
            0
        );
        assert_eq!(totals[0], n + 1);
    }
    fn deepest_index() -> usize {
        let mut tree = vec![0; 390];
        let mut keys = vec![(0u32, 0u32)];
        for b in 0..32 {
            keys.extend([(1 << b, 0), (0, 1 << b)])
        }
        let mut map = std::collections::BTreeMap::new();
        for &(slot, generation) in &keys {
            let id = cl_res_index(&mut tree, slot, generation, false).unwrap();
            assert!((1..130).contains(&id));
            assert!(!map.values().any(|&n| n == id));
            map.insert((slot, generation), id);
            for &(s, g) in keys.iter().chain(&[(0, 3), (3, 0)]) {
                assert_eq!(
                    cl_res_find(&tree, s, g).unwrap(),
                    map.get(&(s, g)).copied().unwrap_or(0),
                    "deep {s} {g} after {slot} {generation}"
                );
            }
        }
        map.len()
    }
    fn index() -> (usize, usize) {
        let mut tree = vec![];
        let mut copied = 0;
        let mut reference = std::collections::BTreeMap::new();
        let mut seed = SEED;
        let mut count = 0;
        for i in 0..1_000_000u32 {
            let key = if i < 65536 {
                (i, i)
            } else {
                let k = draw(&mut seed) % 65536;
                (k, k)
            };
            let remove = i >= 65536 && draw(&mut seed) % 2 == 0;
            let hit = cl_res_find(&tree, key.0, key.1).unwrap();
            assert_eq!(
                hit,
                reference.get(&key).copied().unwrap_or(0),
                "index {i} {key:?}"
            );
            let id = loop {
                let n = cl_res_index(&mut tree, key.0, key.1, remove).unwrap();
                if n != u32::MAX - 1 {
                    break n;
                }
                copied += tree.len();
                tree.resize(tree.len().max(12) * 2, 0);
            };
            if remove {
                assert_eq!(
                    id,
                    reference.remove(&key).unwrap_or(0),
                    "remove {i} {key:?}"
                );
            } else {
                assert!(id > 0 && id < u32::MAX);
                if let Some(old) = reference.insert(key, id) {
                    assert_eq!(id, old, "update {i} {key:?}")
                }
            }
            assert_eq!(
                cl_res_find(&tree, key.0, key.1).unwrap(),
                reference.get(&key).copied().unwrap_or(0),
                "lookup {i} {key:?}"
            );
            count += 1;
        }
        assert!(copied < tree.len() && tree.len() <= 65536 * 12);
        (count, tree.len() * 4)
    }
    fn tables() -> usize {
        let mut seed = SEED;
        let mut count = 0;
        for _ in 0..4096 {
            let rows = draw(&mut seed) % 15 + 1;
            let mut input = vec![rows];
            for row in 0..rows {
                for _ in 0..draw(&mut seed) % 10 {
                    let col = match draw(&mut seed) % 64 {
                        0 => u32::MAX,
                        1 => 4096,
                        k => k % 7,
                    };
                    input.extend([row, col, draw(&mut seed) % 10]);
                }
            }
            let n = input.len() / 3;
            let mut dst = vec![0; 2 * n + 1];
            assert_eq!(
                cl_form_group(&input, &mut dst, &mut vec![0; n + 1]),
                Ok(0),
                "{input:?}"
            );
            assert_eq!(dst, exact_core_layout::group(&input), "{input:?}");
            count += 1;
        }
        count
    }
    pub fn run() {
        let groups = tables();
        wide_cursor();
        let deep = deepest_index();
        for tag in 2..=255 {
            assert_eq!(
                cl_option_labels(29, true, true, b"", &[tag, 0, 0], b"", &mut []).unwrap(),
                (1 << 32) + 1,
                "label tag {tag}"
            );
            if tag > 2 {
                assert_eq!(
                    cl_res_change(1, 168, tag, false, b"", b"").unwrap(),
                    5,
                    "change tag {tag}"
                );
                assert_eq!(
                    cl_reservation_write(&[], 7, 0, 1, 168, tag, b"", &mut []).unwrap(),
                    5 << 32,
                    "write tag {tag}"
                );
            }
        }
        let mut seed = SEED;
        let mut cases = 0;
        let mut invalids = 0;
        let mut text = String::new();
        for i in 0..1_000_000u32 {
            text.clear();
            let n = draw(&mut seed) % 12;
            for _ in 0..n {
                let x = draw(&mut seed);
                text.push(match x % 13 {
                    0 => '\n',
                    1 => '\r',
                    2 => '\t',
                    3 => ' ',
                    4 => '\0',
                    5 => '\u{a0}',
                    6 => '\u{301}',
                    7 => '🦊',
                    8 => '日',
                    9 => (x >> 8) as u8 as char,
                    _ => char::from_u32((x >> 5) % 0x110000).unwrap_or('x'),
                });
            }
            if i % 19 != 0 {
                text.push_str(&format!("{i:x}"))
            }
            let raw = [i as u8, (i >> 8) as u8, (i >> 16) as u8];
            let other = if i % 3 == 0 { "\r\nあ" } else { "x" };
            let res = std::panic::catch_unwind(|| {
                invalid(&raw);
                labels(i, &text, other);
                reservation(i, &text, other);
                let mut v = text.clone();
                if i % 1024 < 6 {
                    v = "a".repeat([4094, 4095, 4096, 4097, 8191, 8192][i as usize % 1024]) + &v
                }
                let grid = v.is_empty() || i & 1 != 0;
                let mut old = v.clone();
                if i % 4 == 1 {
                    old.push('!')
                }
                if i % 4 == 2 && !old.is_empty() {
                    old.replace_range(..old.chars().next().unwrap().len_utf8(), "!")
                }
                let a = v.as_bytes();
                let b = old.as_bytes();
                let off = if a.len() > 4096 && i & 1 != 0 {
                    4096
                } else {
                    0
                };
                let end = a.len().min(off + 4096);
                let expected = if a.len() != b.len() {
                    2 << 32
                } else if a[off..end] != b[off..end] {
                    (2 << 32) | off as u64
                } else {
                    ((end == a.len()) as u64) << 32 | end as u64
                };
                assert_eq!(cl_compare_edit(a, b, off as u32).unwrap(), expected);
                check_copy(&v, grid);
                check_poll(&v, (i % 4 != 3).then_some(old.as_str()), grid);
            });
            if res.is_err() {
                panic!("seed {SEED:x} at {i}, input {text:?}, other {other:?}, raw {raw:?}")
            }
            cases += 1;
            invalids += usize::from(std::str::from_utf8(&raw).is_err());
        }
        let sections = section_checks();
        let sizes = size_checks();
        let lines = line_checks();
        let (ops, bytes) = index();
        println!("{{\"seed\":\"{SEED:x}\",\"per_entry\":{cases},\"extra_invalid\":{invalids},\"size_operations\":{sizes},\"section_orders\":{sections},\"line_operations\":{lines},\"index_operations\":{ops},\"index_bytes\":{bytes},\"tables\":{groups},\"deep_keys\":{deep}}}");
    }
}
