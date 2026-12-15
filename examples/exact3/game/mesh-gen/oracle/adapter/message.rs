fn message(code: u32, i: usize, detail: u32, t: &[u32], external: Option<String>) -> String {
    let f = f32::from_bits(detail);
    match code {
        1 => "box center contains non-finite coordinates",
        2 => "box half_extents contains non-finite coordinates",
        3 => "box rotation angles must be finite",
        4 => "box half_extents must be strictly positive",
        5 => "gabled roof center contains non-finite coordinates",
        6 => "gabled roof parameters must be finite",
        7 => "gabled roof dimensions must be positive",
        8 => "arched roof center contains non-finite coordinates",
        9 => "arched roof parameters must be finite",
        10 => "arched roof requires positive dimensions and segments >= 2",
        11 => "cylinder base contains non-finite coordinates",
        12 => "cylinder top contains non-finite coordinates",
        13 => "cylinder radii must be finite",
        14 => "cylinder requires positive radii and segments >= 3",
        15 => "cylinder base and top must be distinct",
        16 => "wire p0 contains non-finite coordinates",
        17 => "wire p1 contains non-finite coordinates",
        18 => "wire requires finite sag, positive radius, segments >= 2, sides >= 3",
        19 => "wire endpoints must be distinct",
        20 => "wire sides overflow u32",
        21 => "foliage center contains non-finite coordinates",
        22 => "foliage cluster requires finite center/lean, positive radius, lobes >= 1",
        23 => "shape offset contains non-finite coordinates",
        24 => "shape rotation quaternion must be finite and non-zero",
        25 => "shape indices must form complete triangles",
        26 => "shape contains out-of-bounds vertex index",
        27 => return external.unwrap(),
        28 => "mesh storage exceeds portable slice limit",
        29 => "arched roof segments overflow",
        30 => "wire segment/side count overflow",
        33 => "arched roof vertex/index count overflow",
        34 => "cylinder vertex/index count overflow",
        35 => "wire vertex/index count overflow",
        36 => "foliage cluster vertex/index count overflow",
        41..=47 | 51..=57 => {
            let label = match code % 10 {
                1 | 2 => "push_quad",
                7 => "push_tri",
                3 => "arched roof",
                4 => "cylinder",
                5 => "wire",
                _ => "foliage cluster",
            };
            let item = if code < 50 { "vertex" } else { "index" };
            return format!("{label}: {item} count exceeds mesh limit");
        }
        67 => "mesh vertex count exceeds u32::MAX",
        68 => "height grid vertex count exceeds u32::MAX",
        70 => "mesh builder is empty or has incomplete triangles",
        71 => return format!("vertex {i} has non-finite position or normal"),
        72 => return format!("vertex {i} normal is not unit length ({f})"),
        73 => {
            return format!(
                "triangle {i} has out-of-bounds index {:?}",
                &t[3 * i..3 * i + 3]
            )
        }
        74 => return format!("triangle {i} is degenerate (2*area={f})"),
        _ => panic!("invalid K status {code}"),
    }
    .into()
}
