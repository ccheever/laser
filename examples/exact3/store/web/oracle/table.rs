use super::*;
use exact_store_api::{Bound, Refusal};
use std::collections::HashMap;
use web::parts::{
    table::{Pages, Ref, Sums, Table, PAGE},
    Part,
};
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
                "\treturn sw_test_table(page: {}, entries: {}, total: {total})",
                literal(&page),
                literal(&entries)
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
