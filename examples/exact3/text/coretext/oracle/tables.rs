// The check places the two unedited private modules beside this harness.
#![allow(dead_code)]
#[cfg(not(ct_headless))]
use exact_text_coretext::ffi;
#[cfg(ct_headless)]
#[path = "portable_ffi.rs"]
mod ffi;
mod certify;
use certify::*;
use laser_ct::ffi::*;
use std::fs;

fn words(xs: &[u16]) -> Vec<u8> {
    xs.iter().flat_map(|x| x.to_be_bytes()).collect()
}
fn put(v: &mut Vec<u8>, x: u32) {
    v.extend(x.to_le_bytes());
}
fn layout(kind: u16, sub: &[u16]) -> Vec<u8> {
    let mut d = words(&[1, 0, 0, 0, 8 + 2, 1, 4, kind, 0, 1, 8]);
    d.extend(words(sub));
    d
}
fn tables() -> Vec<(u32, Vec<u8>)> {
    let mut l = vec![];
    for (x, y, v) in [
        (40, 41, 0xffe2),
        (40, 3, 0xffe7),
        (3, 40, 5),
        (45, 128, 1),
        (45, 3, 4),
        (0, 65535, 0),
        (64, 63, 9),
    ] {
        let d = words(&[0, 1, 0, 20, 1, 1, 0, 0, 0, x, y, v]);
        if y == 3 {
            l.push((1, d[..10].to_vec()));
        }
        l.push((1, d));
    }
    l.push((
        1,
        words(&[1, 0, 0, 1, 0, 22, 0, 0, 1, 0, 0, 0, 65535, 3, 1]),
    ));
    let mut add = |tag, k, sub: &[u16]| l.push((tag, layout(k, sub)));
    {
        let tag = 2;
        for k in 0..=10 {
            add(tag, k, &[]);
        }
        let context = 7;
        add(tag, context, &[1, 8, 1, 14, 1, 1, 45, 1, 4, 3, 0, 16, 82]);
        add(
            tag,
            context,
            &[2, 12, 18, 2, 0, 26, 1, 1, 3, 1, 64, 1, 2, 1, 4, 2, 0, 1],
        );
        add(
            tag,
            context,
            &[3, 1, 0, 8, 2, 2, 63, 129, 0, 65535, 65535, 1],
        );
        add(
            tag,
            context + 1,
            &[1, 8, 1, 14, 1, 1, 44, 1, 4, 1, 3, 2, 45, 1, 0],
        );
        add(
            tag,
            context + 1,
            &[
                2, 16, 22, 22, 22, 2, 0, 32, 1, 1, 44, 2, 1, 42, 55, 1, 1, 4, 1, 2, 2, 1, 0,
            ],
        );
        add(
            tag,
            context + 1,
            &[3, 1, 14, 1, 20, 1, 26, 1, 1, 45, 1, 1, 256, 1, 1, 65535],
        );
        add(tag, context + 1, &[3, 0, 0, 0]);
        add(tag, context + 2, &[1, context, 0, 8, 3, 1, 0, 8, 1, 1, 45]);
        let mut flagged = layout(context, &[3, 0]);
        flagged[17] = 2;
        l.push((tag, flagged));
        for k in [3, 4, 5, 6] {
            l.push((2, layout(k, &[1, 6, 12, 1, 1, 3, 1, 1, 45])));
        }
        l.push((4, layout(4, &[1, 8, 1, 14, 1, 1, 3, 1, 4, 25, 3, 45, 77])));
        l.push((4, layout(8, &[1, 12, 1, 12, 0, 0, 1, 1, 63])));
    }
    for (tag, d) in l.clone() {
        if tag == 2 && [7, 8, 9].contains(&d[15]) {
            let mut g = d.clone();
            g[15] -= 2;
            if d[15] == 9 && d.len() > 25 {
                g[25] -= 2;
            }
            l.push((4, g));
        }
    }
    for first in [3, 45, 80] {
        l.push((
            2,
            layout(
                2,
                &[1, 12, 1, 0, 1, 18, 1, 1, first, 3, 3, 0, 81, 1, 65535, 0],
            ),
        ));
        l.push((
            2,
            layout(2, &[1, 12, 0, 1, 1, 22, 2, 1, first, first, 0, 1, 3, 1]),
        ));
    }
    for cell in [0, 1] {
        l.push((
            2,
            layout(
                2,
                &[
                    2, 24, 1, 0, 30, 38, 2, 2, 0, 0, cell, 1, 1, 1, 45, 1, 45, 1, 1, 2, 1, 60, 66,
                    1,
                ],
            ),
        ));
    }
    l.push((
        2,
        layout(2, &[2, 16, 0, 0, 22, 30, 0, 0, 1, 1, 3, 1, 85, 1, 1, 2, 0]),
    ));
    // Exact edge probes exposed by kmutate. Each goes through the original
    // private parsers before becoming a portable vector.
    for cov in [0x8000, 0x8001] {
        l.push((1, words(&[1,0,0,1,0,22,cov,0,1,0,0,0,41,42,1])));
    }
    l.push((1, vec![0,1,0,0,0,0,0]));
    l.push((2, words(&[2,0,0,0,0])));
    l.push((2,layout(9,&[1,1,65535,65535])));
    l.push((2,layout(9,&[1,1,65535])));
    l.push((2,layout(2,&[1,10,0,0,0,3,0])));
    l.push((2,layout(2,&[1,10,0,0,0,1,1,10])));
    l.push((2,layout(7,&[1,0])));
    l.push((2,layout(7,&[2,12,18,2,0,26,1,1,3,1,64,1,2,1,4,2,0,0])));
    l.push((4,layout(8,&[1,10,1,16,0,1,1,41,1,1,42])));
    let mut reverse = layout(8, &[1,65535,0,0]);
    reverse.resize(22 + 65535, 0);
    reverse.extend(words(&[1,1,42]));
    l.push((4, reverse));
    let mut edge = layout(4, &[1, 6, 65535, 1, 1, 45]);
    edge.resize(22 + 65535, 0);
    edge.extend(words(&[1, 1, 97]));
    l.push((2, edge));
    // M4. Bit 15 in either ValueRecord requires another two bytes.
    // Try the short pair and complete zero and nonzero records.
    for (vf1, vf2) in [(0,0), (0x4000,0), (0x8000,0), (0,0x8000), (0x8000,0x8000)] {
        for suffix in [&[][..], &[0][..], &[1][..], &[0,1][..]] {
            let mut sub=vec![1,12,vf1,vf2,1,18,1,1,45,1,41];
            sub.extend_from_slice(suffix);
            l.push((2,layout(2,&sub)));
        }
    }
    // M5. The null class-zero offset is allowed. Pointing it at an
    // empty but present rule set makes the lookup opaque.
    for (tag,context) in [(2,7),(4,5)] {
        for present in [false,true] {
            let offset=if present {24} else {0};
            l.push((tag,layout(context,&[2,10,16,1,offset,1,1,45,1,45,1,1,0])));
            let offset=if present {28} else {0};
            l.push((tag,layout(context+1,&[2,14,20,20,20,1,offset,1,1,45,1,45,1,1,0])));
        }
    }
    // A1. Version 0 accepts flags in the low byte only.
    for cov in [0, 1, 255, 256, 257, 512] {
        l.push((1, words(&[0, 1, 0, 14, cov, 0, 0, 0, 0])));
    }
    // A2. Even coverage beyond the last pair set must be well formed.
    for (first, last) in [(50, 40), (41, 40), (40, 40), (39, 40), (0, 65535)] {
        l.push((2, layout(2, &[1, 10, 0, 0, 0, 2, 1, first, last, 0])));
    }
    // A4. The first row is the only row. A nonzero class-zero
    // adjustment is unsafe, even with no explicit class memberships.
    for adjustment in [0, 1, 65535] {
        l.push((2, layout(2, &[2, 18, 1, 0, 24, 32, 1, 1, adjustment,
                                1, 1, 45, 1, 45, 1, 0, 1, 3, 1, 0])));
    }
    l
}

