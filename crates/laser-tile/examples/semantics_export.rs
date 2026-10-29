//! Export validated instances and interpreter output bits for the Lean oracle.
//! Run: cargo run -p laser-tile --example semantics_export -- /tmp/tile-fixtures
use laser_tile::*;
use std::fmt::Write as _;
use std::path::Path;

fn element(e: ElementType) -> &'static str {
    match e {
        ElementType::F32 => "f32",
        ElementType::F16 => "f16",
        ElementType::BF16 => "bf16",
        ElementType::I32 => "i32",
        ElementType::U8 => "u8",
        ElementType::Q4B32 => "q4b32",
    }
}

fn expression(out: &mut String, e: &Expr, i: &Instance) {
    match e {
        Expr::Int(n) => write!(out, "int {n} ").unwrap(),
        Expr::Name(n) => match i.parameters().get(n) {
            Some(v) => write!(out, "int {v} ").unwrap(),
            None => write!(out, "var {n} ").unwrap(),
        },
        Expr::Add(a, b) | Expr::Sub(a, b) | Expr::Mul(a, b) => {
            out.push_str(match e {
                Expr::Add(..) => "add ",
                Expr::Sub(..) => "sub ",
                _ => "mul ",
            });
            expression(out, a, i);
            expression(out, b, i);
        }
        Expr::CeilDiv(..) => write!(out, "int {} ", i.eval(e).unwrap()).unwrap(),
    }
}

fn origin(out: &mut String, e: &ShapeExpr, i: &Instance) {
    expression(out, &e[0], i);
    expression(out, &e[1], i);
}

fn shape(out: &mut String, e: &ShapeExpr, i: &Instance) {
    let [r, c] = i.shape(e).unwrap();
    write!(out, "{r} {c} ").unwrap();
}

fn literal(out: &mut String, e: ElementType, text: &str) {
    let bits = match e {
        ElementType::F32 => text.parse::<f32>().unwrap().to_bits(),
        ElementType::F16 => u32::from(f32_to_f16(text.parse().unwrap())),
        ElementType::BF16 => u32::from(f32_to_bf16(text.parse().unwrap())),
        ElementType::I32 => text.parse::<i32>().unwrap() as u32,
        ElementType::U8 => u32::from(text.parse::<u8>().unwrap()),
        ElementType::Q4B32 => unreachable!(),
    };
    write!(out, "{} {bits} ", element(e)).unwrap();
}

fn operation(out: &mut String, op: &Op, i: &Instance) {
    match op {
        Op::AttendDecode(_) => {
            panic!("TC5 export does not yet model the named attention primitive")
        }
        Op::Splat {
            element,
            shape: s,
            literal: l,
        } => {
            out.push_str("splat ");
            shape(out, s, i);
            literal(out, *element, l);
        }
        Op::Load {
            buffer,
            origin: o,
            shape: s,
            masked,
            padding,
        } => {
            write!(out, "load {buffer} ").unwrap();
            origin(out, o, i);
            shape(out, s, i);
            write!(out, "{} ", u8::from(*masked)).unwrap();
            if let Some(pad) = padding {
                out.push_str("some ");
                literal(out, i.buffer_types()[buffer].element, pad);
            } else {
                out.push_str("none ");
            }
        }
        Op::Binary { op, lhs, rhs } => {
            let op = match op {
                Binary::Add => "add",
                Binary::Sub => "sub",
                Binary::Mul => "mul",
                Binary::Div => "div",
                Binary::Max => "max",
            };
            write!(out, "binary {op} {lhs} {rhs} ").unwrap();
        }
        Op::Convert { value, to } => {
            write!(out, "convert {value} {} ", element(*to)).unwrap();
        }
        Op::Reduce { op, value, axis } => {
            let op = if *op == Reduction::Sum { "sum" } else { "max" };
            write!(out, "reduce {op} {value} {axis} ").unwrap();
        }
        Op::Matmul {
            lhs,
            rhs,
            init,
            accumulator,
        } => write!(out, "matmul {lhs} {rhs} {init} {} ", element(*accumulator)).unwrap(),
        Op::DequantQ4B32 { value } => write!(out, "dequant {value} ").unwrap(),
    }
}

