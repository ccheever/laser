use super::*;
use exact_store_api::{Bound, Refusal};
#[cfg(test)]
use rawtable::{Pages, Ref, Sums, Table, PAGE};
use std::collections::HashMap;
#[cfg(not(test))]
use web::parts::table::{Pages, Ref, Sums, Table, PAGE};
use web::parts::Part;
#[cfg(test)]
use web::parts::Seed;
type Key = [u8; 9];
include!(env!("SW_TABLE"));

fn words(p: &Part) -> [u64; 11] {
    [
        p.file.into(),
        p.offset,
        p.checksum.into(),
        p.length.into(),
        p.rows,
        p.deletes,
        p.stretch,
        p.leading_deletes,
        p.trailing_deletes,
        p.values,
        p.named,
    ]
}

fn page_cases() {
    let mut i = 0;
    for n in [1, 41, 42] {
        let list = parts(n);
        let mut table = Table::new(Memory::default());
        let root = table.rewrite(None, &[], &list).unwrap().unwrap();
        let mut pages = table.pages.pages.into_iter().collect::<Vec<_>>();
        pages.sort_by_key(|p| p.0);
        let mut pos = 0;
        for (_, page) in pages {
            let count = u16::from_le_bytes(page[2..4].try_into().unwrap()) as usize;
            let (total, entries) = if page[0] == 0 {
                let b = list[pos..pos + count]
                    .iter()
                    .flat_map(words)
                    .flat_map(u64::to_le_bytes)
                    .collect::<Vec<_>>();
                pos += count;
                (n * 98, b)
            } else {
                (count as u64 * 83, vec![])
            };
            codecs::case("table", i);
            println!(
                "\treturn sw_test_table(page: {}, entries: {}, total: {total}, rows: {}, key_width: {})",
                literal(&page),
                literal(&entries),
                if page[0]==0 {list.len()} else {count},list[0].first.len()
            );
            i += 1;
        }
        assert_eq!(pos, n as usize);
        assert_eq!(root.file, 7);
    }
}

fn refusals() {
    let list = parts(41);
    let mut table = Table::new(Memory::default());
    let root = table.rewrite(None, &[], &list).unwrap().unwrap();
    let good = table.pages.pages[&root.offset].clone();
    for (i, (at, n, seal)) in [
        (2048, 1, false),
        (0, 33, true),
        (2, 255, true),
        (60, 255, true),
        (61, 255, true),
        (4095, 1, false),
    ]
    .into_iter()
    .enumerate()
    {
        let mut page = good.clone();
        if at == 0 {
            page.fill(0);
        }
        page[at] ^= n;
        let sum = format::checksum(&[&page[..4092]]);
        let mut at = root;
        if seal {
            at.checksum = sum;
            page[4092..].copy_from_slice(&sum.to_le_bytes());
        }
        table.pages.pages.insert(at.offset, page.clone());
        let error = table.sums(at).unwrap_err();
        let bad_sum = matches!(error,Refusal::CannotRecover(ref text) if text=="a part table page fails its checksum");
        if !bad_sum {
            assert_eq!(
                error,
                Refusal::CannotRecover("a part table page is malformed".into())
            );
        }
        codecs::case("pagerefusal", i);
        println!("\tlet page={}\n\tvar h: FixedArray[u64, 10]=fixed_new()\n\tvar f: FixedArray[u64, 810]=fixed_new()",literal(&page));
        println!(
            "\tif not sw_table_check(page:, sum: {sum}, expected: {}): return {bad_sum}",
            at.checksum
        );
        println!("\treturn not {bad_sum} and not sw_table_decode(page:, edit h: h.as_mut_slice(), edit records: f.as_mut_slice())");
    }
}

fn searches() {
    let parts = parts(8);
    let children = parts
        .iter()
        .map(|p| Child {
            key: p.first.clone(),
        })
        .collect::<Vec<_>>();
    let mut i = 0;
    for n in [0, 1, 9, 10, 19, 23, 70, 79, 80] {
        let k = key(1, n);
        for included in [false, true] {
            let bound = if included {
                Bound::Included(&k[..])
            } else {
                Bound::Excluded(&k[..])
            };
            for reverse in [false, true] {
                for inner in [false, true] {
                    let want = if inner {
                        starting_child(&children, bound, reverse)
                    } else {
                        starting_part(&parts, bound, reverse)
                    };
                    let keys = parts
                        .iter()
                        .flat_map(|p| if inner || reverse { &p.first } else { &p.last })
                        .copied()
                        .collect::<Vec<_>>();
                    let inclusive = if reverse {
                        included
                    } else {
                        inner || !included
                    };
                    codecs::case("search", i);
                    println!("\tif sw_tree_inclusive(inner: {inner}, reverse: {reverse}, included: {included})!={inclusive}: return false");
                    println!("\treturn sw_test_search(keys: {}, key: {}, inclusive: {inclusive}, inner: {inner}, reverse: {reverse})=={want}",literal(&keys),literal(&k));
                    i += 1;
                }
            }
        }
        let mut table = Table::new(Memory::default());
        let root = table.rewrite(None, &[], &parts).unwrap().unwrap();
        let hit = table.lookup(root, &k).unwrap();
        codecs::case("covers", n as usize);
        let last = &parts[((n / 10) as usize).min(parts.len() - 1)].last;
        println!(
            "\treturn sw_table_covers(key: {}, last: {})=={}",
            literal(&k),
            literal(last),
            hit.is_some()
        );
    }
}

