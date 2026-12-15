// Seeded differential for the production readers. The oracle is compiled
// against the unmodified package, separately from the native K archive.
#![allow(dead_code, unused_imports, unused_macros)]
mod text;
mod golden {
    include!("wire.rs");
    pub fn sample(src: &[u8]) -> Vec<u8> {
        let mut row = Vec::with_capacity(192);
        case(&mut row, src);
        row
    }
}
use exact_game_3d::ShadowQualityFault;
include!("fault.rs");

struct Seed(u64);
impl Seed {
    fn next(&mut self) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 as usize
    }
}

fn wire(rng: &mut Seed, i: usize) -> bool {
    let mut input = Vec::with_capacity(64);
    let damaged = rng.next() % 8;
    for (j, n) in [4, 1, 1, 1, 1, 1, 1, 3].into_iter().enumerate() {
        let tag = if i % 3 == 0 && j == damaged {
            (i / 3) as u8
        } else {
            (rng.next() & 1) as u8
        };
        input.push(tag);
        if tag == 1 {
            for _ in 0..n {
                let bits = match rng.next() % 32 {
                    0 => 0x8000_0000u32,
                    1 => 0x7f80_0000,
                    2 => 0x7f80_0001,
                    3 => 0xffcf_1234,
                    _ => rng.next() as u32,
                };
                input.extend(bits.to_le_bytes());
            }
        }
    }
    if i % 3 == 1 {
        input.truncate(rng.next() % (input.len() + 1));
    }
    if i % 5 == 0 {
        input.extend((rng.next() as u32).to_le_bytes());
    }
    let row = golden::sample(&input);
    let word = |at: usize| u32::from_le_bytes(row[at..at + 4].try_into().unwrap());
    let code = word(4);
    let pos = word(8) as u64;
    for skip in [true, false] {
        let mut w = [0xa5a5a5a5; 14];
        let reply = k::g3_override_read(&input, skip, &mut w).unwrap();
        assert_eq!(
            (reply.status, reply.detail, reply.completed, reply.remaining),
            ((code != 0) as u32, code, pos, input.len() as u64 - pos),
            "wire {i} {input:?} skip {skip}"
        );
        let want = if skip || code != 0 {
            [0xa5a5a5a5; 14]
        } else {
            std::array::from_fn(|j| word(76 + 4 * j))
        };
        assert_eq!(w, want, "fields {i} {input:?}");
        if !skip && code == 0 {
            let v = k::G3Override {
                mask: w[0],
                base_r: w[1],
                base_g: w[2],
                base_b: w[3],
                base_a: w[4],
                metallic: w[5],
                roughness: w[6],
                clearcoat: w[7],
                translucency: w[8],
                pattern_scale: w[9],
                pattern_strength: w[10],
                emissive_r: w[11],
                emissive_g: w[12],
                emissive_b: w[13],
            };
            let mut buf = [0xa5; 60];
            assert_eq!(
                k::g3_override_encode(&v, &mut buf).unwrap() as u64,
                pos,
                "size {i} {input:?}"
            );
            assert_eq!(buf, &row[132..], "canonical {i} {input:?}");
        }
    }
    code == 0
}

fn shader(rng: &mut Seed, i: usize) -> (bool, bool) {
    let atoms: &[&[u8]] = &[
        b"",
        b" ",
        b"   ",
        b"\t",
        b"\r",
        b"\r\n",
        b"\n",
        b"//",
        b"/",
        b" / / ",
        b"//x\r\n",
        b"{}",
        b"/**/",
        b"let a = 1;",
        b"\x00",
        b"\x7f",
        "🌔".as_bytes(),
        "é".as_bytes(),
        "界".as_bytes(),
    ];
    let mut input = Vec::with_capacity(256);
    for _ in 0..rng.next() % 27 {
        input.extend_from_slice(atoms[rng.next() % atoms.len()]);
    }
    if i % 16 == 0 {
        input.push((i / 16) as u8);
    }
    if i % 4096 == 1 {
        input.extend(vec![b' '; 8192]);
    }
    let cap = rng.next() % 129;
    let mut want = [0xa5; 129];
    let parsed = std::str::from_utf8(&input);
    let count = parsed.map_or(u64::MAX, |s| text::keep(s, &mut want[..cap]) as u64);
    let mut got = [0xa5; 129];
    assert_eq!(
        k::g3_keep(&input, &mut got[..cap]).unwrap(),
        count,
        "keep {i} {input:?}"
    );
    assert_eq!(got, want, "prefix {i} {input:?}");
    if count < cap as u64 {
        want[count as usize..cap].fill(0);
    }
    for op in 0..3 {
        got.fill(0xa5);
        let n = match op {
            0 => k::g3_kept(&input, &mut got[..cap]),
            _ => k::g3_shader(&input, op == 2, &mut got[..cap]),
        }
        .unwrap();
        assert_eq!(
            n,
            if op == 2 { 0 } else { count },
            "text {op} {i} {input:?}"
        );
        assert_eq!(
            got,
            if op == 2 { [0xa5; 129] } else { want },
            "bytes {op} {i} {input:?}"
        );
    }
    let anchors = [
        "let angle = (base_ign + temporal) * 6.2831853;",
        "let dz_duv = lit_rpdb_dz_duv(m, dw_dx, dw_dy);",
        "if (blend_uv > 1e-5 && edge > band_start) {",
        "let dz_n = lit_rpdb_dz_duv(m_next, dw_dx, dw_dy);",
    ];
    let faults = [
        Some(ShadowQualityFault::SkipVogelRotation),
        Some(ShadowQualityFault::SkipReceiverPlaneBias),
        Some(ShadowQualityFault::SkipCascadeBlend),
        None,
    ];
    let tag = rng.next() % 4;
    let missing = i % 1024 == 2 && tag != 3;
    if !missing {
        for _ in 0..1 + rng.next() % 3 {
            input.extend_from_slice(anchors[tag].as_bytes());
            input.extend_from_slice(anchors[rng.next() % 4].as_bytes());
        }
    }
    let result = std::str::from_utf8(&input)
        .map(|s| std::panic::catch_unwind(|| apply_high_shadow_fault(s.to_owned(), faults[tag])));
    let mut actual = [0xa5; 1024];
    let n = k::g3_sun_fault(&input, tag as u32, &mut actual[..cap]).unwrap();
    match result {
        Ok(Ok(s)) => {
            assert_eq!(n, s.len() as u64, "length {i} {input:?}");
            let end = cap.min(s.len());
            assert_eq!(&actual[..end], &s.as_bytes()[..end], "edits {i} {input:?}");
            assert!(
                actual[end..].iter().all(|&x| x == 0xa5),
                "tail {i} {input:?}"
            );
        }
        Ok(Err(_)) => assert!(missing && n == u64::MAX, "anchor {i} {input:?}"),
        Err(_) => assert_eq!(n, u64::MAX - 1, "utf8 {i} {input:?}"),
    }
    (count == u64::MAX, missing)
}
fn main() {
    let default = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |e| {
        if !e.to_string().ends_with("anchor missing") {
            default(e);
        }
    }));
    let mut rng = Seed(0xd6195e33c1f2450b);
    let (mut rows, mut valid, mut utf8, mut missing) = (0, 0, 0, 0);
    for i in 0..1_000_000 {
        valid += wire(&mut rng, i) as usize;
        let (bad, absent) = shader(&mut rng, i);
        utf8 += bad as usize;
        missing += absent as usize;
        rows += 1;
    }
    println!("{rows} {valid} {utf8} {missing}");
}
