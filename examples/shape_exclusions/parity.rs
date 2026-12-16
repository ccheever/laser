// @ref LLP 0038#shape-exclusions — compare raw lattice coordinates.
use super::*;
use laser_exclusions as k;
fn unit(n: i32) -> LayoutUnit {
    LayoutUnit::from_raw(n)
}

fn same(w: i32, t: i32, b: i32, shapes: &[PlacedShape]) {
    let (w, t, b) = (unit(w), unit(t), unit(b));
    assert_eq!(
        free_inline_segments(w, t, b, shapes),
        rust_free_inline_segments(w, t, b, shapes),
        "{w:?} {t:?} {b:?} {shapes:?}"
    );
    for y in [t, b] {
        assert_eq!(
            next_band_y(y, shapes),
            rust_next_band_y(y, shapes),
            "{y:?} {shapes:?}"
        );
    }
}
#[test]
fn capacity_and_threshold() {
    let mut a = [u64::MAX; 5];
    let mask = |p, s: &mut [u64]| {
        k::mask(&[6, 5, 6, 5, 6], 5, 1, 5, 0., 64., 0., 0., 400., 0, p, s).unwrap()
    };
    for i in 0..=3 {
        a.fill(u64::MAX);
        let status = mask(0, &mut a[1..1 + i]);
        assert_eq!(status as usize & 0xffffffff, i);
        assert_eq!(status >> 32, if i < 3 { 2 * i as u64 + 1 } else { 0 });
        assert_eq!(a[0], u64::MAX);
        assert!(a[1 + i..].iter().all(|&v| v == u64::MAX));
    }
    let mut one = [0; 3];
    for i in 0..3 {
        let status = mask(2 * i as u32, &mut one[i..=i]);
        assert_eq!(status as u32, 1);
        assert_eq!(status >> 32, [3, 5, 0][i]);
    }
    assert_eq!(one, a[1..4]);
    assert_eq!(mask(u32::MAX, &mut one), 0);
    let before = a;
    assert_eq!(k::gaps(400, 3, &mut a[1..4]).unwrap(), u32::MAX);
    assert_eq!(a, before);
    assert_eq!(k::gaps(400, 3, &mut a[1..]).unwrap(), 3);
    assert_eq!(
        &a[1..4],
        &[64u64 << 32 | 128, 192u64 << 32 | 256, 320u64 << 32 | 400]
    );
}
#[test]
fn spill_partial_rows_and_limits() {
    for width in [0, 1, 5, 57, usize::MAX] {
        let mut s = PlacedShape::new(ShapeOutside::AlphaMask {
            width,
            height: usize::MAX,
            threshold: 22,
            data: [22, 23].repeat(72),
        });
        s.origin.x = unit(3);
        for n in [0, 1, 3, 17, 51] {
            same(20000, -1, 9600, &vec![s.clone(); n]);
        }
        s.origin.y = unit(i32::MAX - 3);
        same(i32::MAX, i32::MIN, i32::MAX, &[s]);
    }
    for flow in [
        WrapFlow::Start,
        WrapFlow::End,
        WrapFlow::Clear,
        WrapFlow::Both,
    ] {
        let mut s = PlacedShape::new(ShapeOutside::Circle {
            cx: unit(i32::MAX),
            cy: unit(i32::MIN),
            r: unit(i32::MAX),
        });
        s.shape_margin = unit(i32::MAX);
        s.wrap_flow = flow;
        for y in [-1, 0, 1, i32::MAX - 1] {
            same(i32::MAX, y, i32::MAX, std::slice::from_ref(&s));
        }
    }
}
#[test]
fn coincident_crossings_and_chunked_vertices() {
    for loops in [1, 2, 3, 8, 9] {
        let points = [(0, 0), (192, 128), (0, 128), (192, 0)].map(|(x, y)| LayoutPoint {
            x: unit(x),
            y: unit(y),
        });
        for even_odd in [true, false] {
            let mut s = PlacedShape::new(ShapeOutside::Polygon {
                points: points.into_iter().cycle().take(4 * loops).collect(),
                even_odd,
            });
            for m in [0, 13] {
                s.shape_margin = unit(m);
                for t in [-13, 0, 1, 63, 64, 65, 127, 128] {
                    same(300, t, t + 1, std::slice::from_ref(&s));
                }
            }
        }
    }
}
#[test]
fn generated_bands() {
    let mut seed = 8272119u64;
    let mut rand = || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed as u32
    };
    let coord = |n: u32| {
        unit(match n % 31 {
            0 => i32::MIN,
            1 => i32::MAX,
            2 => n as i32,
            3 => 0,
            _ => (n % 960) as i32 - 160,
        })
    };
    let mut group = Vec::new();
    for i in 0..30000 {
        let mut u = || coord(rand());
        let mut s = PlacedShape::new(match i % 5 {
            0 => ShapeOutside::Inset {
                rect: LayoutRect {
                    x: u(),
                    y: u(),
                    width: u(),
                    height: u(),
                },
                radii: std::array::from_fn(|_| LayoutSize {
                    width: u(),
                    height: u(),
                }),
            },
            1 => ShapeOutside::Ellipse {
                cx: u(),
                cy: u(),
                rx: u(),
                ry: u(),
            },
            2 => ShapeOutside::Circle {
                cx: u(),
                cy: u(),
                r: u(),
            },
            3 => ShapeOutside::Polygon {
                points: (0..i % 13)
                    .map(|_| LayoutPoint { x: u(), y: u() })
                    .collect(),
                even_odd: i % 2 == 0,
            },
            _ => ShapeOutside::AlphaMask {
                width: (rand() % 19) as usize,
                height: (rand() % 17) as usize,
                threshold: rand() as u8,
                data: (0..rand() % 154).map(|_| rand() as u8).collect(),
            },
        });
        s.wrap_flow = match rand() % 8 {
            0 => WrapFlow::End,
            1 => WrapFlow::Start,
            2 => WrapFlow::Clear,
            _ => WrapFlow::Both,
        };
        if i % 3 != 0 {
            s.origin = LayoutPoint {
                x: coord(rand()),
                y: coord(rand()),
            };
        }
        if i % 2 == 1 {
            s.shape_margin = coord(rand());
        }
        let t = coord(rand()).raw();
        let b = if i % 11 == 0 {
            coord(rand()).raw()
        } else {
            t.saturating_add((rand() % 351) as i32)
        };
        let w = if i % 7 == 0 {
            coord(rand()).raw()
        } else {
            1600
        };
        same(w, t, b, std::slice::from_ref(&s));
        group.push(s);
        if group.len() == 5 {
            same(w, t, b, &group);
            group.clear();
        }
    }
}