fn code(out: &mut String, body: &[Statement], i: &Instance) {
    for stmt in body {
        match stmt {
            Statement::Let { name, op } => {
                write!(out, "let {name} ").unwrap();
                operation(out, op, i);
                out.push('\n');
            }
            Statement::Store {
                buffer,
                origin: o,
                value,
                masked,
            } => {
                write!(out, "store {buffer} ").unwrap();
                origin(out, o, i);
                writeln!(out, "{value} {}", u8::from(*masked)).unwrap();
            }
            Statement::For {
                index,
                start,
                end,
                carries,
                body,
                yields,
            } => {
                writeln!(
                    out,
                    "for {index} {} {} {}",
                    i.eval(start).unwrap(),
                    i.eval(end).unwrap(),
                    carries.len()
                )
                .unwrap();
                for c in carries {
                    writeln!(out, "{} {} {}", c.argument, c.initial, c.result).unwrap();
                }
                code(out, body, i);
                writeln!(out, "{} {}", yields.len(), yields.join(" ")).unwrap();
            }
        }
    }
    out.push_str("done\n");
}

fn buffer_bits(out: &mut String, b: &Buffer) {
    match b {
        Buffer::F32(v) => {
            for x in v {
                write!(out, "{} ", x.to_bits()).unwrap();
            }
        }
        Buffer::F16(v) | Buffer::BF16(v) => {
            for x in v {
                write!(out, "{x} ").unwrap();
            }
        }
        Buffer::I32(v) => {
            for x in v {
                write!(out, "{} ", *x as u32).unwrap();
            }
        }
        Buffer::U8(v) => {
            for x in v {
                write!(out, "{x} ").unwrap();
            }
        }
        Buffer::Q4B32(v) => {
            for x in v {
                for byte in x.to_bytes() {
                    write!(out, "{byte} ").unwrap();
                }
            }
        }
    }
    out.push('\n');
}

fn export(dir: &Path, name: &str, source: &str, params: &[(&str, i64)], mut inputs: Buffers) {
    let parameters = params.iter().map(|(k, v)| ((*k).into(), *v)).collect();
    let instance = instantiate(&parse(source).unwrap(), &parameters).unwrap();
    let mut text = format!(
        "tile-sem-v1\n{} {}\n{}\n",
        instance.grid()[0],
        instance.grid()[1],
        inputs.len()
    );
    for b in &instance.kernel().buffers {
        let [r, c] = instance.buffer_types()[&b.name].shape;
        write!(text, "{} {} {r} {c} ", b.name, element(b.element)).unwrap();
        if let Some(tile) = &b.tile {
            text.push_str("write ");
            shape(&mut text, tile, &instance);
        } else {
            text.push_str("read ");
        }
        writeln!(text, "{}", inputs[&b.name].len()).unwrap();
        buffer_bits(&mut text, &inputs[&b.name]);
    }
    code(&mut text, &instance.kernel().body, &instance);
    std::fs::write(dir.join(format!("{name}.input")), text).unwrap();
    interpret(&instance, &mut inputs).unwrap();
    let mut expected = String::new();
    for b in &instance.kernel().buffers {
        if b.access == Access::Write {
            let values = &inputs[&b.name];
            writeln!(
                expected,
                "{} {} {}",
                b.name,
                element(b.element),
                values.len()
            )
            .unwrap();
            buffer_bits(&mut expected, values);
        }
    }
    std::fs::write(dir.join(format!("{name}.expected")), expected).unwrap();
    println!("exported {name}: grid {:?}", instance.grid());
}

fn floats(n: usize, seed: usize) -> Vec<f32> {
    (0..n)
        .map(|j| {
            let bits = (j * 1_664_525 + seed * 1_013_904_223) as u32;
            f32::from_bits((bits & 0x807f_ffff) | ((116 + bits % 20) << 23))
        })
        .collect()
}

