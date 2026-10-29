use super::*;

fn enabled() -> bool {
    std::env::var("LASER_TILE_DEVICE").as_deref() == Ok("1")
}

#[test]
fn every_16_bit_conversion_encoding_on_device() {
    if !enabled() {
        return;
    }
    for element in [ElementType::F16, ElementType::BF16] {
        let text = format!(
            "kernel conversions {{
          params [N, BN]; read A: {element}[1,N];
          write B: f32[1,N] tile [1,BN]; write C: {element}[1,N] tile [1,BN];
          grid [1,ceildiv(N,BN)];
          a = load A [pid0,pid1*BN] tile [1,BN] masked;
          b = convert a to f32; c = convert b to {element};
          store B [pid0,pid1*BN] = b masked;
          store C [pid0,pid1*BN] = c masked;
        }}"
        );
        let inst = instance(&text, &[("N", 65536), ("BN", 128)]);
        let mut buffers = synthetic_buffers(&inst);
        let bits = (0..=u16::MAX).collect();
        buffers.insert(
            "A".into(),
            if element == ElementType::F16 {
                Buffer::F16(bits)
            } else {
                Buffer::BF16(bits)
            },
        );
        differential_buffers(inst, 64, true, buffers, Envelope::BitExact);
    }
}

#[test]
fn every_q4_scale_and_nibble_on_device() {
    if !enabled() {
        return;
    }
    let inst = instance(
        "kernel dequant {
      params [N, BB]; read A: q4b32[1,N];
      write B: f32[1,N*32] tile [1,BB*32]; grid [1,ceildiv(N,BB)];
      a = load A [pid0,pid1*BB] tile [1,BB] masked;
      b = dequant_q4b32 a;
      store B [pid0,pid1*BB*32] = b masked;
    }",
        &[("N", 65536), ("BB", 64)],
    );
    let mut buffers = synthetic_buffers(&inst);
    let blocks = (0..=u16::MAX)
        .map(|scale| Q4Block {
            scale,
            qs: std::array::from_fn(|j| j as u8 | ((15 - j) as u8) << 4),
        })
        .collect();
    buffers.insert("A".into(), Buffer::Q4B32(blocks));
    differential_buffers(inst, 64, true, buffers, Envelope::BitExact);
}

#[test]
fn float_arithmetic_and_maximum_special_values_on_device() {
    if !enabled() {
        return;
    }
    for element in [ElementType::F32, ElementType::F16, ElementType::BF16] {
        for op in ["add", "sub", "mul", "div", "max"] {
            let text = format!(
                "kernel arithmetic {{params [N,BN]; read A: {element}[1,N]; read B: {element}[1,N];
              write C: {element}[1,N] tile [1,BN]; grid [1,ceildiv(N,BN)];
              a = load A [pid0,pid1*BN] tile [1,BN] masked;
              b = load B [pid0,pid1*BN] tile [1,BN] masked;
              c = {op} a,b; store C [pid0,pid1*BN] = c masked;
            }}"
            );
            let inst = instance(&text, &[("N", 67), ("BN", 32)]);
            differential(inst, 32, true, Envelope::BitExact);
        }
    }
    let text = "kernel special { params [N,BN]; read A: f32[1,N]; read B: f32[1,N];
      write C: f32[1,N] tile [1,BN]; grid [1,ceildiv(N,BN)];
      a = load A [pid0,pid1*BN] tile [1,BN] masked;
      b = load B [pid0,pid1*BN] tile [1,BN] masked;
      c = max a,b; store C [pid0,pid1*BN] = c masked;
    }";
    let inst = instance(text, &[("N", 7), ("BN", 8)]);
    let buffers = Buffers::from([
        (
            "A".into(),
            Buffer::F32(vec![
                -0.0,
                0.0,
                -0.0,
                f32::from_bits(0xff800001),
                1.0,
                f32::INFINITY,
                f32::NEG_INFINITY,
            ]),
        ),
        (
            "B".into(),
            Buffer::F32(vec![
                0.0,
                -0.0,
                -0.0,
                2.0,
                f32::from_bits(0x7f800001),
                f32::INFINITY,
                f32::NEG_INFINITY,
            ]),
        ),
        ("C".into(), Buffer::zeros(ElementType::F32, 7)),
    ]);
    differential_buffers(inst, 7, true, buffers, Envelope::BitExact);
}

