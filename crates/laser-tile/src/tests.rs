use super::*;

const ADD: &str = include_str!("../examples/vector_add.tile");
const ROW: &str = include_str!("../examples/row_sum.tile");
const GEMM: &str = include_str!("../examples/gemm.tile");
const Q4: &str = include_str!("../examples/q4_matvec.tile");

fn params(pairs: &[(&str, i64)]) -> Parameters {
    pairs
        .iter()
        .map(|(name, n)| (name.to_string(), *n))
        .collect()
}

#[test]
fn examples_round_trip() {
    for source in [ADD, ROW, GEMM, Q4] {
        let kernel = parse(source).unwrap();
        let text = print(&kernel);
        assert_eq!(parse(&text).unwrap(), kernel);
        assert_eq!(print(&parse(&text).unwrap()), text);
    }
}

struct Random(u64);
impl Random {
    fn word(&mut self) -> u32 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (self.0 >> 32) as u32
    }
    fn float(&mut self) -> f32 {
        let bits = self.word();
        f32::from_bits((bits & 0x807f_ffff) | ((112 + bits % 19) << 23))
    }
}
fn run(source: &str, p: &[(&str, i64)], buffers: &mut Buffers) {
    let instance = instantiate(&parse(source).unwrap(), &params(p)).unwrap();
    interpret(&instance, buffers).unwrap();
}
fn floats(buffer: &Buffer) -> &[f32] {
    if let Buffer::F32(values) = buffer {
        values
    } else {
        panic!("expected f32 output")
    }
}
fn assert_bits(actual: &[f32], expected: &[f32]) {
    assert_eq!(actual.len(), expected.len());
    for (i, (a, b)) in actual.iter().zip(expected).enumerate() {
        assert_eq!(a.to_bits(), b.to_bits(), "element {i}: {a} != {b}");
    }
}

#[test]
fn vector_add_random_and_multiple_schedules() {
    let mut random = Random(31);
    for n in [1, 7, 32, 53, 128] {
        let a: Vec<_> = (0..n).map(|_| random.float()).collect();
        let b: Vec<_> = (0..n).map(|_| random.float()).collect();
        let expected: Vec<_> = a.iter().zip(&b).map(|(a, b)| a + b).collect();
        for bn in [1, 4, 17, 64] {
            let mut buffers = Buffers::from([
                ("A".into(), Buffer::F32(a.clone())),
                ("B".into(), Buffer::F32(b.clone())),
                ("C".into(), Buffer::F32(vec![f32::NAN; n])),
            ]);
            run(ADD, &[("N", n as i64), ("BN", bn)], &mut buffers);
            assert_bits(floats(&buffers["C"]), &expected);
            assert_eq!(buffers["A"], Buffer::F32(a.clone()));
        }
    }
}

#[test]
fn row_sum_random_with_edges_and_tiled_order() {
    let mut random = Random(81);
    for (m, n, bm, bk) in [
        (1_usize, 1_usize, 1_i64, 1_usize),
        (7, 19, 3, 4),
        (11, 35, 4, 8),
        (3, 5, 8, 16),
    ] {
        let a: Vec<_> = (0..m * n).map(|_| random.float()).collect();
        let mut expected = Vec::new();
        for r in 0..m {
            let mut acc = 0.0_f32;
            for block in 0..n.div_ceil(bk) {
                let mut partial = 0.0_f32;
                for k in 0..bk {
                    if block * bk + k < n {
                        partial += a[r * n + block * bk + k];
                    }
                }
                acc += partial;
            }
            expected.push(acc);
        }
        let mut buffers = Buffers::from([
            ("A".into(), Buffer::F32(a)),
            ("C".into(), Buffer::F32(vec![f32::NAN; m])),
        ]);
        run(
            ROW,
            &[
                ("M", m as i64),
                ("N", n as i64),
                ("BM", bm),
                ("BK", bk as i64),
            ],
            &mut buffers,
        );
        assert_bits(floats(&buffers["C"]), &expected);
    }
}

