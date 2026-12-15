use exact_core::layout_seam::{
    driver::{OwnerBlock, ScrollBounds},
    LayoutEnv, LayoutRegions, SegmentRect, ViewportFold,
};
const MESSAGES: [&str; 12] = [
    "viewport fold posture must be 0 (continuous) or 1 (folded)",
    "viewport fold cols and rows must each be at least 1",
    "viewport fold grid exceeds maximum 4 segments",
    "1x1 viewport fold must carry 0 segments",
    "viewport fold segment_count must equal cols * rows",
    "viewport fold hinge coordinates must be finite and non-negative",
    "viewport fold segment rect must have finite non-negative dimensions",
    "layout region inset must be finite",
    "safe_area inset must be finite and non-negative",
    "viewport dimension must be finite and non-negative",
    "keyboard_gap must be finite and non-negative",
    "keyboard_height must be finite and non-negative",
];
fn code(result: Result<(), &str>) -> u32 {
    result.err().map_or(0, |s| {
        1 + MESSAGES.iter().position(|&msg| s == msg).unwrap() as u32
    })
}
fn observe(e: LayoutEnv, data: &mut Vec<u32>) {
    let f = e.fold;
    data.extend(e.safe_area.map(f32::to_bits));
    data.extend(e.viewport.map(f32::to_bits));
    data.extend([
        e.keyboard_gap.to_bits(),
        e.keyboard_height.to_bits(),
        e.regions.present as u32,
    ]);
    data.extend(e.regions.edges.into_iter().flatten().map(f32::to_bits));
    data.extend([
        f.posture as u32,
        f.cols as u32,
        f.rows as u32,
        f.separating as u32,
        f.segment_count as u32,
    ]);
    data.extend([f.hinge_x, f.hinge_y, f.hinge_w, f.hinge_h].map(f32::to_bits));
    for r in f.segments {
        data.extend([r.x, r.y, r.width, r.height].map(f32::to_bits));
    }
    data.extend([
        code(e.validate()),
        code(f.validate()),
        code(e.regions.validate()),
        f.active_segments().len() as u32,
    ]);
    data.extend(e.safe_area_units().unwrap_or([-1; 4]).map(|v| v as u32));
    let split = f.vertical_split_bounds(e.viewport[0]);
    data.extend(split.map_or([u32::MAX; 3], |(a, b, c)| {
        [a.to_bits(), b.to_bits(), c.to_bits()]
    }));
    for (x, y) in [(0, 0), (1, 0), (0, 1), (1, 1), (3, 0), (0, 3), (4, 1)] {
        data.push(
            f.segment(x, y)
                .map_or(4, |_| (y as u32 * f.cols as u32) + x as u32),
        );
    }
    let owner = OwnerBlock::from_points(e.viewport[0], e.viewport[1], e.safe_area, true);
    data.extend(owner.map_or([u32::MAX; 2], |o| {
        [o.size.width as u32, o.size.height as u32]
    }));
}
pub fn collect() {
    let mut e = LayoutEnv {
        safe_area: [1.25, 2., 3., 4.],
        viewport: [900., 700.],
        ..Default::default()
    };
    let mut data = Vec::new();
    observe(e, &mut data);
    e.fold = ViewportFold {
        posture: 1,
        cols: 2,
        rows: 1,
        separating: true,
        hinge_x: 455.5,
        hinge_w: 0.,
        segment_count: 2,
        ..Default::default()
    };
    e.fold.segments[0] = SegmentRect::new(0., 0., 455.5, 480.);
    e.fold.segments[1] = SegmentRect::new(455.5, 0., 444.5, 480.);
    e.regions.present = true;
    for (cols, rows, n) in [
        (0, 1, 0),
        (1, 0, 0),
        (1, 1, 1),
        (1, 1, 0),
        (2, 1, 1),
        (2, 1, 2),
        (1, 2, 2),
        (2, 2, 4),
        (1, 4, 4),
        (4, 1, 4),
        (2, 3, 6),
        (255, 255, 255),
    ] {
        let mut v = e;
        v.fold.cols = cols;
        v.fold.rows = rows;
        v.fold.segment_count = n;
        observe(v, &mut data);
        v.fold.posture = 2;
        observe(v, &mut data);
    }
    for value in [
        f32::NAN,
        f32::INFINITY,
        f32::NEG_INFINITY,
        -1.,
        -0.,
        0.,
        1. / 128.,
        1.5,
        455.25,
        33554430.,
        33554432.,
    ] {
        for field in 0..15 {
            let mut v = e;
            match field {
                0 => v.safe_area[2] = value,
                1 => v.viewport[0] = value,
                2 => v.keyboard_height = value,
                3 => v.keyboard_gap = value,
                4 => v.regions.edges[4][3] = value,
                5 => v.fold.hinge_x = value,
                6 => v.fold.hinge_w = value,
                7 => v.fold.segments[1].width = value,
                8 => v.fold.segments[1].x = value,
                9 => v.fold.segments[0].y = value,
                10 => {
                    v.fold.segments[0].width = 0.;
                    v.fold.hinge_w = value
                }
                11 => {
                    v.fold.separating = false;
                    v.fold.hinge_x = value
                }
                12 => {
                    v.regions.present = false;
                    v.regions.edges[0][0] = value
                }
                13 => v.safe_area[3] = value,
                _ => v.fold.segments[2].height = value,
            }
            observe(v, &mut data);
        }
    }
    std::fs::write(
        "environment.bin",
        data.into_iter()
            .flat_map(u32::to_le_bytes)
            .collect::<Vec<_>>(),
    )
    .unwrap();
    let mut bytes = Vec::new();
    let owner = OwnerBlock::from_points(50., 70., [4., 5., 8., 9.], false).unwrap();
    for x in [-40, 0, 1, 200, 600, 3199, 5000] {
        for w in [0, 20, 600, 3300, 5000] {
            let y = x + 1;
            let h = w + 5;
            for k in [x, y, w, h] {
                bytes.extend(i64::to_le_bytes(k));
            }
            for value in owner.overlap(x, y, w, h) {
                bytes.extend(value.to_le_bytes());
            }
        }
    }
    for port in [i32::MIN, -1, 0, 1, i32::MAX] {
        for extent in [i32::MIN, -1, 0, 1, i32::MAX] {
            let bounds = ScrollBounds {
                width: port,
                overflow_width: extent,
                ..Default::default()
            };
            bytes.extend(port.to_le_bytes());
            bytes.extend(extent.to_le_bytes());
            bytes.extend(bounds.travel().0.to_le_bytes());
        }
    }
    std::fs::write("owner.bin", bytes).unwrap();
}