#[test]
fn reduction_max_masks_both_axes_on_device() {
    if !enabled() {
        return;
    }
    for axis in [0, 1] {
        let text = if axis == 0 {
            "kernel max_columns {params [M,N,BM,BN]; read A: f32[M,N];
              write C: f32[1,N] tile [1,BN]; grid [1,ceildiv(N,BN)];
              a = load A [0,pid1*BN] tile [BM,BN] masked else -inf;
              c = reduce max a axis 0; store C [pid0,pid1*BN] = c masked;}"
        } else {
            "kernel max_rows {params [M,N,BM,BN]; read A: f32[M,N];
              write C: f32[M,1] tile [BM,1]; grid [ceildiv(M,BM),1];
              a = load A [pid0*BM,0] tile [BM,BN] masked else -inf;
              c = reduce max a axis 1; store C [pid0*BM,pid1] = c masked;}"
        };
        differential(
            instance(text, &[("M", 5), ("N", 7), ("BM", 8), ("BN", 16)]),
            32,
            true,
            Envelope::BitExact,
        );
    }
}

#[test]
fn scalar_and_matrix_float_products_on_device() {
    if !enabled() {
        return;
    }
    let scalar = instance(
        "kernel product { params [];read A: f32[1,1]; read B: f32[1,1];
      write C: f32[1,1] tile [1,1]; grid [1,1];
      a = load A [0,0] tile [1,1] unmasked; b = load B [0,0] tile [1,1] unmasked;
      z = splat f32[1,1] -1; c = matmul a,b,z as f32;
      store C [pid0,pid1] = c unmasked;}",
        &[],
    );
    differential_buffers(
        scalar,
        32,
        true,
        Buffers::from([
            ("A".into(), Buffer::F32(vec![f32::from_bits(0x3f800001)])),
            ("B".into(), Buffer::F32(vec![f32::from_bits(0x3f7ffffe)])),
            ("C".into(), Buffer::F32(vec![f32::NAN])),
        ]),
        Envelope::BitExact,
    );
    for (ae, be) in [
        ("f32", "f32"),
        ("bf16", "bf16"),
        ("f16", "bf16"),
        ("bf16", "f32"),
        ("f32", "f16"),
    ] {
        let source = include_str!("../../examples/gemm.tile")
            .replace("A: f16", &format!("A: {ae}"))
            .replace("B: f16", &format!("B: {be}"));
        let inst = instance(
            &source,
            &[
                ("M", 17),
                ("N", 19),
                ("K", 71),
                ("BM", 16),
                ("BN", 16),
                ("BK", 24),
            ],
        );
        let input = synthetic_buffers(&inst);
        let program = lower(
            &inst,
            LoweringOptions {
                threads_per_threadgroup: 128,
                matmul: lowered::MatmulLowering::Simdgroup,
            },
        )
        .unwrap();
        let envelopes = comparison_envelopes(&inst, &program, &input).unwrap();
        let envelope = envelopes["C"];
        let comparison = differential_buffers(inst.clone(), 128, true, input.clone(), envelope);
        if ae == "f32" && be == "f32" {
            assert!(
                comparison.maximum_absolute_error > 0.0,
                "exercise matrix rounding differences"
            );
        }
        differential_buffers(inst, 64, false, input, Envelope::BitExact);
    }
    // The SDK preserves half subnormals in this matrix path, but flushes
    // fp32 subnormal products. Keep both within the declared device corpus.
    for element in [ElementType::F16, ElementType::F32] {
        let source = include_str!("../../examples/gemm.tile").replace("f16", &element.to_string());
        let inst = instance(
            &source,
            &[
                ("M", 8),
                ("N", 8),
                ("K", 8),
                ("BM", 8),
                ("BN", 8),
                ("BK", 8),
            ],
        );
        let mut input = synthetic_buffers(&inst);
        input.insert(
            "A".into(),
            if element == ElementType::F16 {
                Buffer::F16(vec![1; 64])
            } else {
                Buffer::F32(vec![f32::from_bits(1); 64])
            },
        );
        input.insert(
            "B".into(),
            if element == ElementType::F16 {
                Buffer::F16(vec![0x3c00; 64])
            } else {
                Buffer::F32(vec![1.0; 64])
            },
        );
        let program = lower(
            &inst,
            LoweringOptions {
                threads_per_threadgroup: 32,
                matmul: lowered::MatmulLowering::Simdgroup,
            },
        )
        .unwrap();
        let envelope = if element == ElementType::F16 {
            Envelope::BitExact
        } else {
            comparison_envelopes(&inst, &program, &input).unwrap()["C"]
        };
        differential_buffers(inst, 32, true, input, envelope);
    }
}

