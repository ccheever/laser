// Seeded differential over sections with no game-specific registrations.
// Each iteration also compares a rendered loan and a nested value.
include!("abi/tools.rs");
use exact_game_core::{
    data::{DecodeError, Reader, Shape},
    first_difference, first_difference_shallow, Difference, LoadError, Section,
};
use ffi::*;

fn blob(s: &mut Vec<u8>, b: &[u8]) {
    s.extend((b.len() as u32).to_le_bytes());
    s.extend(b);
}
fn cap(a: &mut Vec<u8>, name: &[u8], data: &[u8]) {
    a.truncate(a.len() - 4);
    a.extend(1u32.to_le_bytes());
    blob(a, name);
    blob(a, data);
}
fn answer(r: Result<Option<Difference>, LoadError>) -> (u32, u32) {
    use Section::*;
    match r {
        Ok(None) => (0, 0),
        Ok(Some(d)) => (
            0,
            match d.section {
                Identity => 1,
                Schema => 2,
                Clock => 3,
                Arguments => 4,
                ContentArguments => 5,
                Allocator => 6,
                Component(_) => 7,
                Resource(_) => 8,
                Input => 9,
                Messages => 10,
                Cues => 11,
                Emitted => 12,
                Capability(_) => 13,
            },
        ),
        Err(LoadError::NotASave) => (1, 0),
        Err(LoadError::Version { .. }) => (2, 0),
        Err(LoadError::Decode(DecodeError::End { .. })) => (3, 0),
        Err(LoadError::Decode(_)) => (4, 0),
        Err(LoadError::Chance { .. }) => (5, 0),
        Err(LoadError::UnknownStorage { .. }) => (6, 0),
        Err(LoadError::DuplicateResource { .. }) => (7, 0),
        Err(LoadError::ContentSection { .. }) => (8, 0),
        Err(LoadError::DuplicateCapability { .. }) => (9, 0),
        Err(e) => panic!("{e:?}"),
    }
}

