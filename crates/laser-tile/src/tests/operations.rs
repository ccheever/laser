use super::*;

#[test]
fn interpreter_widens_and_narrows_every_16_bit_encoding() {
    for ty in [ElementType::F16, ElementType::BF16] {
        let source = format!(
            "kernel roundtrip {{
          params [N, B];
          read A: {ty}[1, N];
          write W: f32[1, N] tile [1, B];
          write R: {ty}[1, N] tile [1, B];
          grid [1, ceildiv(N, B)];
          a = load A [pid0, pid1 * B] tile [1, B] masked;
          w = convert a to f32;
          r = convert w to {ty};
          store W [pid0, pid1 * B] = w masked;
          store R [pid0, pid1 * B] = r masked;
        }}"
        );
        let bits: Vec<_> = (0..=u16::MAX).collect();
        let a = if ty == ElementType::F16 {
            Buffer::F16(bits.clone())
        } else {
            Buffer::BF16(bits.clone())
        };
        let mut buffers = Buffers::from([
            ("A".into(), a),
            ("W".into(), Buffer::zeros(ElementType::F32, 65536)),
            ("R".into(), Buffer::zeros(ty, 65536)),
        ]);
        run(&source, &[("N", 65536), ("B", 257)], &mut buffers);
        let widen = if ty == ElementType::F16 {
            f16_to_f32
        } else {
            bf16_to_f32
        };
        let expected: Vec<_> = bits.iter().copied().map(widen).collect();
        assert_bits(floats(&buffers["W"]), &expected);
        assert_eq!(buffers["R"], buffers["A"]);
    }
}

#[test]
fn masked_padding_negative_origins_and_axis_max() {
    let source = "kernel row_max {
      params [M, N, BM, BN];
      read A: f32[M, N];
      write C: f32[M, 1] tile [BM, 1];
      grid [ceildiv(M, BM), 1];
      a = load A [pid0 * BM, 0] tile [BM, BN] masked else -inf;
      c = reduce max a axis 1;
      store C [pid0 * BM, pid1] = c masked;
    }";
    let kernel = parse(source).unwrap();
    assert_eq!(parse(&print(&kernel)).unwrap(), kernel);
    let mut buffers = Buffers::from([
        (
            "A".into(),
            Buffer::F32(vec![-9.0, -3.0, -1.0, -4.0, -8.0, -2.0]),
        ),
        ("C".into(), Buffer::zeros(ElementType::F32, 2)),
    ]);
    run(
        source,
        &[("M", 2), ("N", 3), ("BM", 4), ("BN", 8)],
        &mut buffers,
    );
    assert_bits(floats(&buffers["C"]), &[-1.0, -2.0]);

    let source = "kernel shifted {
      params [N, B]; read A: i32[1, N];
      write C: i32[1, N] tile [1, B]; grid [1, ceildiv(N,B)];
      a = load A [0, pid1 * B - 1] tile [1, B] masked else -99;
      store C [pid0, pid1 * B] = a masked;
    }";
    let mut buffers = Buffers::from([
        ("A".into(), Buffer::I32(vec![10, 20, 30, 40, 50])),
        ("C".into(), Buffer::I32(vec![0; 5])),
    ]);
    run(source, &[("N", 5), ("B", 3)], &mut buffers);
    assert_eq!(buffers["C"], Buffer::I32(vec![-99, 10, 20, 30, 40]));
    reject(
        &source.replace("masked else -99", "unmasked"),
        &[("N", 6), ("B", 3)],
        "E_BOUNDS",
    );
    reject(
        &source.replace("masked else -99", "unmasked else -99"),
        &[("N", 6), ("B", 3)],
        "E_MASK",
    );
}

#[test]
fn reduction_axis_zero_and_float_order() {
    let source = "kernel column_sum {
      params [M, N, BM, BN]; read A: f32[M,N];
      write C: f32[1,N] tile [1,BN]; grid [1,ceildiv(N,BN)];
      a = load A [0,pid1*BN] tile [BM,BN] masked;
      c = reduce sum a axis 0;
      store C [pid0,pid1*BN] = c masked;
    }";
    let mut buffers = Buffers::from([
        ("A".into(), Buffer::F32(vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0])),
        ("C".into(), Buffer::zeros(ElementType::F32, 3)),
    ]);
    run(
        source,
        &[("M", 2), ("N", 3), ("BM", 4), ("BN", 2)],
        &mut buffers,
    );
    assert_bits(floats(&buffers["C"]), &[5.0, 7.0, 9.0]);
    for (bk, expected) in [(4, 3.0), (2, 0.0)] {
        let mut buffers = Buffers::from([
            ("A".into(), Buffer::F32(vec![1e8, 1.0, -1e8, 3.0])),
            ("C".into(), Buffer::zeros(ElementType::F32, 1)),
        ]);
        run(
            ROW,
            &[("M", 1), ("N", 4), ("BM", 1), ("BK", bk)],
            &mut buffers,
        );
        assert_bits(floats(&buffers["C"]), &[expected]);
    }
}