fn arithmetic_cases(dir: &Path) {
    // Exceptional values, gradual underflow, cancellation, and ordinary words.
    let edge = [
        0,
        0x8000_0000,
        1,
        0x8000_0001,
        0x007f_ffff,
        0x0080_0000,
        0x3f80_0000,
        0xbf80_0000,
        0x3f80_0001,
        0x3f7f_ffff,
        0x3380_0000,
        0x7f7f_ffff,
        0xff7f_ffff,
        0x7f80_0000,
        0xff80_0000,
        0x7f80_0001,
        0xffc0_1234,
        0x477f_f000,
        0x3300_0000,
        0x3eaa_aaab,
    ];
    let mut state = 0x6a09_e667_u32;
    let mut a = Vec::new();
    let mut b = Vec::new();
    for &x in &edge {
        for &y in &edge {
            a.push(f32::from_bits(x));
            b.push(f32::from_bits(y));
        }
    }
    for _ in 0..128 {
        state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        a.push(f32::from_bits(state));
        state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        b.push(f32::from_bits(state));
    }
    for e in [
        ElementType::F32,
        ElementType::F16,
        ElementType::BF16,
        ElementType::I32,
        ElementType::U8,
    ] {
        let ty = element(e);
        let mut source =
            format!("kernel arithmetic {{ params [N, BN]; read A: {ty}[1,N]; read B: {ty}[1,N];");
        let mut buffers = Buffers::new();
        let (av, bv) = match e {
            ElementType::F32 => (Buffer::F32(a.clone()), Buffer::F32(b.clone())),
            ElementType::F16 => (
                Buffer::F16(a.iter().copied().map(f32_to_f16).collect()),
                Buffer::F16(b.iter().copied().map(f32_to_f16).collect()),
            ),
            ElementType::BF16 => (
                Buffer::BF16(a.iter().copied().map(f32_to_bf16).collect()),
                Buffer::BF16(b.iter().copied().map(f32_to_bf16).collect()),
            ),
            ElementType::I32 => (
                Buffer::I32(
                    (0..a.len())
                        .map(|i| [i32::MIN, i32::MAX, -7, 0, 255, 1][i % 6])
                        .collect(),
                ),
                Buffer::I32(
                    (0..a.len())
                        .map(|i| [-1, 3, -3, i32::MIN, i32::MAX][i % 5])
                        .collect(),
                ),
            ),
            ElementType::U8 => (
                Buffer::U8((0..a.len()).map(|i| i as u8).collect()),
                Buffer::U8((0..a.len()).map(|i| (i % 255 + 1) as u8).collect()),
            ),
            _ => unreachable!(),
        };
        buffers.insert("A".into(), av);
        buffers.insert("B".into(), bv);
        for op in ["add", "sub", "mul", "div", "max"] {
            write!(source, "write O{op}: {ty}[1,N] tile [1,BN];").unwrap();
            buffers.insert(format!("O{op}"), Buffer::zeros(e, a.len()));
        }
        source.push_str("grid [1,ceildiv(N,BN)]; a = load A [pid0,pid1*BN] tile [1,BN] masked;");
        // Integer division executes padding lanes too, so the denominator pad is 1.
        source.push_str("b = load B [pid0,pid1*BN] tile [1,BN] masked else 1;");
        for op in ["add", "sub", "mul", "div", "max"] {
            write!(
                source,
                "v{op} = {op} a,b; store O{op} [pid0,pid1*BN] = v{op} masked;"
            )
            .unwrap();
        }
        source.push('}');
        export(
            dir,
            &format!("arithmetic_{ty}"),
            &source,
            &[("N", a.len() as i64), ("BN", 4)],
            buffers,
        );
    }
}

