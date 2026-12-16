use crate::{dynamic_colours::DynamicPalette, material::material_background_rgba};
use exact_scene::Material;
use std::hint::black_box;
mod k {
    include!(concat!(env!("AH_ABI"), "/hybrid.rs"));
}
fn roll(s: &mut u32) -> u32 {
    *s ^= *s << 13;
    *s ^= *s >> 17;
    *s ^= *s << 5;
    *s
}
#[test]
fn ah_generated() {
    let mode = std::env::var("AH_MODE").unwrap();
    if mode == "capture" {
        return;
    }
    let path = std::env::var("AH_RESULTS").unwrap();
    let mut seed = 0x9d3e_2b15;
    if mode == "bench" {
        let mut data = String::new();
        let mut inputs = [0i32; 24];
        for v in &mut inputs {
            *v = roll(&mut seed) as i32
        }
        let raw = inputs.map(|v| v as u32);
        for _ in 0..9 {
            let t = std::time::Instant::now();
            for _ in 0..200000 {
                black_box(DynamicPalette::from_words(black_box(&inputs)).unwrap());
            }
            let rust = t.elapsed().as_nanos();
            let t = std::time::Instant::now();
            for _ in 0..200000 {
                let mut dst = [0; 24];
                assert!(k::ah_dynamic_colours_from_words(black_box(&raw), &mut dst).unwrap());
                black_box(dst);
            }
            data += &format!("{rust} {}\n", t.elapsed().as_nanos());
        }
        std::fs::write(path, data).unwrap();
        return;
    }
    let (mut total, mut accepted, mut painted) = (0, 0, 0);
    let mut input = [0i32; 32];
    for i in 0..1_000_000 {
        for v in &mut input {
            *v = roll(&mut seed) as i32
        }
        let n = if i % 3 == 0 { (i / 3) % 33 } else { 24 };
        let raw = input.map(|v| v as u32);
        let mut dst = [0; 24];
        let got = k::ah_dynamic_colours_from_words(&raw[..n], &mut dst).unwrap();
        let want = DynamicPalette::from_words(&input[..n]);
        assert_eq!(got, want.is_some(), "palette {n} {raw:?}");
        if let Some(p) = want {
            assert_eq!(crate::dynamic_colours::palette(Some(&p)), dst, "{raw:?}");
            accepted += 1;
        }
        let row = [
            if i % 4 == 0 {
                raw[0]
            } else if i % 2 == 0 {
                0
            } else {
                raw[0] % 39
            },
            raw[1] % 16,
            raw[2] % 2,
            raw[3],
            raw[4],
        ];
        let mat = Material {
            material: row[0],
            button_style: row[1],
            tinted: row[2],
            tint_light: row[3],
            tint_dark: row[4],
            ..Default::default()
        };
        let dark = raw[5] & 1 != 0;
        let want = material_background_rgba(&mat, dark);
        let got = k::ah_material_background_rgba(&row, dark).unwrap();
        assert_eq!(
            want.map_or(0, |v| 0x100000000 | v as u64),
            got,
            "{mat:?} {dark}"
        );
        painted += usize::from(want.is_some());
        total += 1;
    }
    let mut keys = std::collections::HashMap::<u32, [u32; 4]>::new();
    let mut bank = vec![0; 10];
    let mut stores = 0;
    let mut deletes = 0;
    let mut growths = 0;
    for i in 0..1_000_000 {
        let v = roll(&mut seed);
        let id = match v % 5 {
            0 => 0,
            1 => u32::MAX,
            2 => v,
            _ => v % 512,
        };
        let op = if i % 4096 == 4095 {
            3
        } else {
            roll(&mut seed) % 3
        };
        let mut row = [
            roll(&mut seed),
            roll(&mut seed),
            roll(&mut seed),
            roll(&mut seed),
        ];
        let before = row;
        let mut expected = before;
        let want = match op {
            0 | 2 => {
                let old = if op == 0 {
                    keys.get(&id).copied()
                } else {
                    keys.remove(&id)
                };
                if let Some(value) = old {
                    expected = value;
                    if op == 2 {
                        deletes += 1;
                    }
                    1
                } else {
                    0
                }
            }
            1 => {
                keys.insert(id, row);
                1
            }
            3 => {
                keys.clear();
                1
            }
            _ => unreachable!(),
        };
        let mut got = k::ah_scope_store(op, id, &mut bank, &mut row).unwrap();
        if got == u32::MAX {
            assert_eq!(op, 1);
            bank.resize(2 * bank.len() + 2, 0);
            growths += 1;
            got = k::ah_scope_store(op, id, &mut bank, &mut row).unwrap();
        }
        assert_eq!((got, row), (want, expected), "{i} {op} {id} {before:?}");
        assert_eq!(
            k::ah_scope_store(4, 0, &mut bank, &mut []).unwrap() as usize,
            keys.len(),
            "{i} {op} {id} {before:?}"
        );
        stores += 1;
    }
    std::fs::write(
        path,
        format!("palette {total} {accepted}\nmaterial {total} {painted}\nscopes {stores} {deletes} {growths}\n{}",subscriptions(&mut seed)),
    )
    .unwrap();
}