#[test]
fn gemm_random_fp16_fp32_accumulation() {
    let mut random = Random(1);
    for (m, n, k) in [(1, 1, 1), (7, 9, 13), (16, 16, 32), (3, 5, 7)] {
        let a: Vec<_> = (0..m * k).map(|_| f32_to_f16(random.float())).collect();
        let b: Vec<_> = (0..k * n).map(|_| f32_to_f16(random.float())).collect();
        let mut expected = vec![0.0; m * n];
        for r in 0..m {
            for c in 0..n {
                for j in 0..k {
                    let product = f16_to_f32(a[r * k + j]) * f16_to_f32(b[j * n + c]);
                    expected[r * n + c] += product;
                }
            }
        }
        for (bm, bn, bk) in [(1, 1, 1), (4, 3, 5), (16, 16, 16)] {
            let mut buffers = Buffers::from([
                ("A".into(), Buffer::F16(a.clone())),
                ("B".into(), Buffer::F16(b.clone())),
                ("C".into(), Buffer::F32(vec![f32::NAN; m * n])),
            ]);
            run(
                GEMM,
                &[
                    ("M", m as i64),
                    ("N", n as i64),
                    ("K", k as i64),
                    ("BM", bm),
                    ("BN", bn),
                    ("BK", bk),
                ],
                &mut buffers,
            );
            assert_bits(floats(&buffers["C"]), &expected);
        }
    }
}

#[test]
fn q4_matvec_random_fused_dequantization() {
    let mut random = Random(99);
    for (m, q) in [(1, 1), (7, 3), (13, 7)] {
        let w: Vec<_> = (0..m * q)
            .map(|_| Q4Block {
                scale: f32_to_f16(random.float() / 16.0),
                qs: std::array::from_fn(|_| random.word() as u8),
            })
            .collect();
        let x: Vec<_> = (0..q * 32).map(|_| random.float()).collect();
        let mut expected = vec![0.0; m];
        for row in 0..m {
            for k in 0..q * 32 {
                let block = w[row * q + k / 32];
                let j = k % 32;
                let nibble = if j < 16 {
                    block.qs[j] & 15
                } else {
                    block.qs[j - 16] >> 4
                };
                let weight = f16_to_f32(block.scale) * (i32::from(nibble) - 8) as f32;
                let product = weight * x[k];
                expected[row] += product;
            }
        }
        for (bm, bb) in [(1, 1), (4, 2), (16, 4)] {
            let mut buffers = Buffers::from([
                ("W".into(), Buffer::Q4B32(w.clone())),
                ("X".into(), Buffer::F32(x.clone())),
                ("Y".into(), Buffer::F32(vec![f32::NAN; m])),
            ]);
            run(
                Q4,
                &[("M", m as i64), ("Q", q as i64), ("BM", bm), ("BB", bb)],
                &mut buffers,
            );
            assert_bits(floats(&buffers["Y"]), &expected);
        }
    }
}

#[test]
fn f16_every_encoding_and_every_adjacent_midpoint() {
    for bits in 0..=u16::MAX {
        let decoded = f16_to_f32(bits);
        let exp = (bits >> 10) & 31;
        let frac = bits & 1023;
        let magnitude = match exp {
            0 => (frac as f64) * 2.0_f64.powi(-24),
            31 if frac == 0 => f64::INFINITY,
            31 => f64::NAN,
            _ => (1024 + frac) as f64 * 2.0_f64.powi(exp as i32 - 25),
        };
        if magnitude.is_nan() {
            assert_eq!(
                decoded.to_bits(),
                ((bits as u32 & 0x8000) << 16) | 0x7f80_0000 | ((frac as u32) << 13)
            );
        } else {
            let expected = if bits & 0x8000 != 0 {
                -(magnitude as f32)
            } else {
                magnitude as f32
            };
            assert_eq!(decoded.to_bits(), expected.to_bits(), "decode {bits:04x}");
        }
        assert_eq!(f32_to_f16(decoded), bits, "round trip {bits:04x}");
    }
    for low in 0..0x7bff_u16 {
        let a = f16_to_f32(low);
        let b = f16_to_f32(low + 1);
        let mid = ((a as f64 + b as f64) / 2.0) as f32;
        let even = if low & 1 == 0 { low } else { low + 1 };
        for sign in [0_u16, 0x8000] {
            let signed = |n: f32| if sign != 0 { -n } else { n };
            assert_eq!(f32_to_f16(signed(mid)), even | sign, "tie {low:04x}");
            assert_eq!(
                f32_to_f16(signed(f32::from_bits(mid.to_bits() - 1))),
                low | sign
            );
            assert_eq!(
                f32_to_f16(signed(f32::from_bits(mid.to_bits() + 1))),
                (low + 1) | sign
            );
        }
    }
    assert_eq!(f32_to_f16(65520.0), 0x7c00);
    assert_eq!(
        f32_to_f16(f32::from_bits(65520.0_f32.to_bits() - 1)),
        0x7bff
    );
    assert_eq!(f32_to_f16(-65520.0), 0xfc00);
    assert_eq!(f32_to_f16(f32::from_bits(1)), 0);
    assert_eq!(f32_to_f16(f32::from_bits(0x8000_0001)), 0x8000);
}