fn main() {
    // Invalid loan sizes cannot be passed from a well-typed K caller.
    // Exercise both entry contracts through the generated native ABI.
    let mut trial = [GcToolsTrial::default(); 2];
    let mut ops = [GcOrderDependence::default(); 1];
    assert!(gc_tools_batch(&mut trial[..1], false, 0, &mut []).is_err());
    assert!(gc_tools_batch(&mut trial, false, 0, &mut ops).is_err());
    assert!(gc_tools_batch(&mut [], false, 0, &mut ops).is_err());
    assert_eq!(
        gc_tools_batch(&mut trial[..1], false, 0, &mut ops).unwrap(),
        1
    );
    assert_eq!(ops[0].command, 1);
    let mut prefix = b"EXACT3GS".to_vec();
    prefix.extend(5u32.to_le_bytes());
    prefix.extend([0; 16]);
    prefix.extend(60u32.to_le_bytes());
    prefix.extend(0x14819e0325ef024du64.to_le_bytes());
    let mut seed = 0x9a67c484a131u64;
    let (mut l, mut r, mut nodes) = ([0; 96], [0; 96], [0; 600]);
    let (mut x, mut y, mut fields) = ([0; 1024], [0; 1024], [0; 200]);
    let mut bad = 0;
    let mut render_bad = 0;
    let mut tags = [false; 256];
    let count: usize = std::env::args()
        .nth(1)
        .map(|s| s.parse().unwrap())
        .unwrap_or(1_000_000);
    for i in 0..count {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        rows(seed, &prefix);
        let width = (seed >> 16) as usize % 9;
        let bytes = seed.to_le_bytes();
        let data = &bytes[..width];
        let depth = (seed >> 40) as usize % 10;
        let mut wire = vec![14; depth];
        wire.push(3);
        let mut left = vec![1; depth];
        left.extend((seed as u32).to_le_bytes());
        let mut right = left.clone();
        right[depth] ^= 1;
        let mut a = prefix.clone();
        a.extend(&wire);
        a.extend([0; 8]);
        a.extend(seed.to_le_bytes());
        a.extend([0; 8]);
        let args = a.len();
        blob(&mut a, &left);
        a.extend([0; 28]);
        let mut b = a.clone();
        b[args + 4..args + 4 + right.len()].copy_from_slice(&right);
        let expected = first_difference(&a, &b).unwrap().unwrap();
        let v = gc_tools_value(
            &wire,
            &[],
            &left,
            &right,
            &mut nodes,
            &mut x,
            &mut y,
            &mut fields,
        )
        .unwrap();
        assert!(
            expected.section == Section::Arguments
                && v.code == 0
                && v.depth == 0
                && expected.field.is_empty()
                && &x[..v.x as usize] == expected.a.as_bytes()
                && &y[..v.y as usize] == expected.b.as_bytes(),
            "{i} {a:x?} {b:x?} {v:?} {expected:?}"
        );
        if i % 20 != 0 {
            b.clone_from(&a);
        }
        match i % 20 {
            1 => b[0] ^= 1,
            2 => b[8] = 255,
            3 => b[32] ^= 1,
            4 => b[12] ^= 1,
            5 => b[28] ^= 1,
            6 => b[args - 16] ^= 1,
            7 => b.truncate(seed as usize % a.len()),
            8 => {
                b[40] = bytes[0];
                tags[bytes[0] as usize] = true;
            }
            9 => b[args..args + 4].fill(255),
            10 => {
                let n = b.len();
                b[n - 12] ^= 1;
            }
            11 => cap(&mut b, b"key", data),
            12 => {
                cap(&mut a, b"a", data);
                cap(&mut b, b"aa", data);
            }
            13 => {
                cap(&mut a, b"c", data);
                cap(&mut b, b"c", &bytes);
            }
            14 => cap(&mut b, data, b""),
            15 => cap(&mut b, b"line\n\x01", data),
            16 => a.truncate((seed >> 32) as usize % a.len()),
            17 => b.extend([0]),
            18 => b.splice(40..40, [14]).for_each(drop),
            _ => {}
        }
        let rust = first_difference(&a, &b);
        let d = gc_tools_explain(
            &a,
            &b,
            true,
            false,
            0,
            &[],
            &[],
            &[],
            &mut l,
            &mut r,
            &mut nodes,
            &mut [0; 256],
            &mut [0; 256],
            &mut [0; 128],
            &mut x,
            &mut y,
            &mut fields,
        )
        .unwrap();
        let same = match &rust {
            Ok(Some(v)) => {
                let cap = match &v.section {
                    Section::Capability(name) => {
                        let src = if d.id == 2 { &b } else { &a };
                        &src[d.lo as usize..d.hi as usize] == name.as_bytes()
                    }
                    _ => true,
                };
                cap && d.status == 0
                    && &x[..d.x as usize] == v.a.as_bytes()
                    && &y[..d.y as usize] == v.b.as_bytes()
                    && fields[..d.depth as usize] == v.field
            }
            Err(LoadError::Decode(DecodeError::End { at } | DecodeError::Invalid { at, .. })) => {
                d.lo as usize == *at
            }
            Err(LoadError::Version { saved }) => d.detail == *saved as u64,
            Err(LoadError::Chance { saved, .. }) => d.detail == *saved,
            Err(LoadError::UnknownStorage { id, storage }) => {
                d.detail == *id && d.why == *storage as u32
            }
            _ => true,
        };
        let deep = answer(rust);
        assert!(
            same && (d.status, d.section) == deep,
            "{i} {a:x?} {b:x?} {d:?} {deep:?}"
        );

        let shallow = answer(first_difference_shallow(&a, &b));
        if deep.0 != 0 {
            bad += 1;
        }
        for (p, want) in [
            (
                gc_first_difference(&a, &b, &mut l, &mut r, &mut nodes, &mut x, &mut y),
                deep,
            ),
            (
                gc_first_difference_shallow(&a, &b, &mut l, &mut r, &mut nodes, &mut x, &mut y),
                shallow,
            ),
            (
                gc_sim_first_difference(&a, &b, 0, &mut l, &mut r, &mut nodes, &mut x, &mut y),
                deep,
            ),
            (
                gc_sim_first_difference_except(
                    &a,
                    &b,
                    0,
                    &[1],
                    &mut l,
                    &mut r,
                    &mut nodes,
                    &mut x,
                    &mut y,
                ),
                deep,
            ),
        ] {
            let p = p.unwrap_or_else(|e| panic!("{i} {a:x?} {b:x?} {e:?}"));
            assert_eq!((p.status, p.section), want, "{i} {a:x?} {b:x?} {p:?}");
        }
        // Raw payloads include both signs of zero, infinities, signaling and
        // quiet NaNs, a subnormal and ordinary finite values at both widths.
        let bits = match i % 10 {
            0 => 0,
            1 => 0x8000000000000000,
            2 => 0x7ff0000000000000,
            3 => 0xfff0000000000000,
            4 => 0x7ff0000000000001,
            5 => 1,
            6 => 0x7ff8000000000001,
            _ => seed,
        };
        let single = match i % 10 {
            0 => 0,
            1 => 0x80000000,
            2 => 0x7f800000,
            3 => 0xff800000,
            4 => 0x7f800001,
            5 => 1,
            6 => 0x7fc00001,
            _ => seed as u32,
        };
        for (tag, payload) in [
            (9, &single.to_le_bytes()[..]),
            (10, &bits.to_le_bytes()[..]),
        ] {
            let shape = Shape::decode(&mut Reader::new(&[tag])).unwrap();
            let mut s = String::new();
            let valid = shape.render(&mut Reader::new(payload), &mut s).is_ok();
            let row = gc_tools_enter(
                &[tag],
                &[],
                seed,
                0,
                true,
                false,
                payload,
                &[],
                &mut nodes,
                &mut x,
                0,
            )
            .unwrap();
            assert!(
                if valid {
                    row.status == 0 && &x[20..row.end as usize] == s.as_bytes()
                } else {
                    row.status == 4
                },
                "{i} {tag} {payload:x?} {s:?} {row:?}"
            );
        }
        let kind = match i % 6 {
            0 => 0,
            1 => 5,
            2 => 8,
            3 => 11,
            4 => 3,
            _ => 1,
        };
        let mut payload = Vec::new();
        if kind == 11 {
            blob(&mut payload, data);
        } else {
            payload.extend(data);
        }
        let mut rendered = String::new();
        let shape = Shape::decode(&mut Reader::new(&[kind])).unwrap();
        let ok = shape
            .render(&mut Reader::new(&payload), &mut rendered)
            .is_ok();
        let row = gc_tools_enter(
            &[kind],
            &[],
            seed,
            0,
            true,
            false,
            &payload,
            &[],
            &mut nodes,
            &mut x,
            0,
        )
        .unwrap();
        let mut directory = [0; 6];
        let mut owners = [GcToolsSubscription::default()];
        let mut header = [0];
        let id = gc_tools_subscribe(
            &mut directory,
            &mut owners,
            0,
            1,
            7,
            0,
            42,
            u32::MAX,
            0,
            &[kind],
            &[],
            &mut header,
        )
        .unwrap();
        assert_eq!(id.status, 0);
        let change = gc_tools_change(
            &mut owners,
            0,
            &header,
            seed,
            0,
            true,
            false,
            &payload,
            &[],
            &mut nodes,
            &mut y,
        )
        .unwrap();
        assert_eq!(row, change, "{i} {kind} {payload:x?}");
        assert_eq!(owners[0].changes, u32::from(ok));
        assert_eq!(owners[0].used, 1 + row.end);
        assert_eq!(&x[..row.end as usize], &y[..row.end as usize]);
        if !ok {
            render_bad += 1;
        }
        assert!(
            if ok {
                row.status == 0 && &x[20..row.end as usize] == rendered.as_bytes()
            } else {
                row.status == 4
            },
            "{i} {kind} {payload:x?} {row:?} {rendered:?}"
        );
    }
    if count >= 1_000_000 {
        assert!(tags.iter().all(|v| *v));
    }
    println!(
        r#"{{"per_entry":{count},"selectors":4,"save_refusals":{bad},"render_refusals":{render_bad},"tags":{}}}"#,
        tags.iter().filter(|v| **v).count()
    );
}