pub fn regions() {
    let mut data = Vec::new();
    let safe = [1., 2., 3., 4.];
    for i in 0..6 {
        let mut r = LayoutRegions::some(core::array::from_fn(|a| {
            core::array::from_fn(|b| (a * 4 + b) as f32 + 0.125)
        }));
        match i {
            0 => r = LayoutRegions::none(),
            1 => r.edges[4][3] = -1.,
            2 => r.edges[0][0] = f32::INFINITY,
            3 => r.edges[2][2] = 33554432.,
            4 => r.edges[0][2] = -0.,
            _ => (),
        }
        let mut f = ViewportFold::continuous();
        f.cols = i;
        data.extend([
            f.is_vertical_split() as u8,
            r.present as u8,
            r.units().is_some() as u8,
        ]);
        for v in r.edges.into_iter().flatten() {
            data.extend(v.to_bits().to_le_bytes());
        }
        for v in r.units().unwrap_or_default().into_iter().flatten() {
            data.extend(v.to_le_bytes());
        }
        for region in 0..7 {
            for edge in 0..6 {
                data.extend(
                    r.inset_or(region, edge, safe)
                        .map_or(1u64 << 32, |v| v.to_bits() as u64)
                        .to_le_bytes(),
                );
            }
        }
    }
    std::fs::write("regions.bin", data).unwrap();
}
