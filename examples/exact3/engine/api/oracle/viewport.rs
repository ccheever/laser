use super::*;

pub fn check(seed: &mut u64) {
    let errors = [
        "",
        "viewport width, height, and font must be finite and positive",
        "safe area insets must be finite and non-negative",
        "keyboard_height must be finite and non-negative",
        "layout region inset must be finite",
        "viewport fold posture must be 0 (continuous) or 1 (folded)",
        "viewport fold cols and rows must each be at least 1",
        "viewport fold grid exceeds maximum 4 segments",
        "1x1 viewport fold must carry 0 segments",
        "viewport fold segment_count must equal cols * rows",
        "viewport fold hinge coordinates must be finite and non-negative",
        "viewport fold segment rect must have finite non-negative dimensions",
    ];
    let mut hit = [0; 12];
    for i in 0..20000 {
        let packed = match i % 8 {
            0 => random(seed) as u32,
            1 => 0x04020201,
            2 => 0x02010200,
            3 => 0x01010100,
            4 => 0x00ffff00,
            5 => 0x00000200,
            6 => 0x03020201,
            _ => 0x00010100,
        };
        let field = (random(seed) >> 32) as u32 % 7;
        let v = match i % 5 {
            0 => f32::NAN,
            1 => f32::INFINITY,
            2 => -0.,
            _ => f32::from_bits(random(seed) as u32),
        };
        let mut s = ViewportSample::default();
        let f = &mut s.fold;
        [f.posture, f.cols, f.rows, f.segment_count] = packed.to_le_bytes();
        match field {
            0 => s.width = v,
            1 => s.safe_area.right = v,
            2 => s.keyboard_height = v,
            3 => s.regions = LayoutRegions::some([[0., 0., 0., v]; 5]),
            4 => f.hinge_w = v,
            5 => f.hinge_y = v,
            _ => {}
        }
        for (j, r) in f.segments.iter_mut().enumerate() {
            *r = SegmentRect::new((j+1) as f32, 0., 5., if j==3 {v} else {5.});
        }
        let x = ((random(seed) >> 32) % 5) as u8;
        let y = ((random(seed) >> 32) % 5) as u8;
        let segment = f.segment(x,y).map_or(0, |r| r.x.to_bits());
        let error = s.validate().err().unwrap_or("");
        let code = errors.iter().position(|&e| e==error).unwrap();
        hit[code]+=1;
        assert_eq!(k::ea_sample_probe(packed,field,v.to_bits(),x,y).unwrap(), code as u32 | segment);
    }
    assert!(hit.iter().all(|n| *n>0));
    println!("{} viewport cases matched {hit:?}",hit.iter().sum::<i32>());
}
