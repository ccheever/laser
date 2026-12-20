//! @ref LLP 0049.017.013.012#known-bits
//! Emit typed operands and bits separately. The Lean reader gets no
//! source spelling and must recover the same normalized operation.
use super::super::{Labels, Result, Width, quad, register};

type Emission = (u32, String);

fn nat(s: &str, max: u32) -> Result<u32> {
    s.strip_prefix('#')
        .and_then(|n| n.parse::<u32>().ok())
        .filter(|&n| n <= max && s == format!("#{n}"))
        .ok_or_else(|| format!("expected an immediate from #0 through #{max}"))
}

fn gp(s: &str, wide: bool) -> Result<u32> {
    let (r, w) = register(s)?;
    if w != if wide { Width::X } else { Width::W } {
        return Err("wrong integer register width".into());
    }
    Ok(r as u32)
}

fn vec(s: &str, shape: &str) -> Result<u32> {
    Ok(quad::vector(s.strip_suffix(shape).ok_or("wrong vector shape")?)? as u32)
}

fn scalar(s: &str, kind: char) -> Result<u32> {
    vec(
        &format!(
            "v{}",
            s.strip_prefix(kind).ok_or("wrong scalar vector width")?
        ),
        "",
    )
}

fn target(labels: &Labels, pc: usize, dst: &str, n: u32) -> Result<(u32, usize)> {
    let t = *labels.get(dst).ok_or("unknown branch destination")?;
    let delta = t as i64 - pc as i64;
    if delta == 0 || !(-(1 << (n - 1))..1 << (n - 1)).contains(&delta) {
        return Err("zero or out-of-range displacement".into());
    }
    Ok((((delta as u32) & ((1 << n) - 1)) << 5, t))
}

// UBFM and SBFM aliases share one rotation and last-bit encoding.
fn field(op: &str, d: &str, a: &str, lsb: &str, width: Option<&str>) -> Result<Emission> {
    let wide = d.starts_with('x');
    let d = gp(d, wide)?;
    let a = gp(a, wide)?;
    let bits = if wide { 64 } else { 32 };
    let k = nat(lsb, bits - 1)?;
    let (r, s) = match width {
        None if op == "lsr" => (k, bits - 1),
        None => ((bits - k) % bits, bits - k - 1),
        Some(len) => {
            let size = nat(len, bits - k)?;
            if size == 0 {
                return Err("empty bit field".into());
            }
            if op.ends_with("iz") {
                ((bits - k) % bits, size - 1)
            } else {
                (k, k + size - 1)
            }
        }
    };
    let signed = op.starts_with('s');
    let base = 0x13000000 | if wide { 0x80400000 } else { 0 } | if signed { 0 } else { 0x40000000 };
    Ok((
        base | r << 16 | s << 10 | a << 5 | d,
        format!(".field {wide} {signed} {d} {a} {r} {s}"),
    ))
}

fn widen(op: &str, d: &str, a: &str, k: &str) -> Result<Emission> {
    let upper = op.ends_with('2');
    let unsigned = op.starts_with('u');
    let (n, src, dst) = match (upper, d.rsplit_once('.').map(|p| p.1)) {
        (false, Some("8h")) => (8, ".8b", ".8h"),
        (true, Some("8h")) => (8, ".16b", ".8h"),
        (false, Some("4s")) => (16, ".4h", ".4s"),
        (true, Some("4s")) => (16, ".8h", ".4s"),
        _ => return Err("expected byte to halfword or halfword to word widening".into()),
    };
    let d = vec(d, dst)?;
    let a = vec(a, src)?;
    let k = nat(k, n - 1)?;
    let bits =
        0x0f00a400 | (upper as u32) << 30 | (unsigned as u32) << 29 | (n + k) << 16 | a << 5 | d;
    Ok((bits, format!(".widen {upper} {unsigned} {d} {a} {n} {k}")))
}