#[test]
fn integer_wrap_and_saturating_conversions_on_device() {
    if !enabled() {
        return;
    }
    for element in ["i32", "u8"] {
        let source = format!(
            "kernel wrapping {{params [N,BN]; read A: {element}[1,N]; read B: {element}[1,N];
          write C: {element}[1,N] tile [1,BN]; grid [1,ceildiv(N,BN)];
          a = load A [pid0,pid1*BN] tile [1,BN] masked;
          b = load B [pid0,pid1*BN] tile [1,BN] masked;
          p = mul a,b; s = sub p,b; c = add s,a; store C [pid0,pid1*BN] = c masked;}}"
        );
        let inst = instance(&source, &[("N", 5), ("BN", 8)]);
        let mut input = synthetic_buffers(&inst);
        if element == "i32" {
            input.insert("A".into(), Buffer::I32(vec![i32::MAX, i32::MIN, -1, 0, 1]));
            input.insert("B".into(), Buffer::I32(vec![7, -7, i32::MIN, i32::MAX, 9]));
        }
        differential_buffers(inst, 32, true, input, Envelope::BitExact);
    }
    let inst = instance(
        "kernel saturate {params [N,BN];read A: f32[1,N];
      write B: i32[1,N] tile [1,BN];write C: u8[1,N] tile [1,BN];grid [1,ceildiv(N,BN)];
      a = load A [pid0,pid1*BN] tile [1,BN] masked;
      b = convert a to i32;c = convert a to u8;
      store B [pid0,pid1*BN] = b masked;store C [pid0,pid1*BN] = c masked;}",
        &[("N", 11), ("BN", 8)],
    );
    let mut input = synthetic_buffers(&inst);
    input.insert(
        "A".into(),
        Buffer::F32(vec![
            f32::NAN,
            f32::INFINITY,
            f32::NEG_INFINITY,
            2147483648.0,
            -2147483648.0,
            1.9,
            -1.9,
            255.9,
            256.0,
            0.0,
            -0.0,
        ]),
    );
    differential_buffers(inst, 32, true, input, Envelope::BitExact);
}

#[test]
fn simultaneous_empty_nested_carries_and_negative_masks_on_device() {
    if !enabled() {
        return;
    }
    let source = "kernel carries {params [N,BN,R];read A: f32[1,N];
      write C: f32[1,N] tile [1,BN];grid [1,ceildiv(N,BN)];
      a = load A [-1,pid1*BN-1] tile [1,BN] masked else 3;
      b = splat f32[1,BN] 7;
      for i in 0 .. R carry (x = a -> xout, y = b -> yout) {
        for j in 0 .. R carry (z = x -> zout) { zz = add z,y; yield zz; }
        yield y,zout;
      }
      for empty in R .. R carry (e = xout -> eout) { yield e; }
      c = add eout,yout;store C [pid0,pid1*BN] = c masked;}
    ";
    differential(
        instance(source, &[("N", 19), ("BN", 8), ("R", 3)]),
        32,
        true,
        Envelope::BitExact,
    );
}