#[test]
fn bf16_every_encoding_and_every_adjacent_midpoint() {
    for bits in 0..=u16::MAX {
        assert_eq!(bf16_to_f32(bits).to_bits(), (bits as u32) << 16);
        assert_eq!(
            f32_to_bf16(bf16_to_f32(bits)),
            bits,
            "round trip {bits:04x}"
        );
    }
    for low in 0..0x7f7f_u16 {
        let mid_bits = ((low as u32) << 16) | 0x8000;
        let even = if low & 1 == 0 { low } else { low + 1 };
        for sign in [0_u16, 0x8000] {
            let signed = |bits| f32::from_bits(bits | ((sign as u32) << 16));
            assert_eq!(f32_to_bf16(signed(mid_bits)), even | sign);
            assert_eq!(f32_to_bf16(signed(mid_bits - 1)), low | sign);
            assert_eq!(f32_to_bf16(signed(mid_bits + 1)), (low + 1) | sign);
        }
    }
    assert_eq!(f32_to_bf16(f32::from_bits(0x7f7f_8000)), 0x7f80);
    assert_eq!(f32_to_bf16(f32::from_bits(0x7f7f_7fff)), 0x7f7f);
    assert_eq!(f32_to_bf16(f32::from_bits(0x7f80_0001)), 0x7f81);
}

#[test]
fn q4_layout_all_scales_and_nibbles() {
    for scale in 0..=u16::MAX {
        let block = Q4Block {
            scale,
            qs: std::array::from_fn(|j| (j as u8) | ((15 - j) as u8) << 4),
        };
        assert_eq!(Q4Block::from_bytes(block.to_bytes()), block);
        assert_eq!(&block.to_bytes()[..2], &scale.to_le_bytes());
        let decoded = block.dequantize();
        for (j, &actual) in decoded.iter().enumerate() {
            let q = if j < 16 { j as i32 } else { (31 - j) as i32 };
            let expected = f16_to_f32(scale) * (q - 8) as f32;
            if expected.is_nan() {
                assert_eq!(actual.to_bits(), 0x7fc0_0000);
            } else {
                assert_eq!(
                    actual.to_bits(),
                    expected.to_bits(),
                    "scale={scale:04x}, j={j}"
                );
            }
        }
    }
}

fn reject(source: &str, p: &[(&str, i64)], code: &str) -> Diagnostic {
    let error = instantiate(&parse(source).unwrap(), &params(p)).unwrap_err();
    assert_eq!(error.code, code, "{error}");
    error
}
const ADD_PARAMS: &[(&str, i64)] = &[("N", 7), ("BN", 4)];

#[test]
fn reject_out_of_tile_store() {
    let source = ADD.replace("store C [pid0, pid1 * BN]", "store C [pid0, pid1 * BN + 1]");
    let error = reject(&source, ADD_PARAMS, "E_STORE_OWNERSHIP");
    assert!(error.message.contains("axis 1"));
    assert!(error.message.contains("pid1 * 4"));
    let source = ADD.replace("store C [pid0, pid1 * BN]", "store C [pid0, pid0 * BN]");
    reject(&source, ADD_PARAMS, "E_STORE_OWNERSHIP");
}

#[test]
fn reject_unmasked_edges_but_accept_divisible() {
    for source in [
        ADD.replacen("masked", "unmasked", 1),
        ADD.replace("= c masked", "= c unmasked"),
    ] {
        let error = reject(&source, ADD_PARAMS, "E_BOUNDS");
        assert!(error.message.contains("extent 7"));
        instantiate(&parse(&source).unwrap(), &params(&[("N", 8), ("BN", 4)])).unwrap();
    }
    let source = GEMM.replacen("tile [BM, BK] masked", "tile [BM, BK] unmasked", 1);
    reject(
        &source,
        &[
            ("M", 4),
            ("N", 8),
            ("K", 7),
            ("BM", 2),
            ("BN", 4),
            ("BK", 4),
        ],
        "E_BOUNDS",
    );
}