fn fmov(d: &str, a: &str) -> Result<Emission> {
    let into = d.starts_with(['s', 'd']);
    let (v, r) = if into { (d, a) } else { (a, d) };
    let wide = r.starts_with('x');
    let (v, r) = (scalar(v, if wide { 'd' } else { 's' })?, gp(r, wide)?);
    let (d, a) = if into { (v, r) } else { (r, v) };
    let bits = if wide { 0x9e660000 } else { 0x1e260000 };
    Ok((
        bits | (into as u32) << 16 | a << 5 | d,
        format!(".move {wide} {into} {d} {a}"),
    ))
}

fn memory(op: &str, d: &str, addr: &str) -> Result<Option<Emission>> {
    let Some(s) = addr.strip_prefix('[').and_then(|s| s.strip_suffix(']')) else {
        return Ok(None);
    };
    let args = s.split(',').map(str::trim).collect::<Vec<_>>();
    let [base, index, scale @ ..] = args.as_slice() else {
        return Ok(None);
    };
    if !index.starts_with('x') {
        return Ok(None);
    }
    let vector = d.starts_with('q');
    let a = gp(base, true)?;
    let b = gp(index, true)?;
    let d = if vector {
        scalar(d, 'q')?
    } else {
        gp(d, false)?
    };
    let scaled = match scale {
        [] => false,
        ["lsl #2"] if !vector => true,
        ["lsl #4"] if vector => true,
        _ => return Err("register offsets use bytes or the access size".into()),
    };
    let load = op == "ldr";
    let fixed = if vector { 0x3ca06800 } else { 0xb8206800 };
    let bits = fixed | (load as u32) << 22 | b << 16 | (scaled as u32) << 12 | a << 5 | d;
    Ok(Some((
        bits,
        format!(".accessX {load} {vector} {d} {a} {b} {scaled}"),
    )))
}

pub(super) fn read(row: &str, pc: usize, labels: &Labels) -> Result<Option<Emission>> {
    let Some((op, rest)) = row.split_once(char::is_whitespace) else {
        return Ok(None);
    };
    let args = rest.split(',').map(str::trim).collect::<Vec<_>>();
    let (bits, term) = match (op, args.as_slice()) {
        ("b.hi" | "b.ls", [label]) => {
            let (off, t) = target(labels, pc, label, 19)?;
            let hi = op == "b.hi";
            return Ok(Some((
                0x54000008 | off | u32::from(!hi),
                format!(".above {hi} {t}"),
            )));
        }
        ("tbz" | "tbnz", [a, n, label]) => {
            let (off, t) = target(labels, pc, label, 14)?;
            let (a, k) = (gp(a, false)?, nat(n, 31)?);
            let nonzero = op == "tbnz";
            return Ok(Some((
                0x36000000 | (nonzero as u32) << 24 | k << 19 | off | a,
                format!(".bit {nonzero} {a} {k} {t}"),
            )));
        }
        ("csel", [d, a, b, c @ ("hs" | "lo" | "hi" | "ls")]) => {
            let src = |s: &str| if s == "wzr" { Ok(31) } else { gp(s, false) };
            let (d, a, b) = (gp(d, false)?, src(a)?, src(b)?);
            let cond = match *c {
                "hs" => 2,
                "lo" => 3,
                "hi" => 8,
                _ => 9,
            };
            return Ok(Some((
                0x1a800000 | b << 16 | cond << 12 | a << 5 | d,
                format!(".unsigned {d} {a} {b} {cond}"),
            )));
        }
        ("lsl" | "lsr", [d, a, k]) if k.starts_with('#') => field(op, d, a, k, None)?,
        ("ubfx" | "ubfiz" | "sbfx" | "sbfiz", [d, a, k, n]) => field(op, d, a, k, Some(n))?,
        ("lsl" | "lsr", [d, a, b]) => {
            let wide = d.starts_with('x');
            let (d, a, b) = (gp(d, wide)?, gp(a, wide)?, gp(b, wide)?);
            let right = op == "lsr";
            (
                0x1ac02000 | (wide as u32) << 31 | b << 16 | (right as u32) << 10 | a << 5 | d,
                format!(".shift {wide} {right} {d} {a} {b}"),
            )
        }
        ("mov", [d, k]) if k.starts_with("#-") => {
            let wide = d.starts_with('x');
            let d = gp(d, wide)?;
            let imm = nat(&k.replacen("#-", "#", 1), 65536)?
                .checked_sub(1)
                .ok_or("negative zero")?;
            (
                0x12800000 | (wide as u32) << 31 | imm << 5 | d,
                format!(".invert {wide} {d} {imm}"),
            )
        }
        ("add" | "sub", [d, a, b, scale]) if scale.starts_with("lsl ") => {
            let (d, a, b) = (gp(d, true)?, gp(a, true)?, gp(b, true)?);
            let k = nat(&scale[4..], 63)?;
            let sub = op == "sub";
            if k == 0 {
                let math = if sub { "minus" } else { "plus" };
                return Ok(Some((
                    0x8b000000 | (sub as u32) << 30 | b << 16 | a << 5 | d,
                    format!(".plain (.arm (.basic (.binary false .{math} {d} {a} {b})))"),
                )));
            }
            (
                0x8b000000 | (sub as u32) << 30 | b << 16 | k << 10 | a << 5 | d,
                format!(".offset {sub} {d} {a} {b} {k}"),
            )
        }
        ("ldr" | "str", [d, ..]) => {
            let Some((_, address)) = rest.split_once(',') else {
                return Ok(None);
            };
            let Some(result) = memory(op, d, address.trim())? else {
                return Ok(None);
            };
            result
        }
        ("sshll" | "sshll2" | "ushll" | "ushll2", [d, a, k]) => widen(op, d, a, k)?,
        ("fmov", [d, a]) => fmov(d, a)?,
        _ => return Ok(None),
    };
    Ok(Some((bits, format!(".extend ({term})"))))
}