pub fn tests() {
    stretch();
    page_cases();
    refusals();
    searches();
    for (i, (a, b)) in [(0, 0), (1, 0), (2, 1), (32, 32)].into_iter().enumerate() {
        codecs::case("level", i);
        println!(
            "\treturn sw_table_level(level: {a}, expected: {b})=={}",
            a == b
        );
    }
}

fn stretch() {
    let summary = |s: Sums| {
        [
            s.bytes,
            s.rows,
            s.deletes,
            s.stretch,
            s.leading_deletes,
            s.trailing_deletes,
            s.values,
        ]
    };
    let span = |n: u64, l: u64, r: u64| Sums {
        bytes: 17 * n,
        rows: n,
        deletes: (l + r).min(n),
        stretch: l.max(r),
        leading_deletes: l,
        trailing_deletes: r,
        values: n,
    };
    for (i, (a, b)) in [
        (span(8, 1, 3), span(9, 4, 0)),
        (span(6, 6, 6), span(7, 4, 1)),
        (span(12, 1, 5), span(4, 4, 4)),
        (span(3, 3, 3), span(5, 5, 5)),
        (span(1, 0, 0), span(7, 5, 1)),
    ]
    .into_iter()
    .enumerate()
    {
        let mut sum = a;
        sum.add(b);
        codecs::case("stretch", i);
        println!(
            "\tvar a: FixedArray[u64, 7]=fixed_new()\n\tvar b: FixedArray[u64, 7]=fixed_new()"
        );
        for (j, n) in summary(a).into_iter().enumerate() {
            println!("\ta[{j}]={n}");
        }
        for (j, n) in summary(b).into_iter().enumerate() {
            println!("\tb[{j}]={n}");
        }
        println!("\tif not sw_table_add(edit sums: a.as_mut_slice(), other: b.as_slice(), within: false): return false");
        for (j, n) in summary(sum).into_iter().enumerate() {
            println!("\tif a[{j}]!={n}: return false");
        }
        println!("\treturn true");
    }
}

pub fn traversal() {
    for (j, n) in [1, 41, 42, 82, 123, 128].into_iter().enumerate() {
        let mut table = Table::new(Memory::default());
        let root = table.rewrite(None, &[], &parts(n)).unwrap().unwrap();
        let data = &table.pages.pages;
        let counts: Vec<u8> = (1..=data.len())
            .map(|i| data[&((i * PAGE) as u64)][2])
            .collect();
        let page_indices = |reads: &[u64]| {
            reads
                .iter()
                .map(|pos| (pos / PAGE as u64 - 1) as u8)
                .collect::<Vec<_>>()
        };
        let list = table.parts(root).unwrap();
        let ids: Vec<u8> = list.iter().map(|p| (p.offset >> 18) as u8).collect();
        codecs::case("walkparts", j);
        println!(
            "\treturn sw_test_walk(counts: {}, reads: {}, parts: {}, pages: false)",
            literal(&counts),
            literal(&page_indices(&table.pages.reads)),
            literal(&ids)
        );
        table.pages.reads.clear();
        let refs = table.pages(root).unwrap();
        assert_eq!(
            refs.iter().map(|r| r.offset).collect::<Vec<_>>(),
            table.pages.reads
        );
        codecs::case("walkpages", j);
        println!(
            "\treturn sw_test_walk(counts: {}, reads: {}, parts: b\"\", pages: true)",
            literal(&counts),
            literal(&page_indices(&table.pages.reads))
        );
    }
    codecs::case("walkrefusal", 0);
    println!("\tvar c: FixedArray[u32, 4]=fixed_new()\n\tvar path: FixedArray[u32, 99]=fixed_new()\n\tc[3]=SW_NONE");
    for expected in [1, 2, 5] {
        println!("\tif sw_tree_walk(edit c: c.as_mut_slice(), edit path: path.as_mut_slice(), level: 1, count: 1, start: 0, reverse: false, pages: false, moving: false)!={expected}: return false");
    }
    println!("\treturn true");
    for (i, (remove, add)) in [
        (vec![], vec![]),
        (vec![2, 6], vec![3, 4, 7]),
        (vec![2, 4, 6], vec![]),
        (vec![], vec![1, 8]),
        (vec![0], vec![]),
        (vec![2, 2], vec![2]),
        (vec![2, 4], vec![2, 4]),
    ]
    .into_iter()
    .enumerate()
    {
        let old = vec![2, 4, 6];
        let descriptors = |keys: &[u8]| {
            keys.iter()
                .map(|&n| Part {
                    first: vec![n],
                    last: vec![n],
                    ..Default::default()
                })
                .collect::<Vec<_>>()
        };
        let mut t = Table::new(Memory::default());
        let root = t.rewrite(None, &[], &descriptors(&old)).unwrap();
        let result = t.rewrite(
            root,
            &remove.iter().map(|&n| vec![n]).collect::<Vec<_>>(),
            &descriptors(&add),
        );
        let bad = result.is_err();
        let list = match result {
            Ok(Some(root)) => t.parts(root).unwrap().iter().map(|p| p.first[0]).collect(),
            Ok(None) => vec![],
            Err(e) => {
                assert_eq!(
                    e,
                    Refusal::CannotRecover(
                        "a part table edit removes a part the table does not list".into()
                    )
                );
                vec![]
            }
        };
        let padded = |mut v: Vec<u8>| {
            v.push(0);
            literal(&v)
        };
        codecs::case("leafmerge", i);
        println!(
            "\treturn sw_test_tree_leaf(old: {}, removed: {}, added: {}, want: {}, bad: {bad})",
            padded(old),
            padded(remove),
            padded(add),
            literal(&list)
        );
    }
}