#[test]
fn multi_carry_loop_yields_are_simultaneous_and_empty_loop_is_identity() {
    let source = "kernel fibonacci {
      params [N, B];
      write A: i32[1,N] tile [1,B]; write Z: i32[1,N] tile [1,B];
      grid [1,ceildiv(N,B)];
      zero = splat i32[1,B] 0; one = splat i32[1,B] 1;
      for k in 0 .. 7 carry (a = zero -> first, b = one -> second) {
        n = add a,b;
        yield b,n;
      }
      for j in 0 .. 0 carry (c = first -> empty) {
        ignored = add c,one;
        yield ignored;
      }
      store A [pid0,pid1*B] = empty masked;
      store Z [pid0,pid1*B] = second masked;
    }";
    assert_eq!(
        parse(&print(&parse(source).unwrap())).unwrap(),
        parse(source).unwrap()
    );
    let mut buffers = Buffers::from([
        ("A".into(), Buffer::I32(vec![0; 3])),
        ("Z".into(), Buffer::I32(vec![0; 3])),
    ]);
    run(source, &[("N", 3), ("B", 2)], &mut buffers);
    assert_eq!(buffers["A"], Buffer::I32(vec![13; 3]));
    assert_eq!(buffers["Z"], Buffer::I32(vec![21; 3]));
}

#[test]
fn nested_ordered_loops() {
    let source = "kernel nested {
      params [N, B, I, J]; write C: i32[1,N] tile [1,B]; grid [1,ceildiv(N,B)];
      zero = splat i32[1,B] 0; one = splat i32[1,B] 1;
      for i in 0 .. I carry (a = zero -> outer) {
        for j in 0 .. J carry (b = a -> inner) {
          n = add b,one;
          yield n;
        }
        yield inner;
      }
      store C [pid0,pid1*B] = outer masked;
    }";
    let mut buffers = Buffers::from([("C".into(), Buffer::I32(vec![0; 3]))]);
    run(
        source,
        &[("N", 3), ("B", 2), ("I", 3), ("J", 5)],
        &mut buffers,
    );
    assert_eq!(buffers["C"], Buffer::I32(vec![15; 3]));
}

#[test]
fn integer_arithmetic_and_conversions() {
    let template = "kernel integers {
      params [N, B]; read A: i32[1,N]; read Z: i32[1,N];
      write C: i32[1,N] tile [1,B]; grid [1,ceildiv(N,B)];
      a = load A [0,pid1*B] tile [1,B] masked;
      b = load Z [0,pid1*B] tile [1,B] masked else 1;
      c = OP a,b;
      store C [pid0,pid1*B] = c masked;
    }";
    let a = vec![i32::MAX, i32::MIN, -7, 7, 256];
    let b = vec![1, -1, 3, 3, 2];
    for op in ["add", "sub", "mul", "div", "max"] {
        let expected: Vec<_> = a
            .iter()
            .zip(&b)
            .map(|(&a, &b)| match op {
                "add" => a.wrapping_add(b),
                "sub" => a.wrapping_sub(b),
                "mul" => a.wrapping_mul(b),
                "div" => a.wrapping_div(b),
                _ => a.max(b),
            })
            .collect();
        let mut buffers = Buffers::from([
            ("A".into(), Buffer::I32(a.clone())),
            ("Z".into(), Buffer::I32(b.clone())),
            ("C".into(), Buffer::I32(vec![0; 5])),
        ]);
        run(
            &template.replace("OP", op),
            &[("N", 5), ("B", 3)],
            &mut buffers,
        );
        assert_eq!(buffers["C"], Buffer::I32(expected));
    }
    let source = template.replace("c = OP a,b;", "u = convert a to u8; c = convert u to i32;");
    let mut buffers = Buffers::from([
        ("A".into(), Buffer::I32(a)),
        ("Z".into(), Buffer::I32(b)),
        ("C".into(), Buffer::I32(vec![0; 5])),
    ]);
    run(&source, &[("N", 5), ("B", 3)], &mut buffers);
    assert_eq!(buffers["C"], Buffer::I32(vec![255, 0, 249, 7, 0]));
    let u8_source = template.replace("i32", "u8").replace("OP", "sub");
    let mut buffers = Buffers::from([
        ("A".into(), Buffer::U8(vec![0, 255, 4])),
        ("Z".into(), Buffer::U8(vec![1, 1, 7])),
        ("C".into(), Buffer::U8(vec![0; 3])),
    ]);
    run(&u8_source, &[("N", 3), ("B", 2)], &mut buffers);
    assert_eq!(buffers["C"], Buffer::U8(vec![255, 254, 253]));
}