fn conversion_cases(dir: &Path) {
    let values = [
        0,
        0x8000_0000,
        1,
        0x8000_0001,
        0x007f_ffff,
        0x0080_0000,
        0x3f80_0000,
        0xbf80_0000,
        0x3f80_1000,
        0x3f80_8000,
        0x3380_0000,
        0x7f7f_ffff,
        0xff7f_ffff,
        0x7f80_0000,
        0xff80_0000,
        0x7f80_0001,
        0xffc0_1234,
        0x477f_f000,
        0x3300_0000,
        0x4f00_0000,
        0xcf00_0000,
        0x3f80_3000,
        0x3f81_8000,
        0x437f_8000,
    ];
    for e in [
        ElementType::F32,
        ElementType::F16,
        ElementType::BF16,
        ElementType::I32,
        ElementType::U8,
    ] {
        let ty = element(e);
        let mut source = format!("kernel conversion {{ params [N, BN]; read A: {ty}[1,N];");
        let input = match e {
            ElementType::F32 => Buffer::F32(values.map(f32::from_bits).to_vec()),
            ElementType::F16 => Buffer::F16(values.map(|x| f32_to_f16(f32::from_bits(x))).to_vec()),
            ElementType::BF16 => {
                Buffer::BF16(values.map(|x| f32_to_bf16(f32::from_bits(x))).to_vec())
            }
            ElementType::I32 => Buffer::I32(
                (0..values.len())
                    .map(|i| [i32::MIN, i32::MAX, -1, 0, 255, 256, 16_777_217][i % 7])
                    .collect(),
            ),
            ElementType::U8 => Buffer::U8((0..values.len()).map(|i| (i * 17) as u8).collect()),
            _ => unreachable!(),
        };
        let mut buffers = Buffers::from([("A".into(), input)]);
        let targets = [
            ElementType::F32,
            ElementType::F16,
            ElementType::BF16,
            ElementType::I32,
            ElementType::U8,
        ];
        for target in targets {
            write!(
                source,
                "write O{}: {}[1,N] tile [1,BN];",
                element(target),
                element(target)
            )
            .unwrap();
            buffers.insert(
                format!("O{}", element(target)),
                Buffer::zeros(target, values.len()),
            );
        }
        source.push_str("grid [1,ceildiv(N,BN)]; a = load A [pid0,pid1*BN] tile [1,BN] masked;");
        for target in targets {
            let to = element(target);
            write!(
                source,
                "v{to} = convert a to {to}; store O{to} [pid0,pid1*BN] = v{to} masked;"
            )
            .unwrap();
        }
        source.push('}');
        export(
            dir,
            &format!("conversion_{ty}"),
            &source,
            &[("N", values.len() as i64), ("BN", 5)],
            buffers,
        );
    }
}