#[cfg(test)]
pub fn paths() {
    frame_vectors();
    use web::parts::Seed;
    let list = parts(123);
    for (j, (index, moving, whole)) in [
        (0, false, false),
        (40, false, false),
        (41, false, false),
        (82, false, false),
        (122, false, false),
        (255, false, false),
        (255, true, false),
        (255, false, true),
    ]
    .into_iter()
    .enumerate()
    {
        let mut table = Table::new(Memory::default());
        let root = table.rewrite(None, &[], &list).unwrap();
        if whole {
            table.seed = Seed::WholeTable;
        }
        if moving {
            table.moving = Some(7);
        }
        let insert = list.get(index..index + 1).unwrap_or_default();
        let remove: Vec<_> = insert.iter().map(|p| p.first.clone()).collect();
        table.rewrite(root, &remove, insert).unwrap();
        let touched = table.pages.reads[1..]
            .iter()
            .map(|n| (n / PAGE as u64 - 1) as u8)
            .collect::<Vec<_>>();
        codecs::case("treeedit", j);
        println!("\treturn sw_test_tree_edit(key: {index}, moving: {moving}, whole: {whole}, expected: {})",literal(&touched));
    }
    for (j, (index, seed)) in [
        (0, Seed::None),
        (41, Seed::None),
        (122, Seed::None),
        (122, Seed::ScanLeaves),
        (41, Seed::NextAtBoundary),
    ]
    .into_iter()
    .enumerate()
    {
        let mut table = Table::new(Memory::default());
        let root = table.rewrite(None, &[], &list).unwrap().unwrap();
        table.seed = seed;
        let found = table.lookup(root, &list[index].first).unwrap();
        let trace = table.pages.reads;
        codecs::case("treepoint", j);
        println!("\tvar c: FixedArray[u32, 4]=fixed_new()");
        for (i, offset) in trace[1..].iter().enumerate() {
            let op = if i + 2 == trace.len() { 3 } else { 2 };
            println!("\tif sw_tree_lookup(edit c: c.as_mut_slice(), level: 1, below: {}, scan: {})!={op} or c[0]!={} or c[1]!=0: return false",index/41+1,seed==Seed::ScanLeaves,offset/PAGE as u64-1);
        }
        let below = if found.is_some() { index % 41 + 1 } else { 0 };
        println!(
            "\tif sw_tree_before(inner: false, boundary: {})!={}: return false",
            seed == Seed::NextAtBoundary,
            found.is_some()
        );
        println!("\tif sw_tree_lookup(edit c: c.as_mut_slice(), level: 0, below: {below}, scan: false)!={}: return false",u8::from(found.is_some()));
        if let Some(part) = found {
            println!("\treturn c[0]=={}", (part.offset >> 18) % 41);
        } else {
            println!("\treturn true");
        }
    }
    let parts: Vec<Part> = [4, 12, 25]
        .into_iter()
        .map(|n| Part {
            first: vec![n],
            last: vec![n + 3],
            ..Default::default()
        })
        .collect();
    for (i, requests) in [
        vec![],
        vec![0, 1, 2],
        vec![8, 9, 10, 16, 24, 29, 30],
        vec![4, 4, 7, 9, 11, 12, 13, 16, 19, 25, 26, 28, 29],
    ]
    .into_iter()
    .enumerate()
    {
        let mut keys = requests
            .iter()
            .enumerate()
            .map(|(i, k)| (std::slice::from_ref(k), i))
            .collect::<Vec<_>>();
        let mut want = Vec::new();
        groups(&parts, &mut keys, |part, group| {
            let index = parts.iter().position(|p| p == part).unwrap();
            want.extend([
                index as u8,
                group[0].1 as u8,
                (group[0].1 + group.len()) as u8,
            ]);
            Ok(())
        })
        .unwrap();
        codecs::case("leafgroups", i);
        println!("\treturn sw_test_groups(inner: false, first: b\"\\x04\\x0c\\x19\", last: b\"\\x07\\x0f\\x1c\", keys: {}, want: {})",literal(&requests),literal(&want));
    }
    let mut table = Table::new(Memory::default());
    let root = table.rewrite(None, &[], &list).unwrap().unwrap();
    let mut wanted: Vec<u8> = Vec::new();
    let keys = vec![0, 1, 40, 41, 41, 42, 81, 82, 120];
    for (i, &n) in keys.iter().enumerate() {
        let _ = table.lookup(root, &list[n as usize].first).unwrap();
        let child = (table.pages.reads.last().unwrap() / PAGE as u64 - 1) as u8;
        if wanted.len() < 3 || wanted[wanted.len() - 3] != child {
            wanted.extend([child, i as u8, 0]);
        }
        *wanted.last_mut().unwrap() = (i + 1) as u8;
    }
    codecs::case("innergroups", 0);
    println!("\treturn sw_test_groups(inner: true, first: b\"\\x00\\x29\\x52\", last: b\"\", keys: {}, want: {})",literal(&keys),literal(&wanted));
}