#[test]
fn float_to_integer_saturates_and_truncates() {
    for (to, expected) in [
        ("i32", Buffer::I32(vec![0, i32::MAX, i32::MIN, -3, 3, 256])),
        ("u8", Buffer::U8(vec![0, 255, 0, 0, 3, 255])),
    ] {
        let source = format!(
            "kernel casts {{
          params [N,B]; read A: f32[1,N]; write C: {to}[1,N] tile [1,B]; grid [1,ceildiv(N,B)];
          a = load A [0,pid1*B] tile [1,B] masked;
          c = convert a to {to}; store C [pid0,pid1*B] = c masked;
        }}"
        );
        let mut buffers = Buffers::from([
            (
                "A".into(),
                Buffer::F32(vec![
                    f32::NAN,
                    f32::INFINITY,
                    f32::NEG_INFINITY,
                    -3.75,
                    3.75,
                    256.5,
                ]),
            ),
            ("C".into(), Buffer::zeros(expected.element(), 6)),
        ]);
        run(&source, &[("N", 6), ("B", 4)], &mut buffers);
        assert_eq!(buffers["C"], expected);
    }
}

#[test]
fn integer_matmul_and_separate_float_multiply_add() {
    let source = "kernel product {
      params [S]; read A: TYPE[S,S]; read B: TYPE[S,S]; read D: ACC[S,S];
      write C: ACC[S,S] tile [S,S]; grid [1,1];
      a = load A [0,0] tile [S,S] unmasked;
      b = load B [0,0] tile [S,S] unmasked;
      d = load D [0,0] tile [S,S] unmasked;
      c = matmul a,b,d as ACC;
      store C [pid0*S,pid1*S] = c unmasked;
    }";
    let mut buffers = Buffers::from([
        ("A".into(), Buffer::I32(vec![i32::MAX, 2, 3, 4])),
        ("B".into(), Buffer::I32(vec![5, 6, 7, 8])),
        ("D".into(), Buffer::I32(vec![1, 1, 1, 1])),
        ("C".into(), Buffer::I32(vec![0; 4])),
    ]);
    run(
        &source.replace("TYPE", "i32").replace("ACC", "i32"),
        &[("S", 2)],
        &mut buffers,
    );
    assert_eq!(
        buffers["C"],
        Buffer::I32(vec![
            i32::MAX.wrapping_mul(5).wrapping_add(15),
            i32::MAX.wrapping_mul(6).wrapping_add(17),
            44,
            51
        ])
    );
    let mut buffers = Buffers::from([
        ("A".into(), Buffer::F32(vec![f32::from_bits(0x3f80_0001)])),
        ("B".into(), Buffer::F32(vec![f32::from_bits(0x3f80_0001)])),
        ("D".into(), Buffer::F32(vec![f32::from_bits(0xbf80_0002)])),
        ("C".into(), Buffer::F32(vec![99.0])),
    ]);
    run(
        &source.replace("TYPE", "f32").replace("ACC", "f32"),
        &[("S", 1)],
        &mut buffers,
    );
    assert_bits(floats(&buffers["C"]), &[0.0]);
}

