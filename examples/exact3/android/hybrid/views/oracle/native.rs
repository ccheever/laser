use crate::{
    ah_nv_answers::{decoded, parts},
    native_views::{original_decode, original_split, NATIVE_VIEW_TAIL_MAGIC},
};
use std::hint::black_box;
mod k {
    include!(concat!(env!("AH_ABI"), "/hybrid.rs"));
}
fn roll(x: &mut u32) -> u32 {
    *x ^= *x << 13;
    *x ^= *x >> 17;
    *x ^= *x << 5;
    *x
}
fn content(i: u32, seed: &mut u32) -> Vec<u8> {
    match i % 11 {
        0 => vec![],
        1 => vec![0],
        2 => vec![b'a', 0],
        3 => "a\0{\n\"key\": [true,null]}".as_bytes().to_vec(),
        4 => vec![0, 0, (i / 11) as u8],
        5 => "🚲\0α\0字".as_bytes().to_vec(),
        6 => vec![0xff],
        7 => vec![b' '; (roll(seed) % 100) as usize],
        8 => vec![(i / 11) as u8, 0, b'\n'],
        _ => roll(seed).to_le_bytes().to_vec(),
    }
}
fn frame(i: u32, seed: &mut u32) -> Vec<u8> {
    let mut v = NATIVE_VIEW_TAIL_MAGIC.to_le_bytes().to_vec();
    v.push(if i % 7 == 0 {
        (i / 7) as u8
    } else {
        (i % 2) as u8
    });
    let rem = roll(seed) % 4;
    v.extend(rem.to_le_bytes());
    for j in 0..rem {
        let id = if i % 17 == 0 { 0 } else { j };
        v.extend(id.to_le_bytes());
    }
    let count = roll(seed) % 5;
    v.extend(count.to_le_bytes());
    for j in 0..count {
        let id = match i % 7 {
            0 => 0,
            1 => j,
            2 => u32::MAX,
            _ => roll(seed),
        };
        v.extend(id.to_le_bytes());
        for offset in 0..2 {
            let b = content(i + 3 * j + offset, seed);
            v.extend((b.len() as u32).to_le_bytes());
            v.extend(b);
        }
    }
    let at = roll(seed) as usize % v.len();
    match i % 13 {
        0 => v.truncate(at),
        1 => v[at] ^= 255,
        2 => v[5..9].fill(255),
        3 => v.push(0),
        4 => v[0] = 0,
        5 => v[9 + 4 * rem as usize..13 + 4 * rem as usize].fill(255),
        _ => {}
    }
    v
}
#[test]
fn ah_generated() {
    let path = std::env::var("AH_RESULTS").unwrap();
    let mode = std::env::var("AH_MODE").unwrap();
    if mode == "capture" {
        return;
    }
    let mut seed = 0x9b42c231;
    let mut dst = [0; 48];
    let mut keys = [0; 8];
    let mut order = [0; 8];
    if mode == "bench" {
        let s = "native-map\0{\"name\":\"map\",\"size\":12}";
        let mut data = String::new();
        for _ in 0..9 {
            let t = std::time::Instant::now();
            for _ in 0..200000 {
                black_box(original_split(black_box(s)));
            }
            let rust = t.elapsed().as_nanos();
            let t = std::time::Instant::now();
            for _ in 0..200000 {
                black_box(k::ah_nv_split(black_box(s.as_bytes())).unwrap());
            }
            data += &format!("{rust} {}\n", t.elapsed().as_nanos());
        }
        std::fs::write(path, data).unwrap();
        return;
    }
    let mut stats = [[0; 2]; 2];
    for i in 0..1_000_000 {
        let b = content(i, &mut seed);
        let want = std::str::from_utf8(&b).ok().map(|s| {
            let (t, p) = original_split(s);
            parts(s, t, p)
        });
        assert_eq!(
            k::ah_nv_split(&b).unwrap(),
            want.unwrap_or(u64::MAX),
            "split {i} {b:?}"
        );
        stats[0][usize::from(want.is_some())] += 1;
        let data = frame(i, &mut seed);
        let want = original_decode(&data).as_ref().map(decoded);
        let n = k::ah_native_views_decode_native_views_tail(&data, &mut dst, &mut keys, &mut order)
            .unwrap() as usize;
        assert_eq!(
            dst.get(..n),
            Some(want.as_deref().unwrap_or(&[])),
            "decode {i} {data:?}"
        );
        stats[1][usize::from(want.is_some())] += 1;
    }
    let mut m = String::new();
    for (name, [no, yes]) in ["split", "decode"].into_iter().zip(stats) {
        m += &format!("{name} {} {yes} {no}\n", yes + no);
    }
    m += &walk_frames(&mut seed);
    std::fs::write(path, m).unwrap()
}