fn structured_cases(dir: &Path) {
    for e in [
        ElementType::F32,
        ElementType::F16,
        ElementType::BF16,
        ElementType::I32,
        ElementType::U8,
    ] {
        let ty = element(e);
        let pad = if e.is_float() { "-inf" } else { "0" };
        let source = format!(
            "kernel reductions {{
          params [R,C,T,U]; read A: {ty}[R,C];
          write Szero: {ty}[1,U] tile [1,U]; write Sone: {ty}[T,1] tile [T,1];
          write Mzero: {ty}[1,U] tile [1,U]; write Mone: {ty}[T,1] tile [T,1];
          grid [1,1];
          a = load A [0,0] tile [T,U] masked;
          b = load A [0,0] tile [T,U] masked else {pad};
          sz = reduce sum a axis 0; so = reduce sum a axis 1;
          mz = reduce max b axis 0; mo = reduce max b axis 1;
          store Szero [pid0,pid1*U] = sz unmasked;
          store Sone [pid0*T,pid1] = so unmasked;
          store Mzero [pid0,pid1*U] = mz unmasked;
          store Mone [pid0*T,pid1] = mo unmasked;
        }}"
        );
        let f = [-0.0, 1.0, -1.0, 3.0, f32::from_bits(0x7f80_0001), f32::MAX];
        let input = match e {
            ElementType::F32 => Buffer::F32(f.to_vec()),
            ElementType::F16 => Buffer::F16(f.map(f32_to_f16).to_vec()),
            ElementType::BF16 => Buffer::BF16(f.map(f32_to_bf16).to_vec()),
            ElementType::I32 => Buffer::I32(vec![i32::MIN, i32::MAX, -1, 3, 4, 5]),
            ElementType::U8 => Buffer::U8(vec![255, 1, 0, 3, 4, 5]),
            _ => unreachable!(),
        };
        export(
            dir,
            &format!("reductions_{ty}"),
            &source,
            &[("R", 2), ("C", 3), ("T", 3), ("U", 4)],
            Buffers::from([
                ("A".into(), input),
                ("Szero".into(), Buffer::zeros(e, 4)),
                ("Sone".into(), Buffer::zeros(e, 3)),
                ("Mzero".into(), Buffer::zeros(e, 4)),
                ("Mone".into(), Buffer::zeros(e, 3)),
            ]),
        );
    }
    let source = "kernel carries {
      params [N,B]; write A: i32[1,N] tile [1,B]; write Z: i32[1,N] tile [1,B];
      grid [1,ceildiv(N,B)]; zero = splat i32[1,B] 0; one = splat i32[1,B] 1;
      for k in 2 .. 9 carry (a = zero -> first, b = one -> second) {
        n = add a,b; yield b,n;
      }
      for j in 0 .. 0 carry (c = first -> empty) { ignored = add c,one; yield ignored; }
      for i in 0 .. 3 carry (d = empty -> outer) {
        for t in 1 .. 3 carry (e = d -> inner) { next = add e,one; yield next; }
        for z in 0 .. 2 carry () { unused = mul d,one; yield; }
        yield inner;
      }
      store A [pid0,pid1*B] = outer masked; store Z [pid0,pid1*B] = second masked;
    }";
    export(
        dir,
        "nested_carries",
        source,
        &[("N", 3), ("B", 2)],
        Buffers::from([
            ("A".into(), Buffer::I32(vec![0; 3])),
            ("Z".into(), Buffer::I32(vec![0; 3])),
        ]),
    );
    let source = "kernel shifted {
      params [N,B]; read A: i32[1,N]; write C: i32[1,N] tile [1,B]; grid [1,ceildiv(N,B)];
      a = load A [0,pid1*B-1] tile [1,B] masked else -99;
      store C [pid0,pid1*B] = a masked;
    }";
    export(
        dir,
        "negative_mask",
        source,
        &[("N", 5), ("B", 3)],
        Buffers::from([
            ("A".into(), Buffer::I32(vec![10, 20, 30, 40, 50])),
            ("C".into(), Buffer::I32(vec![0; 5])),
        ]),
    );
    let source = "kernel packed {
      params [M,Q,K]; read W: q4b32[M,Q]; write C: f32[M,K] tile [M,K]; grid [1,1];
      p = load W [0,0] tile [M,Q] unmasked; w = dequant_q4b32 p;
      store C [pid0*M,pid1*K] = w unmasked;
    }";
    let blocks = [0x7c00, 0xfc00, 0x7c01, 0xfe00, 0x8000].map(|scale| Q4Block {
        scale,
        qs: std::array::from_fn(|j| j as u8 | ((15 - j) as u8) << 4),
    });
    export(
        dir,
        "q4_nonfinite",
        source,
        &[("M", 5), ("Q", 1), ("K", 32)],
        Buffers::from([
            ("W".into(), Buffer::Q4B32(blocks.to_vec())),
            ("C".into(), Buffer::F32(vec![0.0; 160])),
        ]),
    );
    let source = "kernel product {
      params [S]; read A: TYPE[S,S]; read B: TYPE[S,S]; read D: ACC[S,S];
      write C: ACC[S,S] tile [S,S]; grid [1,1];
      a = load A [0,0] tile [S,S] unmasked; b = load B [0,0] tile [S,S] unmasked;
      d = load D [0,0] tile [S,S] unmasked; c = matmul a,b,d as ACC;
      store C [pid0*S,pid1*S] = c unmasked;
    }";
    export(
        dir,
        "matmul_separate",
        &source.replace("TYPE", "f32").replace("ACC", "f32"),
        &[("S", 1)],
        Buffers::from([
            ("A".into(), Buffer::F32(vec![f32::from_bits(0x3f80_0001)])),
            ("B".into(), Buffer::F32(vec![f32::from_bits(0x3f80_0001)])),
            ("D".into(), Buffer::F32(vec![f32::from_bits(0xbf80_0002)])),
            ("C".into(), Buffer::F32(vec![99.0])),
        ]),
    );
    export(
        dir,
        "matmul_i32",
        &source.replace("TYPE", "i32").replace("ACC", "i32"),
        &[("S", 2)],
        Buffers::from([
            ("A".into(), Buffer::I32(vec![i32::MAX, 2, 3, 4])),
            ("B".into(), Buffer::I32(vec![5, 6, 7, 8])),
            ("D".into(), Buffer::I32(vec![1; 4])),
            ("C".into(), Buffer::I32(vec![0; 4])),
        ]),
    );
    export(
        dir,
        "matmul_u8",
        &source.replace("TYPE", "u8").replace("ACC", "i32"),
        &[("S", 2)],
        Buffers::from([
            ("A".into(), Buffer::U8(vec![255, 2, 3, 4])),
            ("B".into(), Buffer::U8(vec![5, 6, 7, 8])),
            ("D".into(), Buffer::I32(vec![1; 4])),
            ("C".into(), Buffer::I32(vec![0; 4])),
        ]),
    );
}