#[test]
fn reject_shape_mismatch_and_invalid_operations() {
    let source = ADD.replace(
        "b = load B [pid0, pid1 * BN] tile [1, BN]",
        "b = load B [pid0, pid1 * BN] tile [1, BN + 1]",
    );
    reject(&source, ADD_PARAMS, "E_TYPE");
    let source = GEMM.replace("tile [BK, BN] masked", "tile [BK + 1, BN] masked");
    reject(
        &source,
        &[
            ("M", 4),
            ("N", 8),
            ("K", 7),
            ("BM", 2),
            ("BN", 4),
            ("BK", 4),
        ],
        "E_TYPE",
    );
    reject(
        &ADD.replace("c = add a, b", "c = reduce sum a axis 2"),
        ADD_PARAMS,
        "E_TYPE",
    );
    reject(
        &ADD.replace("c = add a, b", "c = dequant_q4b32 a"),
        ADD_PARAMS,
        "E_TYPE",
    );
}

#[test]
fn reject_nonaffine_indices_and_bad_grid() {
    reject(
        &ADD.replace("load A [pid0, pid1 * BN]", "load A [pid0, pid1 * pid1]"),
        ADD_PARAMS,
        "E_AFFINE",
    );
    reject(
        &ADD.replace("grid [1, ceildiv(N, BN)]", "grid [1, N]"),
        ADD_PARAMS,
        "E_GRID",
    );
    reject(
        &ADD.replace("load A [pid0, pid1 * BN]", "load C [pid0, pid1 * BN]"),
        ADD_PARAMS,
        "E_ACCESS",
    );
    reject(
        &ADD.replace("store C [pid0, pid1 * BN]", "store A [pid0, pid1 * BN]"),
        ADD_PARAMS,
        "E_ACCESS",
    );
    reject(
        &ADD.replace("c = add a, b", "c = add missing, b"),
        ADD_PARAMS,
        "E_VALUE",
    );
}

#[test]
fn reject_bad_constants_and_loop_state() {
    reject(ADD, &[("N", 7)], "E_PARAMETER");
    reject(ADD, &[("N", 7), ("BN", 0)], "E_PARAMETER");
    reject(ADD, &[("N", 7), ("BN", 4), ("extra", 1)], "E_PARAMETER");
    reject(
        &ADD.replace("tile [1, BN];", "tile [1, 0];"),
        ADD_PARAMS,
        "E_SHAPE",
    );
    reject(&ADD.replace("N, BN)", "N, 0)"), ADD_PARAMS, "E_CONSTANT");
    let p = &[("M", 4), ("N", 8), ("BM", 2), ("BK", 4)];
    reject(&ROW.replace("yield next;", "yield;"), p, "E_LOOP");
    reject(&ROW.replace("yield next;", "yield a;"), p, "E_TYPE");
    reject(
        &ROW.replace("= result masked", "= next masked"),
        p,
        "E_VALUE",
    );
    reject(&ROW.replace("0 .. ceildiv(N, BK)", "2 .. 1"), p, "E_LOOP");
    reject(
        &ADD.replace(
            "a = load A [pid0, pid1 * BN]",
            "a = load A [pid0, pid1 * 9223372036854775807 * BN]",
        ),
        ADD_PARAMS,
        "E_OVERFLOW",
    );
}

#[test]
fn parser_reports_location_and_never_ignores_trailing_text() {
    for source in [
        "",
        "kernel",
        "kernel k { params [];",
        "kernel k { params []; grid [1,1]; x = unknown; }",
        "kernel k { params []; grid [1,1]; for k in 0 .. 1 carry () {} }",
        "é",
    ] {
        let e = parse(source).unwrap_err();
        assert_eq!(e.code, "E_PARSE");
        assert!(e.message.contains(':'));
    }
    assert!(parse(&format!("{ADD} garbage")).is_err());
}

mod operations;
#[path="tests/emitter.rs"]
mod emitter;
