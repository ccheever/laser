// Link the pinned private Rust readers and the actual production archive.
// No expected values here are obtained by decoding K output.
include!("main.rs");
mod k {
    include!(concat!(env!("OUT_DIR"), "/abi/bytecode.rs"));
}

const SEED: u64 = 0x83a6_c497_217e_1983;
fn next(x: &mut u64) -> u64 {
    *x ^= *x << 13;
    *x ^= *x >> 7;
    *x ^= *x << 17;
    *x
}

fn check_scan(bytes: &[u8]) {
    use code::{ExpressionError::*, Value::*};
    let mut dst = [0; 128];
    assert_eq!(k::cp_scan_walk(bytes, 0, &mut dst).unwrap(), 0, "{bytes:?}");
    let mut scan = code::Scan::default();
    let mut i = 2;
    scan.walk(bytes, |ins| {
        let words = [
            ins.op as u64,
            ins.operand,
            ins.second,
            ins.third,
            ins.string.map_or(u32::MAX, |v| v.0) as u64,
            ins.function.map_or(u32::MAX, |v| v as u32) as u64,
        ];
        assert_eq!(&dst[i..i + 6], &words, "scan {bytes:?}");
        i += 6;
    });
    let n = scan.instructions as u64;
    assert_eq!(&dst[..2], &[bytes.len() as u64, n], "{bytes:?}");
    let (rc, tag, bits) = match scan.literal(bytes) {
        Ok(Bool(x)) => (0, 0, x as u64),
        Ok(Number(x)) => (0, 1, x.to_bits()),
        Ok(Str(x)) => (0, 2, x.0 as u64),
        Err(Shape) => (1, 0, 0),
        Err(Opcode(x)) => (2, x as u64, 0),
    };
    let got = k::cp_literal(bytes, &mut dst).unwrap();
    assert_eq!((got, dst[0], dst[1]), (rc, n, tag), "literal {bytes:?}");
    if rc == 0 && tag == 1 && f64::from_bits(bits).is_nan() {
        assert!(f64::from_bits(dst[2]).is_nan(), "{bytes:?}");
    } else {
        assert_eq!(dst[2], bits, "literal {bytes:?}");
    }
}

// Compose arbitrary instruction shapes with valid-width operands. Keep
// the raw enum byte for flow. Only Scan resolves it to a Stdlib.
fn program(seed: &mut u64, bytes: &mut Vec<u8>, calls: &mut Vec<usize>) {
    let mut starts = Vec::with_capacity(12);
    let mut targets = Vec::new();
    const OPS: [u8; 16] = [
        29, 30, 31, 33, 36, 37, 38, 39, 40, 48, 49, 33, 37, 38, 48, 49,
    ];
    let n = next(seed) % 11;
    for i in 0..n {
        starts.push(bytes.len());
        let r = next(seed);
        let op = if r & 3 == 0 {
            (r % 61) as u8
        } else {
            OPS[(r >> 8) as usize % OPS.len()]
        };
        bytes.push(op);
        if matches!(op, 29..=31 | 48 | 49) {
            targets.push((i as usize, bytes.len()));
        }
        if op == 33 {
            calls.push(bytes.len());
        }
        for field in Opcode::from_wire(op).unwrap().operands() {
            let len = match field {
                Operand::U8 | Operand::Enum(_) => 1,
                Operand::U16 => 2,
                Operand::F64 => 8,
                _ => 4,
            };
            let z = next(seed);
            let val = if op == 38 {
                z % 5
            } else if op == 33 {
                z
            } else {
                match z & 15 {
                    0 => 0,
                    1 => 1,
                    2 => u64::MAX,
                    3 => 1 << 63,
                    4 => 0x7ff8000000000001,
                    _ => z,
                }
            };
            bytes.extend_from_slice(&val.to_le_bytes()[..len]);
        }
    }
    starts.push(bytes.len());
    for (i, at) in targets {
        let to = starts[i + (next(seed) as usize % (starts.len() - i))] as u32;
        bytes[at..at + 4].copy_from_slice(&to.to_le_bytes());
    }
}

