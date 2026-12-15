use exact_game_math as m;
use m::Lerp;
use std::io::{BufWriter, Write};
fn bits(x: f32) -> u32 {
    if x.is_nan() {
        0x7fc00000
    } else {
        x.to_bits()
    }
}

fn scalars(a: f32, b: f32, t: f32) -> [u32; 16] {
    [
        bits(a.lerp(b, t)),
        bits(m::sin(a)),
        bits(m::cos(a)),
        bits(m::tan(a)),
        bits(m::asin(a)),
        bits(m::acos(a)),
        bits(m::atan(a)),
        bits(m::exp(a)),
        bits(m::ln(a)),
        bits(m::log2(a)),
        bits(m::floor(a)),
        bits(m::ceil(a)),
        bits(m::round(a)),
        bits(m::sqrt(a)),
        bits(m::atan2(a, b)),
        bits(m::powf(a, b)),
    ]
}

fn reference(src: &[u32]) -> Vec<u32> {
    let [a, b, t] = std::array::from_fn(|i| f32::from_bits(src[i]));
    use m::{Pose, Quat, Vec2, Vec3};
    let mut out = Vec::from(scalars(a, b, t));
    let u = Vec2::new(a, b);
    let v = Vec2::new(t, a);
    let c = f32::from_bits(src[0] ^ 0x3fac31ce);
    let d = f32::from_bits(src[1] ^ 0x3e3779b9);
    let x = Vec3::new(a, b, c);
    let y = Vec3::new(t, d, a);
    let z = Vec3::new(b, c, d);
    let q = Quat {
        x: a,
        y: b,
        z: c,
        w: d,
    };
    let h = Quat {
        x: t,
        y: c,
        z: d,
        w: a,
    };
    let p = Pose {
        translation: x,
        rotation: q,
        scale: z,
    };
    let other = Pose {
        translation: y,
        rotation: h,
        scale: x,
    };
    let changed = src[1] & 1 != 0;
    fn v2(v: Vec2) -> [u32; 2] {
        [v.x, v.y].map(bits)
    }
    fn v3(v: Vec3) -> [u32; 3] {
        [v.x, v.y, v.z].map(bits)
    }
    fn quat(v: Quat) -> [u32; 4] {
        [v.x, v.y, v.z, v.w].map(bits)
    }
    fn pose(v: Pose) -> [u32; 10] {
        let Pose {
            translation: t,
            rotation: q,
            scale: s,
        } = v;
        [t.x, t.y, t.z, q.x, q.y, q.z, q.w, s.x, s.y, s.z].map(bits)
    }
    out.extend(v2(u + v));
    out.extend(v2(u - v));
    out.extend(v2(u * v));
    out.extend(v2(u * t));
    out.extend(v2(u / t));
    out.extend(v2(-u));
    out.extend(v2(u.normalize_or_zero()));
    out.extend(v2(u.lerp(v, t)));
    out.push(bits(u.dot(v)));
    out.push(bits(u.length()));
    out.push(bits(u.length_squared()));
    out.extend(v3(x + y));
    out.extend(v3(x - y));
    out.extend(v3(x * y));
    out.extend(v3(x * t));
    out.extend(v3(x / t));
    out.extend(v3(-x));
    out.extend(v3(x.normalize_or_zero()));
    out.extend(v3(x.lerp(y, t)));
    out.push(bits(x.dot(y)));
    out.push(bits(x.length()));
    out.push(bits(x.length_squared()));
    out.extend(v2(u.rotate(t)));
    out.extend(v3(x.cross(y)));
    out.extend(quat(Quat::from_axis_angle(x, t)));
    out.extend(quat(Quat::from_columns(x, y, z)));
    out.extend(quat(q.unit()));
    out.extend(quat(q.normalize()));
    out.extend(quat(q.inverse()));
    out.extend(quat(q * h));
    out.extend(quat(q.lerp(h, t)));
    out.extend(v3(q.rotate(y)));
    out.push(bits(q.dot(h)));
    out.push(bits(q.length()));
    out.extend(v3(p.transform(y)));
    out.extend(pose(p.admitted()));
    out.extend(pose(p.compose(other)));
    out.extend(pose(p.lerp(other, t)));
    out.extend(pose(Pose::between(p, other, t, changed)));
    out.extend(pose(Pose::between_unsigned(p, other, t, changed)));
    out.extend(pose(Pose::between_as_given(p, other, t, changed)));
    out.push(p.admission_keeps_bits() as u32);
    out.push(m::mix::exact_colour_weight(t));
    out.push(m::mix::exact_colour(src[0], src[1], t));
    out.push((src[0] as u8).lerp(src[1] as u8, t) as u32);
    out.push(bits(m::mix::pose::exact_pose_mix(a, b, t)));
    out
}