fn check(tag: u32, d: &[u8], a: &mut [u64], mut record: Option<&mut Vec<u8>>, full: bool) {
    let kern = (tag == 1).then_some(d);
    let pos = (tag == 2).then_some(d);
    let sub = (tag == 4).then_some(d);
    let r = analyze_raw_tables_with_hyphen(Some(3), Some(45), kern, pos, sub);
    let ok = ct_analyze(3, 45, tag, d, d, d, a).unwrap();
    let mut flags = 0;
    let mut expected = Vec::new();
    if let FaceSafety::OpenType {
        touched,
        space_left_pairs,
        space_right_pairs,
        hyphen_right_unsafe,
        barrier_unsafe,
        ..
    } = r
    {
        flags =
            4 + u32::from(barrier_unsafe.is_some()) + 2 * u32::from(hyphen_right_unsafe.is_some());
        assert!(ok, "rejected {tag} {d:?}");
        assert_eq!(a[6144], flags as u64, "{tag} {d:?}");
        if !full && record.is_none() {
            // Check every glyph-sized field in generated inputs, including
            // both endpoints of each range and both sides of every pair.
            let fields = d.chunks_exact(2).map(|w| u16::from_be_bytes([w[0],w[1]]));
            for gid in [0, 3, 45, 65535, d.last().copied().unwrap_or(0) as u16].into_iter().chain(fields) {
                for (bank, value) in [
                    (0,Some(touched.contains(gid))),
                    (2,barrier_unsafe.as_ref().map(|set| set.contains(gid))),
                    (3,hyphen_right_unsafe.as_ref().map(|set| set.contains(gid))),
                    (4,Some(space_left_pairs.contains(&gid))),
                    (5,Some(space_right_pairs.contains(&gid))),
                ] {
                    if let Some(expected)=value {
                        assert_eq!(a[bank*1024+(gid as usize>>6)]>>(gid&63)&1,expected as u64,
                            "table={tag} gid={gid} bank={bank} {d:?}");
                    }
                }
            }
        }
        if full || record.is_some() {
            for gid in 0..=u16::MAX {
                let banks = [
                    Some(touched.contains(gid)),
                    None,
                    barrier_unsafe.as_ref().map(|s| s.contains(gid)),
                    hyphen_right_unsafe.as_ref().map(|s| s.contains(gid)),
                    Some(space_left_pairs.contains(&gid)),
                    Some(space_right_pairs.contains(&gid)),
                ];
                for (b, yes) in banks.into_iter().enumerate() {
                    if let Some(yes) = yes {
                        let i = b * 1024 + (gid as usize >> 6);
                        assert_eq!(
                            (a[i] >> (gid & 63)) & 1,
                            yes as u64,
                            "{tag} bank {b} gid {gid} size {} {:?}",
                            d.len(),
                            &d[..d.len().min(64)]
                        );
                        if yes {
                            expected.push((b as u32) << 16 | gid as u32);
                        }
                    }
                }
            }
        }
    } else {
        assert!(!ok, "accepted {tag} {d:?}");
    }
    if let Some(v) = record.as_mut() {
        for x in [tag, d.len() as u32, flags, expected.len() as u32] {
            put(v, x);
        }
        v.extend(d);
        for x in expected {
            put(v, x);
        }
    }
}
fn cmap(d: &[u8], cp: u32, v: Option<&mut Vec<u8>>) {
    let g = cmap_gid(d, cp).map(u32::from).unwrap_or(65536);
    let r = cmap_ascii_mask(d);
    let mut b = [0; 2];
    assert_eq!(ct_gid(d, cp).unwrap(), g, "cp={cp} {d:?}");
    assert_eq!(
        ct_ascii(d, &mut b).unwrap().then_some(b),
        r,
        "cp={cp} {d:?}"
    );
    if let Some(v) = v {
        for x in [d.len() as u32, cp, g, u32::from(r.is_some())] {
            put(v, x);
        }
        for x in r.unwrap_or_default() {
            v.extend(x.to_le_bytes());
        }
        v.extend(d);
    }
}
include!("wide.rs");
fn main() {
    table_limits();
    let mut a = vec![0; 6147];
    let mut v = vec![];
    let rows = tables();
    for (tag, d) in &rows {
        check(*tag, d, &mut a, Some(&mut v), true);
    }
    fs::write("tables.bin", v).unwrap();
    let mut maps = vec![];
    for (p, e) in [(0, 0), (3, 1), (3, 10), (3, 0), (1, 0)] {
        for rel in [0, 2] {
            maps.push(words(&[
                0, 1, p, e, 0, 12, 4, 0, 0, 2, 0, 0, 0, 34, 0, 31, 65504, rel, 0, 3, 4, 5,
            ]));
        }
        maps.push(words(&[
            0, 1, p, e, 0, 12, 12, 0, 0, 0, 0, 0, 0, 3, 0, 31, 0, 64, 0, 0, 0, 125, 0, 127, 0,
            65535, 1, 0, 1, 255, 0, 5,
        ]));
    }
    maps.extend([
        vec![],
        words(&[0, 1, 0, 0, 65535, 65535]),
        words(&[0, 1, 0, 0, 0, 12, 4]),
        words(&[0, 0]),
    ]);
    let mut cv = vec![];
    let mut cases = 0;
    for d in &maps {
        for cp in [0, 31, 32, 33, 34, 35, 63, 64, 125, 126, 127, 65536, 65791] {
            cmap(d, cp, Some(&mut cv));
            cases += 1;
        }
    }
    // M2. A matching format-12 group returning zero stops the search.
    // The second Unicode subtable supplies 24 only when the first misses.
    for (start,gid) in [(95,0u32),(95,1),(94,u32::MAX),(94,65534),(94,65535),(96,0)] {
        let d=words(&[0,2,0,0,0,20,3,10,0,48,
            12,0,0,28,0,0,0,1,0,start,0,96,(gid>>16) as u16,gid as u16,
            12,0,0,28,0,0,0,1,0,95,0,95,0,24]);
        cmap(&d,95,Some(&mut cv));
        cases+=1;
    }
    // M9. DEL has a glyph but cannot set bit 63 of the second ASCII word.
    for (start,end) in [(31,126),(31,127),(126,127),(127,127)] {
        let d=words(&[0,1,0,0,0,12,4,24,0,2,0,0,0,end,0,start,1,0]);
        for cp in [31,32,126,127] {
            cmap(&d,cp,Some(&mut cv));
            cases+=1;
        }
    }
    // A6. At U+001F the audit group wraps to glyph 4. Cover
    // max, zero, one, and both glyph-width boundaries as well.
    for gid in [0xffffffe0u32, 0xffffffe1, 0xffffffe2, 0xffffffe5, 65504, 65505] {
        let d = words(&[0, 1, 0, 4, 0, 12, 12, 0, 0, 0, 0, 0, 0, 1,
                        0, 0, 65535, 65535, (gid >> 16) as u16, gid as u16]);
        for cp in [31, 32, 33] {
            cmap(&d, cp, Some(&mut cv));
            cases += 1;
        }
    }
    // A8. idRangeOffset points immediately beyond the record.
    // Check a missing word, one byte, then a full glyph at each extreme.
    for suffix in [&[][..], &[255], &[0,0], &[0,1], &[255,255]] {
        let mut d = words(&[0, 1, 0, 4, 0, 12, 4, 26, 0, 2, 0, 0, 0, 32, 0, 32, 2, 2]);
        d.extend_from_slice(suffix);
        cmap(&d, 32, Some(&mut cv));
        cases += 1;
    }
    fs::write("cmap.bin", cv).unwrap();
    println!("table_vectors {} cmap_vectors {}", rows.len(), cases);
    #[cfg(not(ct_headless))]
    {
    let mut fonts = 0;
    for name in [
        "system",
        "Georgia",
        "HelveticaNeue",
        "GeezaPro",
        "NotoNastaliqUrdu",
        "KohinoorDevanagari-Regular",
        "Thonburi",
        "PingFangSC-Regular",
        "AppleColorEmoji",
        "Menlo-Regular",
        "TimesNewRomanPSMT",
    ] {
        let f = if name == "system" {
            ffi::CtFont::system(16.)
        } else {
            ffi::CtFont::named(&ffi::CfString::of(name), 16.).unwrap()
        };
        for (tag, key) in [(1, b"kern"), (2, b"GPOS"), (4, b"GSUB")] {
            if let Some(d) = f.table(*key) {
                check(tag, d.bytes(), &mut a, None, true);
                fonts += 1;
            }
        }
        if let Some(d) = f.table(*b"cmap") {
            for x in [32, 45, 65, 126, 0x4e00, 0x1f600] {
                cmap(d.bytes(), x, None);
            }
        }
    }
    println!("font_tables {fonts}");
    }
    let mut seed = 0x45cabe37u32;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        seed as usize
    };
    let mut generated = 0;
    let groups = [1,2,4].map(|want| rows.iter()
        .filter(|(tag,d)| *tag==want && d.len()<1024).collect::<Vec<_>>());
    for i in 0..1_000_000 {
        for group in &groups {
            let (tag, src) = group[next() % group.len()];
            let mut d = src.clone();
            if i % 2 == 0 {
                d.truncate(next() % (d.len() + 1));
            } else {
                let j = next() % d.len();
                d[j] ^= 1 << (next() % 8);
            }
            check(*tag, &d, &mut a, None, false);
        }
        let mut d = maps[next() % maps.len()].clone();
        if !d.is_empty() {
            let j = next() % d.len();
            d[j] ^= 1 << (next() % 8);
        }
        if i % 3 == 0 {
            d.truncate(next() % (d.len() + 1));
        }
        cmap(&d, next() as u32 % 0x110000, None);
        generated += 1;
    }
    println!("generated_kern {generated} generated_gpos {generated} generated_gsub {generated} generated_cmap {generated}");

    // Independently draw fields in well-framed subtables. Keep ranges
    // short so the walk of an accepted range has a fixed upper bound.
    let mut structured = 0;
    for i in 0..1_000_000 {
        let x = next() as u16;
        let y = next() as u16;
        let cov = [0,1,255,256,257,512][i % 6];
        let kern = words(&[0,1,0,20,cov,1,0,0,0,x,y,next() as u16]);
        check(1,&kern,&mut a,None,false);
        let first = x.min(65519);
        let end = first + (y & 15);
        let (lo,hi) = if i & 1 == 0 { (first,end) } else { (end,first) };
        let pos = if i % 4 < 2 {
            layout(2,&[1,10,0,0,0,2,1,lo,hi,0])
        } else {
            let adjustment = if i % 4 == 2 { 0 } else { next() as u16 };
            layout(2,&[2,18,1,0,24,32,1,1,adjustment,1,1,x,1,x,1,0,1,y,1,0])
        };
        check(2,&pos,&mut a,None,false);
        let sub = layout(5,&[3,1,0,8,2,1,lo,hi,0]);
        check(4,&sub,&mut a,None,false);

        // Probe inside each group, including sums on both sides of
        // u32 overflow and the 16-bit glyph boundary.
        let start = if i % 2 == 0 { 0 } else { next() as u32 % 0x100000 };
        let cp = start + u32::from(y);
        let glyph = [0,1,65535,65536,u32::MAX,u32::from(x)][i % 6];
        let mut map = words(&[0,1,0,4,0,12,12,0,0,28,0,0,0,1]);
        for field in [start, cp, glyph.wrapping_sub(cp-start)] {
            map.extend(field.to_be_bytes());
        }
        cmap(&map,cp,None);
        structured += 1;
    }
    println!("structured_kern {structured} structured_gpos {structured} structured_gsub {structured} structured_cmap {structured}");
}