pub fn estimates() {
    use std::mem::size_of;
    let mut t = Table::new(Memory::default());
    let root = t.rewrite(None, &[], &parts(123)).unwrap().unwrap();
    let mut pending = Vec::new();
    let top = rawtable::Decoded::written(&t.pages.pages[&root.offset], root.checksum).unwrap();
    top.push_children(&mut pending);
    codecs::case("resident", 0);
    for (i, (r, level)) in pending.iter().enumerate() {
        let index = r.offset / PAGE as u64 - 1;
        println!(
            "\tif sw_tree_push(i: {i}, count: {}, level: {})!={index}: return false",
            pending.len(),
            level.unwrap() + 1
        );
    }
    println!("\tvar projected: u64=0\n\tfor i in 0..<41: projected=sw_table_keys(prior: projected, first: 9, last: 9, inner: false)");
    let at = pending[0].0;
    let child = rawtable::Decoded::written(&t.pages.pages[&at.offset], at.checksum).unwrap();
    for checksum in [at.checksum, at.checksum ^ 1] {
        let accepted = child.matches(rawtable::Ref { checksum, ..at }).is_ok();
        println!(
            "\tif sw_tree_matches(sum: {}, expected: {checksum})!={accepted}: return false",
            at.checksum
        );
    }
    println!(
        "\treturn sw_tree_resident(base: {}, word: {}, cap: 41, width: {}, keys: projected)=={}",
        size_of::<rawtable::Decoded>(),
        size_of::<usize>(),
        size_of::<Part>(),
        child.bytes()
    );
    codecs::case("raise", 0);
    for n in [0, 1, 42, 123] {
        let mut t = Table::new(Memory::default());
        let root = t.rewrite(None, &[], &parts(n)).unwrap();
        let pages = t.pages.pages.values().filter(|p| p[0] == 0).count();
        let expected = root.map_or(u32::MAX, |r| t.pages.pages[&r.offset][0] as u32);
        println!("\tif sw_tree_raise(level: 0, pages: {pages})!={expected}: return false");
    }
    println!("\treturn true");
    for (j, moving) in [None, Some(7), Some(8)].into_iter().enumerate() {
        let mut t = Table::new(Memory::default());
        let root = t.rewrite(None, &[], &parts(123)).unwrap();
        t.moving = moving;
        let before = t.pages.writes;
        t.rewrite(root, &[], &[]).unwrap();
        let mode = if t.pages.writes - before > 1 {
            1
        } else if t.pages.reads.len() > 1 {
            2
        } else {
            0
        };
        codecs::case("moving", j);
        println!(
            "\treturn sw_tree_visit_file(moving: {}, file: 7)=={mode}",
            moving.map_or(u64::MAX, u64::from)
        );
    }
}

#[cfg(test)]
include!("frame_vectors.rs");