fn main() {
    let mut file = BufWriter::new(std::fs::File::create("cases.bin").unwrap());
    let mut count = 0;
    let mut check = |src: &[u32]| {
        let want = reference(src);
        for x in [src.len() as u32, want.len() as u32]
            .iter()
            .chain(src)
            .chain(&want)
        {
            file.write_all(&x.to_le_bytes()).unwrap();
        }
        count += 1;
    };
    let edge = [
        0,
        0x80000000,
        1,
        2,
        0x7fffff,
        0x800000,
        0x3f7fffff,
        0x3f800000,
        0x3f800001,
        0x40000000,
        0x7f7fffff,
        0xff7fffff,
        0x7f800000,
        0xff800000,
        0x7fc00000,
        0xffc00001,
        0x7f800001,
        0xff800001,
        1e8f32.to_bits(),
        1e38f32.to_bits(),
    ];
    for a in edge {
        for b in edge {
            for t in [0, 0x80000000, 0x3f000000, 0x3f7fffff, 0x3f800000] {
                check(&[a, b, t]);
            }
        }
    }
    let mut seed = 0x917abe33u32;
    let mut next = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        seed
    };
    for cut in [
        0x502364ce_u32,
        0x552f6dfd,
        0x39800000,
        0x3f490fda,
        0x4016cbe3,
        0x407b53d1,
        0x40afeddf,
        0x40e231d5,
        0x4dc90fdb,
        0x4c800000,
        0x42b17218,
        0x42cff1b5,
        0x3f800000,
        0x3f980000,
        0x3f300000,
        0x401c0000,
        0x3ee00000,
        0x3eb17218,
        0x3f851592,
        0x3f9cc471,
        0x3fddb3d7,
    ] {
        for x in cut - 4..=cut + 4 {
            for y in [0x3f000000, 0xc0400000, 0x4d000001, 0xcd000001] {
                check(&[x, y, 0]);
                check(&[x | 0x80000000, y, 0]);
            }
        }
    }
    for _ in 0..50000 {
        let a = (next() as i32 as f32) / 268435456.0;
        let b = (next() as i32 as f32) / 67108864.0;
        check(&[a.to_bits(), b.to_bits(), next()]);
    }
    for _ in 0..50000 {
        check(&[next(), next(), next()]);
    }
    println!("Rust {count} cases");
    let mut extra = BufWriter::new(std::fs::File::create("scalars.bin").unwrap());
    for i in 0..1_000_000 {
        let mut src = [next(), next(), next()];
        // Include both sides of branch cuts, large reductions, ties and invalid domains.
        let boundary = [
            0x32800000, 0x32800001, 0x4affffff, 0xbfc00000, 0x3fc00000, 0x6a09e668, 0xc2cff1b4,
            0x7f7fffff, 0x7f800000, 0x3f800001, 0x80000001, 0x7f800001, 0x7e967699, 0x7b400000,
            0x00000001, 0x80000000,
        ];
        if i < boundary.len() {
            src = [boundary[i], 0, 0x3f000000];
        }
        if i == 16 {
            src = [0xc1000000, 0x3eaaaaab, 0];
        }
        if i == 17 {
            src = [0x40000000, (-149.0f32).to_bits(), 0];
        }
        if i == 18 {
            src = [0x80000000, (-3.0f32).to_bits(), 0];
        }
        if i == 19 {
            src = [0xc0000000, 16777216f32.to_bits(), 0];
        }
        let [a, b, t] = src.map(f32::from_bits);
        for v in src.into_iter().chain(scalars(a, b, t)) {
            extra.write_all(&v.to_le_bytes()).unwrap();
        }
    }
}