// Alternate between two real snapshots. Exercise repeated updates,
// missed reporting, whole-frame recovery and late ancestor changes.
fn walk_frames(seed: &mut u32) -> String {
    use crate::ah_nv_loan::loan;
    use crate::ah_nv_stock::{
        collect_native_view_flag_updates, compile_map_plan, encode_native_views_tail,
        make_incremental_rev, record_native_view_path_flags, rev_touches_native_view_paths,
    };
    use crate::{FixedMeasure, SafeAreaInsets, Session, Viewport};
    use exact_scene::{NativeViewData, Removal, Table};
    use std::collections::{BTreeMap, BTreeSet};

    let mut session = Session::boot(
        &compile_map_plan(),
        1,
        Viewport {
            width: 390.,
            height: 844.,
            font: 16.,
        },
        SafeAreaInsets::default(),
        FixedMeasure,
    )
    .unwrap();
    session.take_and_acknowledge_delta().unwrap();
    let id = *session.live_native_views.iter().next().unwrap();
    let on = &session.snapshot;
    let parent = on.parent(id).unwrap();
    let mut off = on.clone();
    let mut retired = make_incremental_rev(on);
    retired.native_views.push(NativeViewData {
        node: id,
        payload_offset: 0,
        payload_count: 0,
    });
    off.apply(&retired).unwrap();
    let mut restore = make_incremental_rev(&off);
    let payload = on.row::<NativeViewData>(id).unwrap().1.as_bytes();
    restore.utf8.extend_from_slice(payload);
    restore.native_views.push(NativeViewData {
        node: id,
        payload_offset: 0,
        payload_count: payload.len() as u32,
    });
    let mut removal = make_incremental_rev(on);
    removal
        .removals
        .push(Removal::new(id as u64, Table::NativeViewData as u32));
    let idle = make_incremental_rev(on);
    let mut live = BTreeSet::new();
    let mut flags = BTreeMap::new();
    let mut cover = BTreeSet::new();
    let mut buf = Vec::new();
    let mut draft = vec![0; 128 + payload.len()];
    let mut bank = vec![0; on.all_reading_order().len() + 1];
    let mut data = vec![0; bank.len()];
    let mut dir = vec![0; 2 * bank.len() + 1];
    assert!(k::ah_live_reset(&mut bank).unwrap());
    assert!(k::ah_path_reset(&mut dir).unwrap());
    let mut mounted = true;
    let (mut whole_count, mut changed_count, mut writes, mut published) = (0, 0, 0, 0);
    for step in 0..1_000_000 {
        let v = roll(seed);
        let rev = match v % 5 {
            0 => {
                mounted = false;
                &retired
            }
            1 => {
                mounted = false;
                &removal
            }
            2 | 3 => {
                mounted = true;
                &restore
            }
            _ => &idle,
        };
        let s = if mounted { on } else { &off };
        let whole = v & 0xf0 == 0;
        whole_count += whole as usize;
        cover.clear();
        if v & 0x100 != 0 {
            cover.insert(parent);
        }
        if v & 0x200 != 0 {
            cover.insert(id);
        }
        let entries = [(id, 255), (parent, 1), (id, 0)];
        let entries = &entries[..((v >> 10) & 3) as usize];
        let (x, bytes) = loan(s, &cover, Some(rev), &live, &flags, entries);
        let ids: Vec<_> = x[17..]
            .chunks_exact(12)
            .take(x[9] as usize)
            .map(|p| p[0])
            .collect();
        let mut work = vec![0; ids.len()];
        let mut dirty = vec![0; x.len()];
        let want_touch = rev_touches_native_view_paths(s, &live, &flags, rev);
        assert_eq!(
            k::ah_nv_touches(&x, &mut work).unwrap(),
            want_touch,
            "touch {step}"
        );
        let want = collect_native_view_flag_updates(s, &cover, Some(rev), &live, &flags);
        let count = k::ah_nv_paths(&x, false, &mut work, &mut dirty).unwrap();
        assert_eq!(&dirty[..count as usize], want, "walk {step}");
        buf.clear();
        let changed = encode_native_views_tail(&mut buf, whole, Some(rev), s, entries, &mut live);
        let out = k::ah_nv_encode(&x, &bytes, whole, &mut work, &mut draft).unwrap();
        assert_eq!((out >> 32) as u32, changed as u32, "change {step}");
        assert_eq!(&draft[..out as u32 as usize], buf, "wire {step}");
        changed_count += changed as usize;
        writes += (!buf.is_empty()) as usize;
        assert!(k::ah_live_publish(&mut bank, &ids, &work).unwrap());
        assert_eq!(k::ah_path_live(&bank).unwrap() as usize, live.len());
        assert!(
            bank[1..1 + live.len()].iter().eq(live.iter()),
            "live {step}"
        );
        if v & 0x1000 == 0 {
            published += 1;
            let (after, _) = loan(s, &cover, None, &live, &flags, &[]);
            record_native_view_path_flags(s, &cover, &live, &mut flags);
            let ids: Vec<_> = after[17..]
                .chunks_exact(12)
                .take(after[9] as usize)
                .map(|p| p[0])
                .collect();
            work.resize(ids.len(), 0);
            assert_eq!(k::ah_nv_paths(&after, true, &mut work, &mut []).unwrap(), 0);
            assert_eq!(
                k::ah_path_publish(&mut dir, &mut data, &ids, &work).unwrap(),
                0
            );
        }
        assert_eq!(
            k::ah_index_count(&dir).unwrap() as usize,
            flags.len(),
            "rows {step}"
        );
        for (i, (&node, &(inert, covered))) in flags.iter().enumerate() {
            assert_eq!(k::ah_index_key(&dir, i as u32).unwrap(), node as u64);
            let mark = 4 + inert as u32 + 2 * covered as u32;
            assert_eq!(
                k::ah_path_mark(&dir, &data, node).unwrap(),
                mark,
                "flags {step}"
            );
        }
    }
    format!("frames 1000000 {whole_count} {changed_count} {writes} {published}\n")
}