fn refusals() -> usize {
    // Invalid tags and truncated instructions violate the validated-body
    // precondition. Rust panics. The K boundary reports malformed input.
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let mut count = 0;
    for tag in 0..=255u8 {
        let bytes = [tag];
        if Opcode::from_wire(tag).is_some_and(|op| op.operands().is_empty()) {
            continue;
        }
        let mut dst = [0; 8];
        assert!(std::panic::catch_unwind(|| code::Scan::default().walk(&bytes, |_| {})).is_err());
        assert!(std::panic::catch_unwind(|| code::Scan::default().literal(&bytes)).is_err());
        assert!(std::panic::catch_unwind(|| code::valid_guard_flow(&bytes)).is_err());
        assert_eq!(k::cp_scan_walk(&bytes, 0, &mut dst).unwrap(), 2, "{tag}");
        assert_eq!(k::cp_literal(&bytes, &mut dst).unwrap(), 3, "{tag}");
        assert!(
            !k::cp_valid_guard_flow(&bytes, &mut [0; 4]).unwrap(),
            "{tag}"
        );
        count += 1;
    }
    for f in 63..=255 {
        let bytes = [33, f, 40];
        assert!(std::panic::catch_unwind(|| code::Scan::default().walk(&bytes, |_| {})).is_err());
        assert_eq!(k::cp_scan_walk(&bytes, 0, &mut [0; 14]).unwrap(), 2);
        assert_eq!(k::cp_literal(&bytes, &mut [0; 3]).unwrap(), 3);
        assert_eq!(
            k::cp_valid_guard_flow(&bytes, &mut [0; 7]).unwrap(),
            code::valid_guard_flow(&bytes)
        );
        count += 1;
    }
    std::panic::set_hook(hook);
    count
}

fn check_flow(bytes: &[u8]) {
    let mut w = vec![0; 2 * bytes.len() + 1];
    assert_eq!(
        k::cp_valid_guard_flow(bytes, &mut w).unwrap(),
        code::valid_guard_flow(bytes),
        "flow {bytes:?}"
    );
}