fn rows(seed: u64, prefix: &[u8]) {
    let index = (seed as u32).saturating_sub(1);
    let generation = (seed >> 32) as u32;
    let mut allocator = index.saturating_add(1).to_le_bytes().to_vec();
    let mut column = Vec::new();
    for word in [1, index, 1] {
        column.extend(word.to_le_bytes());
    }
    allocator.extend(&column);
    allocator.extend(generation.to_le_bytes());
    allocator.extend(0u32.to_le_bytes());
    column.push(seed as u8);
    let mut other = column.clone();
    *other.last_mut().unwrap() ^= 1;
    let mut changed = allocator.clone();
    changed[16] ^= 1;
    let save = |alloc: &[u8], rows: &[u8]| {
        let mut a = prefix.to_vec();
        a.push(3);
        a.extend(1u32.to_le_bytes());
        a.extend(1u64.to_le_bytes());
        a.extend([0, 1]);
        a.extend([0; 24]);
        blob(&mut a, alloc);
        blob(&mut a, rows);
        a.extend([0; 24]);
        a
    };
    let a = save(&allocator, &column);
    let (mut x, mut y, mut fields, mut nodes) = ([0; 64], [0; 64], [0; 4], [0; 16]);
    for component in [false, true] {
        let (expected, v) = if component {
            (
                save(&allocator, &other),
                gc_tools_column(
                    &[1],
                    &column,
                    &other,
                    &allocator,
                    &mut nodes,
                    &mut x,
                    &mut y,
                    &mut fields,
                ),
            )
        } else {
            (
                save(&changed, &column),
                gc_tools_allocator(&allocator, &changed, true, &mut x, &mut y, &mut fields),
            )
        };
        let row = first_difference(&a, &expected).unwrap().unwrap();
        let v = v.unwrap();
        assert!(
            row.section
                == if component {
                    Section::Component(1)
                } else {
                    Section::Allocator
                }
                && v.code == 0
                && v.entity
                && row
                    .entity
                    .is_some_and(|e| (e.index, e.generation) == (v.index, v.generation))
                && v.depth == 0
                && row.field.is_empty()
                && row.a.as_bytes() == &x[..v.x as usize]
                && row.b.as_bytes() == &y[..v.y as usize],
            "{a:x?} {expected:x?} {row:?} {v:?}"
        );
    }
}