#[test]
fn nan_and_signed_zero_maximum_and_bf16_arithmetic() {
    let source = "kernel arithmetic {
      params [N,B]; read A: TYPE[1,N]; read B: TYPE[1,N];
      write C: TYPE[1,N] tile [1,B]; grid [1,ceildiv(N,B)];
      a = load A [0,pid1*B] tile [1,B] masked;
      b = load B [0,pid1*B] tile [1,B] masked;
      c = OP a,b; store C [pid0,pid1*B] = c masked;
    }"
    .replace("read B:", "read Z:")
    .replace("load B ", "load Z ");
    let mut buffers = Buffers::from([
        (
            "A".into(),
            Buffer::F32(vec![-0.0, 0.0, -0.0, f32::from_bits(0x7fa0_0001), 5.0]),
        ),
        (
            "Z".into(),
            Buffer::F32(vec![0.0, -0.0, -0.0, 3.0, f32::NAN]),
        ),
        ("C".into(), Buffer::F32(vec![0.0; 5])),
    ]);
    run(
        &source.replace("TYPE", "f32").replace("OP", "max"),
        &[("N", 5), ("B", 3)],
        &mut buffers,
    );
    let actual: Vec<_> = floats(&buffers["C"]).iter().map(|n| n.to_bits()).collect();
    assert_eq!(actual, vec![0, 0, 0x8000_0000, 0x7fc0_0000, 0x7fc0_0000]);
    for ty in [ElementType::F16, ElementType::BF16] {
        let narrow = if ty == ElementType::F16 {
            f32_to_f16
        } else {
            f32_to_bf16
        };
        let widen = if ty == ElementType::F16 {
            f16_to_f32
        } else {
            bf16_to_f32
        };
        let a: Vec<_> = [1.0, 1.0 + 1.0 / 256.0, -2.5]
            .into_iter()
            .map(narrow)
            .collect();
        let b: Vec<_> = [0.00390625, 0.00390625, 3.0]
            .into_iter()
            .map(narrow)
            .collect();
        let expected: Vec<_> = a
            .iter()
            .zip(&b)
            .map(|(&a, &b)| narrow(widen(a) + widen(b)))
            .collect();
        let buffer = |v| {
            if ty == ElementType::F16 {
                Buffer::F16(v)
            } else {
                Buffer::BF16(v)
            }
        };
        let mut buffers = Buffers::from([
            ("A".into(), buffer(a)),
            ("Z".into(), buffer(b)),
            ("C".into(), buffer(vec![0; 3])),
        ]);
        run(
            &source.replace("TYPE", &ty.to_string()).replace("OP", "add"),
            &[("N", 3), ("B", 2)],
            &mut buffers,
        );
        assert_eq!(buffers["C"], buffer(expected));
    }
}

#[test]
fn binding_and_arithmetic_errors_are_diagnostics() {
    let instance = instantiate(&parse(ADD).unwrap(), &params(ADD_PARAMS)).unwrap();
    let mut buffers = Buffers::new();
    assert_eq!(
        interpret(&instance, &mut buffers).unwrap_err().code,
        "E_BINDING"
    );
    buffers.insert("A".into(), Buffer::F32(vec![0.0; 7]));
    buffers.insert("B".into(), Buffer::F32(vec![0.0; 7]));
    buffers.insert("C".into(), Buffer::F32(vec![0.0; 6]));
    assert_eq!(
        interpret(&instance, &mut buffers).unwrap_err().code,
        "E_BINDING"
    );
    buffers.insert("C".into(), Buffer::I32(vec![0; 7]));
    assert_eq!(
        interpret(&instance, &mut buffers).unwrap_err().code,
        "E_BINDING"
    );
    buffers.insert("C".into(), Buffer::F32(vec![0.0; 7]));
    buffers.insert("unexpected".into(), Buffer::U8(vec![0]));
    assert_eq!(
        interpret(&instance, &mut buffers).unwrap_err().code,
        "E_BINDING"
    );

    let source = ADD.replace("f32", "i32").replace("add a, b", "div a, b");
    let instance = instantiate(&parse(&source).unwrap(), &params(ADD_PARAMS)).unwrap();
    let mut buffers = Buffers::from([
        ("A".into(), Buffer::I32(vec![1; 7])),
        ("B".into(), Buffer::I32(vec![0; 7])),
        ("C".into(), Buffer::I32(vec![0; 7])),
    ]);
    assert_eq!(
        interpret(&instance, &mut buffers).unwrap_err().code,
        "E_DIV_ZERO"
    );
}

#[test]
fn rejects_unsearchable_tile_sizes_and_ambiguous_stores() {
    reject(
        &ADD.replace("tile [1, BN];", "tile [1, 4];"),
        ADD_PARAMS,
        "E_SCHEDULE",
    );
    let source = ADD.replace(
        "store C [pid0, pid1 * BN] = c masked;",
        "store C [pid0, pid1 * BN] = c masked; store C [pid0, pid1 * BN] = c masked;",
    );
    reject(&source, ADD_PARAMS, "E_STORE");
    reject(
        &ADD.replace("store C [pid0, pid1 * BN] = c masked;", ""),
        ADD_PARAMS,
        "E_STORE",
    );
    let source = ROW.replace(
        "yield next;",
        "store C [pid0 * BM, pid1] = next masked; yield next;",
    );
    reject(
        &source,
        &[("M", 4), ("N", 8), ("BM", 2), ("BK", 4)],
        "E_STORE",
    );
}
