// Each request records the answer and state of the same Rust owner.
use depth_fit::{DepthTargets, Fitted};
use std::panic::AssertUnwindSafe;

fn declarations() {
    static NAMES: [&str; 5] = ["a", "b", "c", "d", "e"];
    for n in 0..=5usize {
        for mask in 0..1 << n {
            for bad in 0..3 {
                let specs: Vec<_> = (0..n)
                    .map(|i| {
                        let w = if bad == 1 && i + 1 == n {
                            0
                        } else {
                            32 + i as u32
                        };
                        ([w, 64], mask & (1 << i) != 0)
                    })
                    .collect();
                let names = if bad == 2 { n.saturating_sub(1) } else { n };
                let mut row = vec![names as u32, n as u32];
                for (size, tiled) in &specs {
                    row.extend([size[0], size[1], *tiled as u32]);
                }
                row.resize(17, 0);
                match catch_unwind(|| DepthTargets::new(&NAMES[..names], &specs)) {
                    Ok(d) => {
                        row.extend([0, d.names.len() as u32]);
                        for i in 0..4 {
                            row.extend([d.sizes[i][0], d.sizes[i][1], d.tiled[i] as u32]);
                        }
                    }
                    Err(e) => {
                        let status = match reason(e).as_str() {
                            "declare at most four depth targets, each of a positive size" => 1,
                            "declare non-tiled depth targets before tiled depth targets" => 2,
                            other => panic!("{other}"),
                        };
                        row.push(status);
                        row.extend([u32::MAX; 13]);
                    }
                }
                words("declare", &row);
            }
        }
    }
}

fn fits() {
    let d = DepthTargets::new(
        &["shadow", "b", "c", "d"],
        &[
            (SHADOW_SIZE, false),
            ([64, 64], false),
            ([64, 64], true),
            ([128, 128], true),
        ],
    );
    let mut cameras = [None; 4];
    let mut tiles = Vec::new();
    let mut f = Fitted {
        cameras: &mut cameras,
        tiles: &mut tiles,
        names: d.names,
        sizes: &d.sizes,
        tiled: &d.tiled,
    };
    let mut requests = vec![
        (0, 0, [0; 4]),
        (0, 1, [0; 4]),
        (0, 0, [0; 4]),
        (0, 2, [0; 4]),
        (0, 4, [0; 4]),
        (1, 0, [0, 0, 1, 1]),
        (1, 5, [1; 4]),
        (1, 2, [64, 32, 1, 1]),
        (1, 2, [0, 0, 0, 1]),
        (1, 2, [u32::MAX, 0, 2, 2]),
    ];
    for i in 0..65 {
        requests.push((1, 2 + i % 2, [i, 0, 1, 64]));
    }
    requests.extend([(1, 0, [0; 4]), (1, 2, [0; 4]), (0, 0, [0; 4])]);
    for (j, (mode, n, rect)) in requests.into_iter().enumerate() {
        let mut matrix = SHADOW_MATRIX;
        if j > 0 {
            matrix[1] = f32::from_bits(0x7f800000 + j as u32);
        }
        let mut data = vec![mode, n as u32];
        data.extend(rect);
        data.extend(matrix.map(f32::to_bits));
        let result = catch_unwind(AssertUnwindSafe(|| {
            if mode == 0 {
                f.camera(n as usize, matrix)
            } else {
                f.push_tile(n as usize, matrix, rect)
            }
        }));
        let status = match result {
            Ok(()) => 0,
            Err(e) => {
                let s = reason(e);
                if s.contains("use push_tile") {
                    4
                } else if s.contains("not declared tiled") {
                    5
                } else if s.contains("at most 64") {
                    6
                } else if s.contains("outside target extent") {
                    7
                } else {
                    panic!("{s}")
                }
            }
        };
        data.extend([status, f.tiles.len() as u32]);
        for m in f.cameras.iter() {
            data.push(m.is_some() as u32);
            data.extend(m.unwrap_or_default().map(f32::to_bits));
        }
        if let Some(last) = f.tiles.last() {
            data.push(last.target as u32);
            data.extend(last.rect);
            data.extend(last.camera.map(f32::to_bits));
        } else {
            data.extend([0; 21]);
        }
        words("fit", &data);
    }
    for t in f.tiles.iter() {
        let mut data = vec![t.target as u32];
        data.extend(t.rect);
        data.extend(t.camera.map(f32::to_bits));
        words("published", &data);
    }
}
