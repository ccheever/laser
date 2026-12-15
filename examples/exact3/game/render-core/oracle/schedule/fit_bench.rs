mod k {
    include!("abi/rc.rs");
}
use std::hint::black_box;
use std::time::Instant;

// Each path starts a new frame, fits one camera and appends eight
// tiled passes. Include fresh per-frame storage in every iteration.
fn fit(which: u32) -> u64 {
    let d = DepthTargets::new(&["shadow", "b"], &[(SHADOW_SIZE, false), ([64, 64], true)]);
    let mut declared = [0; 13];
    assert_eq!(
        k::rc_depth_targets_new(2, &[32, 32, 0, 64, 64, 1], &mut declared).unwrap(),
        0
    );
    let mut sum = 0;
    for i in 0..20000 {
        let mut matrix = SHADOW_MATRIX;
        matrix[0] = black_box(i as f32);
        let words = matrix.map(f32::to_bits);
        if which == 2 || which == 1 {
            let mut cameras = [0; 68];
            let mut tiles = [0; 1345];
            if which == 2 {
                assert_eq!(
                    k::rc_fitted_camera(&declared, 0, &words, &mut cameras).unwrap(),
                    0
                );
                for x in 0..8 {
                    assert_eq!(
                        k::rc_fitted_push_tile(&declared, 1, &words, 8 * x, 0, 8, 64, &mut tiles)
                            .unwrap(),
                        0
                    );
                }
            } else {
                assert_eq!(rust_camera(&declared, 0, &words, &mut cameras), 0);
                for x in 0..8 {
                    assert_eq!(
                        rust_push(&declared, 1, &words, [8 * x, 0, 8, 64], &mut tiles),
                        0
                    );
                }
            }
            let t = black_box(&tiles);
            sum += u64::from(black_box(&cameras)[1]) + u64::from(t[0]);
            for row in t[1..].chunks_exact(21).take(t[0] as usize) {
                sum += u64::from(row[1] ^ row[5]);
            }
        } else {
            let mut cameras = [None; 2];
            let mut tiles = Vec::new();
            let mut f = Fitted {
                cameras: &mut cameras,
                tiles: &mut tiles,
                names: d.names,
                sizes: &d.sizes[..2],
                tiled: &d.tiled[..2],
            };
            f.camera(0, matrix);
            for x in 0..8 {
                f.push_tile(1, matrix, [8 * x, 0, 8, 64]);
            }
            let t = black_box(&tiles);
            sum += u64::from(black_box(&cameras)[0].unwrap()[0].to_bits()) + t.len() as u64;
            for row in t {
                sum += u64::from(row.rect[0] ^ row.camera[0].to_bits());
            }
        }
    }
    sum
}

#[inline(never)]
fn rust_camera(d: &[u32], n: usize, m: &[u32], a: &mut [u32]) -> u32 {
    if d.len() < 13 {
        return 3;
    }
    if d[0] > 4 || n >= d[0] as usize || d[n * 3 + 3] != 0 {
        return 4;
    }
    let at = n * 17;
    if m.len() != 16 || a.len() < at + 17 {
        return 3;
    }
    a[at + 1..at + 17].copy_from_slice(m);
    a[at] = 1;
    0
}

#[inline(never)]
fn rust_push(d: &[u32], n: usize, m: &[u32], rect: [u32; 4], a: &mut [u32]) -> u32 {
    if d.len() < 13 || a.is_empty() {
        return 3;
    }
    if d[0] > 4 || n >= d[0] as usize || d[n * 3 + 3] != 1 {
        return 5;
    }
    let count = a[0];
    if count >= 64 {
        return 6;
    }
    let [x, y, w, h] = rect;
    let (width, height) = (d[n * 3 + 1], d[n * 3 + 2]);
    if w == 0 || h == 0 || x > width || y > height || w > width - x || h > height - y {
        return 7;
    }
    let at = count as usize * 21 + 1;
    if m.len() != 16 || a.len() < at + 21 {
        return 3;
    }
    a[at] = n as u32;
    a[at + 1..at + 5].copy_from_slice(&rect);
    a[at + 5..at + 21].copy_from_slice(m);
    a[0] = count + 1;
    0
}

fn main() {
    eprintln!(
        "frames=20000 rust_camera={} rust_tile={} K=5652 bytes",
        size_of::<[Option<[f32; 16]>; 2]>(),
        size_of::<depth_fit::DepthTile>()
    );
    println!("round,first,shipping_ns,equivalent_ns,k_ns,control_ns,checksum");
    let expected = fit(0);
    for round in 0..24 {
        let mut ns = [0; 4];
        for j in 0..4 {
            let which = (round + j) % 4;
            let start = Instant::now();
            let value = fit(black_box(which));
            ns[which as usize] = start.elapsed().as_nanos();
            assert_eq!(value, expected);
        }
        if round >= 3 {
            println!(
                "{},{},{},{},{},{},{}",
                round - 3,
                round % 4,
                ns[0],
                ns[1],
                ns[2],
                ns[3],
                expected
            );
        }
    }
}