#[test]
fn resume_after_every_output_position() {
    let data: Vec<u8> = (0..391).map(|i| ((i * 37 + 19) % 256) as u8).collect();
    for stride in [1, 7, 29, 191, 391] {
        for cut in [0, 69, 127, 251] {
            let read = |p, out: &mut [u64]| {
                k::mask(
                    &data, stride, 391, cut, -31., 29000., 12., -77., 35000., 0, p, out,
                )
                .unwrap()
            };
            let mut all = [0; 391];
            let count = read(0, &mut all) as usize;
            for cap in 1..=count {
                let mut dst = Vec::new();
                let mut p = 0;
                loop {
                    let mut scratch = vec![u64::MAX; cap + 2];
                    let st = read(p, &mut scratch[1..=cap]);
                    let n = st as u32 as usize;
                    assert_eq!(scratch[0], u64::MAX);
                    assert!(scratch[n + 1..].iter().all(|&v| v == u64::MAX));
                    dst.extend_from_slice(&scratch[1..1 + n]);
                    if st >> 32 == 0 {
                        break;
                    }
                    let next = (st >> 32) as u32 - 1;
                    assert!(next > p && (next as usize) < data.len());
                    p = next;
                }
                assert_eq!(dst, &all[..count]);
            }
        }
    }
}