fn subscriptions(seed: &mut u32) -> String {
    use crate::dynamic_colours::{collect_role_invalidations, DynamicColourState};
    use exact_scene::{Revision, Snapshot};
    let snap = Snapshot::default();
    let rev = Revision::default();
    let mut state = DynamicColourState::default();
    let mut dir = vec![0];
    let mut data = vec![];
    let mut revs = vec![0];
    let (mut tree, mut out) = (vec![], vec![]);
    let (mut delivered, mut growths, mut waves, mut clears) = (0u64, 0, 0, 0);
    fn update(
        dir: &mut Vec<u32>,
        data: &mut Vec<u32>,
        revs: &mut Vec<u32>,
        id: u32,
        row: Option<&[u32]>,
    ) -> u32 {
        let mut growths = 0;
        loop {
            let mut size = [0; 3];
            match k::ah_accent_change(
                dir,
                data,
                revs,
                &mut size,
                id,
                row.unwrap_or_default(),
                row.is_none(),
            )
            .unwrap()
            {
                1 => return growths,
                2 => {
                    dir.resize(dir.len().max(size[0] as usize), 0);
                    data.resize(data.len().max(size[1] as usize), 0);
                    revs.resize(revs.len().max(size[2] as usize), 0);
                    growths += 1;
                }
                _ => unreachable!(),
            }
        }
    }
    for i in 0..1_000_000 {
        let r = roll(seed);
        let id = if i % 17 == 0 { u32::MAX } else { 1 + (r & 31) };
        let parent = (r >> 6) & 15;
        if r % 127 == 0 {
            clears += 1;
            state.clear_accent_text();
            assert!(k::ah_accent_reset(&mut dir, &mut revs).unwrap());
        } else if r & 32 == 0 {
            state.remove_accent_text(id);
            growths += update(&mut dir, &mut data, &mut revs, id, None);
        } else {
            let chain = [id, parent, 2 + (r >> 10) % 9, 0];
            let row = &chain[..1 + (i % 4)];
            state.set_accent_text(id, row.to_vec());
            growths += update(&mut dir, &mut data, &mut revs, id, Some(row));
        }
        let roots = [parent, (r >> 22) & 15, if i % 7 == 0 { id } else { parent }];
        let mut expected =
            collect_role_invalidations(&snap, &rev, &roots[..2], &roots[2..], &mut state);
        expected.sort_unstable();
        let size = loop {
            let info = k::ah_colour_wave(&revs, &roots, &mut tree, &mut out).unwrap();
            assert_ne!(info, u64::MAX);
            if info >> 32 == 0 {
                break info as usize;
            }
            tree.resize((info >> 32) as usize, 0);
            out.resize(info as u32 as usize, 0);
            growths += 1;
        };
        out[..size].sort_unstable();
        assert_eq!(&out[..size], expected, "change {i}");
        waves += u32::from(size != 0);
        delivered += size as u64;
        for &node in &out[..size] {
            // Snapshot::default has no parents. A notified node's
            // replacement chain is the node itself.
            growths += update(&mut dir, &mut data, &mut revs, node, Some(&[node]));
        }
        assert_eq!(
            k::ah_index_count(&dir).unwrap() as usize,
            state.accent_text_nodes.len()
        );
        let rank = k::ah_index_get(&dir, data.len() as u32, id).unwrap();
        if let Some(want) = state.accent_text_nodes.get(&id) {
            assert_ne!(rank, u64::MAX);
            let start = (rank >> 32) as usize;
            assert_eq!(&data[start..start + rank as u32 as usize], want);
        } else {
            assert_eq!(rank, u64::MAX);
        }
    }
    format!("subscriptions 1000000 {waves} {delivered} {clears} {growths}\n")
}