fn reads(seed: &mut u64, total: usize) {
    let sample = contract::compile(include_str!(concat!(
        env!("RUST_TREE"),
        "/engine/core-plan/tests/fixtures/declared-source.contract"
    )))
    .unwrap();
    let mut p = Plan::default();
    let mut r = sample.resources[0].clone();
    r.args = ArgsRange::default();
    r.each = ArgsRange::default();
    r.gate = ArgsRange::default();
    r.source = StrId(0);
    for size in [2u32, 3, 4, 5, 8, 9, 16, 17, 500, 1500, 3000, 6000] {
        let mut large = Plan::default();
        let mut stream = Vec::new();
        for i in 0..size {
            r.name = StrId(i);
            large.strings.push(format!("{:05}", size - i));
            large.resources.push(r.clone());
            stream.push(8);
            stream.extend(i.to_le_bytes());
        }
        stream.push(40);
        let c = body(&mut large, &stream);
        let mut t = Tables::new(&large);
        t.codes([c].into_iter());
        let mut scratch = vec![0; t.p.len() + stream.len()];
        let mut output = vec![0; scratch.len() * 2 + 8];
        let timer = std::time::Instant::now();
        let expected = api::surface_resource_reads(&large, [c].into_iter());
        let rust_ns = timer.elapsed().as_nanos();
        let timer = std::time::Instant::now();
        let rc =
            k::cp_bytecode(&t.p, &t.text, &stream, 28, 0, 0, &mut scratch, &mut output).unwrap();
        let k_ns = timer.elapsed().as_nanos();
        assert_eq!(rc, 0);
        assert_eq!(expected.len(), output[0] as usize);
        for (i, name) in expected.iter().enumerate() {
            assert_eq!(output[i + 1], u64::from(size) - i as u64 - 1, "size {size}, {i}");
            assert_eq!(large.str(StrId(output[i + 1] as u32)), name);
        }
        println!("reverse={size} rust_ns={rust_ns} k_ns={k_ns}");
    }
    for name in ["z", "", "é", "z", "a", "aa", "\0", "e\u{301}"] {
        r.name = StrId(p.strings.len() as u32);
        p.strings.push(name.to_owned());
        p.resources.push(r.clone());
    }
    let mut bytes = Vec::new();
    let mut w = [0; 1024];
    let mut dst = [0; 1024];
    let mut t = Tables::new(&p);
    t.codes([Code { offset: 0, len: 0 }].into_iter());
    for _ in 0..total {
        bytes.clear();
        for _ in 0..next(seed) % 13 {
            let v = next(seed);
            bytes.push([8, 8, 8, 43, 53, 45, 2, 8][(v as usize >> 8) % 8]);
            bytes.extend_from_slice(&((v % 8) as u32).to_le_bytes());
        }
        bytes.push(40);
        let code = Code {
            offset: 0,
            len: bytes.len() as u32,
        };
        *t.p.last_mut().unwrap() = code.len;
        p.code.to_mut().clear();
        p.code.to_mut().extend_from_slice(&bytes);
        let names = api::surface_resource_reads(&p, [code].into_iter());
        let rc = k::cp_bytecode(&t.p, &t.text, &bytes, 28, 0, 0, &mut w, &mut dst).unwrap();
        assert_eq!(rc, 0, "resource input {bytes:?}");
        assert_eq!(names.len(), dst[0] as usize, "{bytes:?}");
        for (i, name) in names.iter().enumerate() {
            assert_eq!(dst[i + 1], sid(&p, name), "{bytes:?}");
        }
    }
}

fn main() {
    let mut seed = SEED;
    let mut bytes = Vec::new();
    let mut calls = Vec::new();
    let mut done = 0;
    let p = Plan::default();
    let mut name = String::new();
    let mut t = Tables::new(&p);
    let mut w = [0; 128];
    let mut dst = [0; 256];
    for i in 0..1_000_000 {
        bytes.clear();
        calls.clear();
        if i % 5 == 0 {
            let op = (next(&mut seed) % 3) as u8;
            bytes.push(op);
            bytes.extend_from_slice(&next(&mut seed).to_le_bytes()[..[8, 1, 4][op as usize]]);
            bytes.push(40);
        } else {
            program(&mut seed, &mut bytes, &mut calls);
        }
        check_flow(&bytes);
        for &at in &calls {
            bytes[at] %= 63;
        }
        check_scan(&bytes);

        let u = next(&mut seed);
        let b = BindingsRow {
            kind: if u & 7 == 0 {
                BindingKind::Prop
            } else {
                BindingKind::Style
            },
            id: if u & 1 == 1 {
                31
            } else {
                ((u >> 8) % 300) as u16
            },
            expr: Code { offset: 0, len: 0 },
            written: false,
        };
        let op = if u & 15 == 2 {
            Opcode::Return
        } else {
            Opcode::Call
        };
        let f = next(&mut seed);
        assert_eq!(
            code::guard_call(&b, op, f),
            k::cp_guard_call(b.kind as u32, b.id as u32, op as u32, f).unwrap(),
            "{u} {f}"
        );
        name.clear();
        if u % 4 == 0 {
            name.push_str("copyText");
        } else {
            for _ in 0..(u % 16) {
                name.push(
                    char::from_u32((next(&mut seed) % 0x110000) as u32).unwrap_or('\u{fffd}'),
                );
            }
        }
        t.text.clear();
        t.name(&name);
        let rc = k::cp_bytecode(&t.p, &t.text, &[], 2, 0, 0, &mut w, &mut dst).unwrap();
        assert_eq!(
            rc,
            u32::from(!api::clipboard_command(&p, &name)),
            "clipboard {name:?}"
        );
        let raw = next(&mut seed).to_le_bytes();
        let raw = &raw[..(u % 9) as usize];
        t.p[57] = raw.len() as u32;
        let rc = k::cp_bytecode(&t.p, raw, &[], 2, 0, 0, &mut w, &mut dst).unwrap();
        let want =
            std::str::from_utf8(raw).map_or(2, |s| u32::from(!api::clipboard_command(&p, s)));
        assert_eq!(rc, want, "raw name {raw:?}");
        done += 1;
    }
    println!("seed={SEED} scan={done} literal={done} flow={done} guard={done} clipboard={done} raw_utf8={done}");
    for depth in [65535, 65536, 65537] {
        let mut deep = vec![37; depth];
        deep.extend([38, 255, 255, 40]);
        check_flow(&deep);
    }
    println!("malformed={} deep=3", refusals());
    command_cases(&mut seed, done);
    reads(&mut seed, done);
    println!("resource_sets={done}");
}