#[test]
fn syntax_and_independent_llvm_encodings() {
    let labels = Labels::from([("next".to_string(), 1)]);
    for (s, word) in [
        ("b.hi next", 0x54000028),
        ("b.ls next", 0x54000029),
        ("tbnz w1,#4,next", 0x37200021),
        ("csel w14,w10,wzr,hs", 0x1a9f214e),
        ("csel w15,w12,wzr,hi", 0x1a9f818f),
        ("sbfx x7,x1,#4,#1", 0x93441027),
        ("ubfiz w6,w1,#2,#2", 0x531e0426),
        ("lsl w12,w1,#3", 0x531d702c),
        ("lsr w7,w6,#1", 0x53017cc7),
        ("lsr x13,x13,x12", 0x9acc25ad),
        ("mov x13,#-1", 0x9280000d),
        ("add x8,x0,x6,lsl #2", 0x8b060808),
        ("sub x10,x0,x7,lsl #5", 0xcb07140a),
        ("ldr q2,[x0,x6]", 0x3ce66802),
        ("str q3,[x2,x6,lsl #4]", 0x3ca67843),
        ("ldr w10,[x0,x6,lsl #2]", 0xb866780a),
        ("str w11,[x2,x6]", 0xb826684b),
        ("fmov d6,x13", 0x9e6701a6),
        ("fmov s28,w4", 0x1e27009c),
        ("fmov w4,s28", 0x1e260384),
        ("fmov x12,d4", 0x9e66008c),
        ("sshll v6.8h,v6.8b,#0", 0x0f08a4c6),
        ("sshll2 v25.4s,v6.8h,#0", 0x4f10a4d9),
        ("sshll v6.4s,v6.4h,#0", 0x0f10a4c6),
        ("ushll2 v7.4s,v3.8h,#5", 0x6f15a467),
    ] {
        let (got, _) = read(s, 0, &labels).unwrap().unwrap();
        assert_eq!(got, word, "{s}");
    }
    for s in [
        "tbnz w1,#32,next",
        "sfake x1,x2",
        "ubfx w0,w1,#31,#2",
        "ubfiz w0,w1,#0,#0",
        "sbfx x2,w2,#4,#1",
        "lsr w6,w7,x8",
        "lsl x1,x2,#64",
        "mov x0,#-0",
        "mov w7,#-65537",
        "ldr q1,[x0,x6,lsl #2]",
        "fmov s8,w1",
        "fmov d1,w2",
        "sshll v0.4s,v1.8h,#0",
        "sshll2 v0.4s,v1.8h,#16",
    ] {
        assert!(!matches!(read(s, 0, &labels), Ok(Some(_))), "{s}");
    }
}
