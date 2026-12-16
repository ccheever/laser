include!("abi/origin.rs");
include!("maximum.in");

// Compare arithmetic NaNs by class. A wire opacity is an uninterpreted u32.
fn same(n: usize, actual: f64, expected: f64) {
    if actual.is_nan() && expected.is_nan() {
        return;
    }
    assert_eq!(
        actual.to_bits(),
        expected.to_bits(),
        "index {n} actual {actual:?} expected {expected:?}"
    );
}

fn main() {
    assert_eq!(ce_origin_preorder(&[], &[9], &[], false, &mut []).unwrap(), 0);
    let depth = 100_000u32;
    let mounts: Vec<_> = (0..depth).map(|i| CeOriginMount {
        key: i as u64,
        first: i,
        count: u32::from(i + 1 < depth),
        kind: 4,
        number: i,
    }).collect();
    let edges: Vec<_> = (1..u64::from(depth)).collect();
    let mut ids = vec![0; depth as usize];
    assert_eq!(ce_origin_preorder(&mounts, &[0], &edges, false, &mut ids).unwrap(), u64::from(depth));
    assert!(ids.into_iter().eq(0..depth));
    let edge = [
        -0.,
        0.,
        f64::NEG_INFINITY,
        f64::INFINITY,
        f64::NAN,
        f64::from_bits(1),
        -f64::from_bits(1),
        f64::MIN_POSITIVE,
        1.,
        -1.,
        MAX_CLOCK,
        MAX_CLOCK + 1.,
        f64::MAX,
    ];
    let opacity = [
        0x80000000u32,
        0,
        0xff800000,
        0x7f800000,
        0x7fc08001,
        1,
        0x80000001,
    ];
    let mut seed = 0x594a30a781923f7au64;
    let mut next = || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        seed
    };
    let n = 1_000_000;
    for i in 0..n {
        let bits = next();
        let sample = |j: usize, x: u64| {
            if j % 127 < edge.len() {
                edge[j % 127]
            } else {
                f64::from_bits(x)
            }
        };
        let x = sample(i, bits);
        let y = sample(i + 3, next());
        let delta = sample(i + 5, next());
        let open = bits >> 32 & 1 != 0;
        let pending = bits >> 33 & 1 != 0;
        let halted = bits >> 34 & 1 != 0;
        let mut count = (bits >> 35) as u32 % 4;
        let mut first = (bits >> 39) as u32 % 4;
        let v = (bits >> 43) as u32 % 5;
        let expected = if !open {
            17
        } else if !x.is_finite() || x < 0. || x > MAX_CLOCK {
            16
        } else {
            0
        };
        assert_eq!(ce_clock_to(open, x).unwrap(), expected, "{i}");
        same(i, ce_now_ms(open, x).unwrap(), if open { x } else { 0. });
        let mut boot = x;
        ce_set_boot_clock(&mut boot, y).unwrap();
        same(i, boot, y);
        same(i, ce_origin_advance(x, y).unwrap(), (x - y).max(0.));
        assert_eq!(
            ce_origin_drive(count, x, pending, y).unwrap(),
            count > 0 && pending && !(y > x),
            "{i}"
        );
        let due = if bits >> 47 & 1 == 1 { x } else { y };
        let again = count != 0 && halted && !(v != 0 && pending && x == due);
        let refusal = if count != 0 && first == 0 { v } else { first };
        let budget = count.saturating_sub(1);
        assert_eq!(
            ce_origin_fired(&mut count, &mut first, v, halted, x, pending, due).unwrap(),
            again,
            "{i}"
        );
        assert_eq!((count, first), (budget, refusal), "{i}");
        let mut rows = [
            CeOriginBox {
                key: 0,
                x,
                y,
                width: delta,
                height: y,
                scrolls: 1,
                horizontal: halted as u8,
                observed: pending as u8,
                offset: delta,
                ..Default::default()
            },
            CeOriginBox {
                key: 1,
                x: y,
                y: x,
                width: x,
                height: delta,
                parent: 0,
                has_parent: 1,
                ..Default::default()
            },
        ];
        assert_eq!(ce_sync_geometry_frames(&mut rows).unwrap(), 0);
        let (mut px, mut py) = (0. + x, 0. + y);
        same(i, rows[0].x, px);
        same(i, rows[0].y, py);
        same(i, rows[0].offset, delta);
        same(i, rows[0].width, delta);
        same(i, rows[0].height, y);
        if !pending && delta != 0. && halted {
            px -= delta;
        } else {
            py -= delta;
        }
        same(i, rows[1].x, px + y);
        same(i, rows[1].y, py + x);
        let f = |j: usize, x: u32| {
            if j % 127 < opacity.len() {
                opacity[j % 127]
            } else {
                x
            }
        };
        let paint = f(i, bits as u32);
        let style = f(i + 2, (bits >> 32) as u32);
        let expected = if open {
            paint
        } else if pending {
            style
        } else {
            1f32.to_bits()
        };
        let raw = bits as i32;
        let node =
            ce_origin_node(0, 0, pending, 0, style, 0, 0, 0, 0, open, paint, true, raw).unwrap();
        assert_eq!(node.opacity, expected, "{i}");
        assert_eq!(node.content_bottom, (raw as f32 / 64.).to_bits(), "{i}");
        assert_eq!(
            ce_origin_metadata_change(true, true, false, false, true, paint, style).unwrap(),
            paint != style
        );
    }
    println!("{n} {} {}", edge.len(), opacity.len());
}