// Commands share an arity field but each fixed predicate has its own
// acceptance boundary. The callback must see both pairs in body order.
fn command_cases(seed: &mut u64, total: usize) {
    let mut p = Plan::default();
    for name in [
        "setRootFontSize",
        "close",
        "showModal",
        "haptic",
        "scrollIntoView",
        "sendMIDI",
        "requestMIDIAccess",
        "",
        "close\0",
        "haptíc",
        "setRootFontSiz",
        "scrollIntoView ",
    ] {
        p.strings.push(name);
    }
    action(&mut p, &[35, 0, 0, 0, 0, 0, 0, 35, 0, 0, 0, 0, 0, 0, 40]);
    let t = Tables::new(&p);
    let mut w = [0; 256];
    let mut dst = [0; 512];
    let mut count = 0;
    for _ in 0..total {
        let bytes = p.code.to_mut();
        for at in [0, 7] {
            let v = next(seed);
            bytes[at + 1] = (v % 12) as u8;
            let argc = if v & 16 == 0 {
                ((v >> 8) % 10) as u16
            } else {
                (v >> 8) as u16
            };
            bytes[at + 5..at + 7].copy_from_slice(&argc.to_le_bytes());
        }
        let mut pairs = Vec::new();
        let hit = api::any_command(&p, |name, argc| {
            pairs.push((name.to_owned(), argc));
            argc == 7
        });
        let rc = k::cp_bytecode(&t.p, &t.text, &p.code, 23, 0, 0, &mut w, &mut dst).unwrap();
        assert_eq!(rc, 0, "{:?}", &p.code[..]);
        assert_eq!(dst[0] as usize, 1 + pairs.len() * 2);
        let mut replies = Vec::new();
        for (row, (name, argc)) in pairs.into_iter().enumerate() {
            assert_eq!(
                p.str(StrId(dst[2 + row * 2] as u32)),
                name,
                "{:?}",
                &p.code[..]
            );
            assert_eq!(dst[3 + row * 2], argc, "{:?}", &p.code[..]);
            replies.push(u8::from(argc == 7));
        }
        assert_eq!(k::cp_command_replies(&replies).unwrap(), hit as u32);
        let expected = [
            api::root_font_command_required(&p),
            api::dialog_commands_required(&p),
            api::haptic_commands_required(&p),
            api::list_seek_required(&p),
            api::never_wakes(&p),
        ];
        for (i, want) in expected.into_iter().enumerate() {
            let (op, flags) = if i == 4 { (27, 0) } else { (23, i as u32 + 1) };
            let rc =
                k::cp_bytecode(&t.p, &t.text, &p.code, op, flags, 0, &mut w, &mut dst).unwrap();
            assert_eq!(
                rc,
                u32::from(!want),
                "op={op} flags={flags} bytes={:?}",
                &p.code[..]
            );
        }
        count += 1;
    }
    println!("commands={count} replies={count} root_font={count} dialogs={count} haptic={count} seek={count} wakes={count}");
}
