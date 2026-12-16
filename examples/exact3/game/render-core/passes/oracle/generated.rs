#![allow(unused_variables, dead_code, unexpected_cfgs)]
include!("original.rs");
mod k {
    include!("abi/unit.rs");
}

fn sample(i: usize) -> u32 {
    let x = (i as u32).wrapping_mul(0x9e3779b9);
    match i % 16 {
        0 => 0,
        1 => 0x80000000,
        2 => 0x7f800000,
        3 => 0xff800000,
        4 => 0x7fc00000,
        5 => 1,
        6 => 0x80000001,
        _ => (x & 0x807fffff) | 0x3f000000,
    }
}
fn main() {
    let n = std::env::args()
        .nth(1)
        .map(|v| v.parse::<usize>().unwrap())
        .unwrap_or(1_000_000);
    let mut partitions = 0;
    let mut indices = 0;
    let mut depth = 0;
    let mut admissions = 0;
    let mut schedules = 0;
    let mut clears = 0;
    let keys = [((0, 1, false), 0), ((0, 4, true), 1), ((1, 2, false), 2)];
    let convert = |key: (u32, u32, bool)| k::RcClearKey {
        format: key.0,
        samples: key.1,
        depth: key.2 as u8,
    };
    let clear_rows = keys.map(|(key, _)| convert(key));
    for i in 0..n {
        let header = k::RcRegistrationState {
            renderer: 9,
            owner: 0,
            flags: 0,
        };
        let mask = (i as u32).wrapping_mul(2654435761);
        let elements = [0, 3, u32::MAX, mask][i % 4];
        let first = [0, 1, mask, u32::MAX][(i / 4) % 4];
        let count = [0, 2, mask, u32::MAX][(i / 16) % 4];
        let base = [i32::MIN, -1, 0, 1, i32::MAX, mask as i32][(i / 64) % 6];
        let mut batch = Batch::new(PipelineId(0), GeometryId(0, 0, 9));
        if i & 512 != 0 {
            batch = batch.range(first, count);
        }
        let row = k::RcBatch {
            has_range: batch.range.is_some() as u8,
            first,
            count,
            ..Default::default()
        };
        let (start, len) = batch.range.unwrap_or((0, elements));
        assert_eq!(
            k::rc_batch_bounds(&row, elements).unwrap(),
            (u64::from(start) << 32) | u64::from(len)
        );
        let (low, high) = if len != 0 && start.checked_add(len).is_some_and(|x| x <= elements) {
            (mask >> 1, mask)
        } else {
            (0, 0)
        };
        let reach = k::RcReach {
            first: start,
            count: len,
            low,
            high,
        };
        let vertices = mask.rotate_left(3);
        let expected = fits(
            start,
            len,
            elements,
            low,
            high,
            base.into(),
            vertices.into(),
        );
        assert_eq!(
            k::rc_batch_validate(reach, elements, base as u32, vertices).unwrap(),
            expected.1,
            "reach {i}"
        );
        admissions += 1;
        let multi = i & 1 != 0;
        let lit = i & 2 != 0;
        let hooks = k::rc_post_bind(&[header], 9, 0, lit, multi).unwrap();
        assert_eq!(hooks.post, 1 + lit as u32 + 2 * multi as u32);
        let old = (i / 4) % 5;
        let fresh = (i / 20) % 5;
        let mut targets = [k::RcPassTarget::default(); 8];
        let mut ends = [0; 8];
        let mut names = Vec::new();
        let mut flags = [0; 4];
        let mut make = |j: usize| {
            use exact_game_render_core::PassTarget::*;
            let code = mask.rotate_left(4 * j as u32);
            let name = ["", "a", "aa", "é"][(code as usize >> 2) & 3];
            let size = [(code >> 4) & 3, (code >> 6) & 3];
            let tag = code & 3;
            let color_only = code & 256 != 0;
            let target = match tag {
                0 => View,
                1 => Depth(name, size),
                2 => Color(name, size),
                _ => Linear(name, size),
            };
            if tag != 0 {
                names.extend_from_slice(name.as_bytes());
            }
            ends[j] = names.len() as u32;
            if j < old {
                flags[j] = color_only as u8;
            }
            targets[j] = k::RcPassTarget {
                tag,
                name: 0,
                width: size[0],
                height: size[1],
            };
            retire::Row { target, color_only }
        };
        let seat = retire::Seat {
            schedule: (0..old).map(&mut make).collect(),
        };
        let next = (old..old + fresh).map(make).collect();
        let expected = if multi {
            retire::check::<true>(seat, next)
        } else {
            retire::check::<false>(seat, next)
        };
        let rows = &mut targets[..old + fresh];
        assert!(k::rc_post_intern(rows, &ends[..old + fresh], &names).unwrap());
        let bits = k::rc_post_schedule(
            hooks,
            &rows[..old],
            &rows[old..],
            old as u32,
            fresh as u32,
            &flags[..old],
        )
        .unwrap();
        assert_eq!(k::rc_post_finish(bits).unwrap(), expected, "retire {i}");
        let phase = sample(i);
        assert_eq!(
            k::rc_post_phase(phase).unwrap(),
            (0.0..=1.0).contains(&f32::from_bits(phase)),
            "phase {i}"
        );
        schedules += 1;
        let flags: [bool; 32] = std::array::from_fn(|j| mask & (1 << j) != 0);
        let rows = flags.map(|v| k::RcCheckedBatch {
            deferred: v as u8,
            ..Default::default()
        });
        let mut ids = [0; 32];
        let len = i % 33;
        let (order, immediate) = partition_trials::order(&flags[..len]);
        assert_eq!(
            k::rc_phase_partition(header, 9, 0, &rows[..len], &mut ids).unwrap() as usize,
            immediate,
            "split {i}"
        );
        assert_eq!(&ids[..len], order, "order {i}");
        partitions += 1;
        let mut a = [0u32; 16];
        a[10] = 1f32.to_bits();
        a[15] = 1f32.to_bits();
        let mut ends = [1f32.to_bits(); 6];
        let mut t = 0.375f32.to_bits();
        let lane = (i / 16) % 23;
        let word = sample(i);
        match lane {
            0..=15 => a[lane] = word,
            16..=21 => ends[lane - 16] = word,
            _ => t = word,
        }
        let pose = |j| Pose {
            translation: Vec3::new(
                f32::from_bits(ends[j]),
                f32::from_bits(ends[j + 1]),
                f32::from_bits(ends[j + 2]),
            ),
            ..Pose::IDENTITY
        };
        let (key, moving) = depth_key(&a.map(f32::from_bits), pose(0), pose(3), f32::from_bits(t));
        assert_eq!(
            k::rc_blended_depth(&a, &ends, t).unwrap(),
            u64::from(key) | ((moving as u64) << 32),
            "depth {i} lane {lane} {word:x}"
        );
        depth += 1;
        let mut b = a;
        if i & 512 != 0 {
            b[(i / 16) % 16] ^= 1;
        }
        let active = i & 64 != 0;
        let phase = sample(i + 3);
        let now = if i & 128 != 0 { t } else { phase };
        let tick = (i as u64) << 32;
        let stamp = k::RcMotion {
            active: active as u8,
            phase,
            tick,
        };
        let (x, y) = (i as u64, if i & 256 == 0 { i as u64 } else { u64::MAX });
        let row = |rev| k::RcDeferredKey {
            revision: rev,
            ..Default::default()
        };
        let expected = order_trials::matches(
            a.map(f32::from_bits),
            b.map(f32::from_bits),
            active.then_some((tick, f32::from_bits(phase))),
            tick,
            f32::from_bits(now),
            x,
            y,
        );
        assert_eq!(
            k::rc_order_matches(&a, &b, &stamp, tick, now, &[row(x)], &[row(y)]).unwrap(),
            expected,
            "order {i}"
        );
        let pass = (i % 31) as u32;
        let count = (i % 41) as u64;
        let key = ((i % 3) as u32, 1 << ((i / 3) % 3), i & 16 != 0);
        let size = (i / 17) % 4;
        let expected = pipeline_trial(&keys[..size], key);
        let result = k::rc_clear_request(&clear_rows[..size], convert(key), pass, count).unwrap();
        assert_eq!(
            (result.index, result.create, result.buffers),
            (
                expected.unwrap_or(size as u32),
                expected.is_none() as u8,
                (u64::from(pass) + 1).saturating_sub(count)
            ),
            "clear {i}"
        );
        let epoch = u64::MAX - (i % 7) as u64;
        assert_eq!(
            k::rc_pixel_epoch(epoch, i & 1 != 0, i & 2 != 0).unwrap(),
            epoch_trial(epoch, i & 1 != 0, i & 2 != 0),
            "epoch {i}"
        );
        let words = [sample(i), sample(i + 1), sample(i + 2), sample(i + 3)];
        let mut bytes = [0; 16];
        assert!(k::rc_pixel_clear(&words, &mut bytes).unwrap());
        assert_eq!(
            bytes,
            words
                .map(|x| f32::from_bits(x).to_le_bytes())
                .as_flattened(),
            "upload {i}"
        );
        let mut w = k::RcWriter {
            count: 4,
            length: 3,
            written: 13,
            ..Default::default()
        };
        let mut out = [0; 19];
        let op = (i % 3) as u32;
        let size = if op == 0 { 0 } else { i % 17 };
        assert_eq!(
            k::rc_pixel_fill(&mut w, 5, op, &bytes[..size], &mut out).unwrap(),
            3
        );
        assert_eq!(&out[3..3 + size], &bytes[..size]);
        assert_eq!(w.count, 4 + u32::from(op == 0 || op == 2 && size != 0));
        assert_eq!(w.length, 3 + size as u32);
        assert_eq!(w.written, 13 + if op == 2 { size as u64 } else { 0 });
        clears += 1;
        indices += 1;
    }
    println!(
        r#"{{"partitions":{partitions},"indices":{indices},"depth":{depth},"admissions":{admissions},"schedules":{schedules},"clears":{clears}}}"#
    );
}