fn main() {
    let dir = std::env::args().nth(1).expect("output directory argument");
    let dir = Path::new(&dir);
    std::fs::create_dir_all(dir).unwrap();
    export(
        dir,
        "vector_add",
        include_str!("vector_add.tile"),
        &[("N", 7), ("BN", 4)],
        Buffers::from([
            ("A".into(), Buffer::F32(floats(7, 1))),
            ("B".into(), Buffer::F32(floats(7, 2))),
            ("C".into(), Buffer::F32(vec![f32::NAN; 7])),
        ]),
    );
    export(
        dir,
        "row_sum",
        include_str!("row_sum.tile"),
        &[("M", 3), ("N", 7), ("BM", 2), ("BK", 4)],
        Buffers::from([
            ("A".into(), Buffer::F32(floats(21, 3))),
            ("C".into(), Buffer::F32(vec![f32::NAN; 3])),
        ]),
    );
    export(
        dir,
        "gemm",
        include_str!("gemm.tile"),
        &[
            ("M", 3),
            ("N", 3),
            ("K", 5),
            ("BM", 2),
            ("BN", 2),
            ("BK", 3),
        ],
        Buffers::from([
            (
                "A".into(),
                Buffer::F16(floats(15, 4).into_iter().map(f32_to_f16).collect()),
            ),
            (
                "B".into(),
                Buffer::F16(floats(15, 5).into_iter().map(f32_to_f16).collect()),
            ),
            ("C".into(), Buffer::F32(vec![f32::NAN; 9])),
        ]),
    );
    let weights = (0..9)
        .map(|i| Q4Block {
            scale: [0x3c00, 1, 0xb955, 0x8000, 0x7bff][i % 5],
            qs: std::array::from_fn(|j| ((i * 37 + j * 19) % 256) as u8),
        })
        .collect();
    export(
        dir,
        "q4_matvec",
        include_str!("q4_matvec.tile"),
        &[("M", 3), ("Q", 3), ("BM", 2), ("BB", 2)],
        Buffers::from([
            ("W".into(), Buffer::Q4B32(weights)),
            ("X".into(), Buffer::F32(floats(96, 6))),
            ("Y".into(), Buffer::F32(vec![f32::NAN; 3])),
        ]),
    );
    arithmetic_cases(dir);
    conversion_cases(dir);
    structured_cases(dir);
}
