//! @ref LLP 0049.017.012.000#four-word-registers-at-the-cut
//! Physical frame effects use one slot for all aliases of a register.
//! The proof environment separately names each low-to-high word.
use super::{Result, Width, isa, register};

pub(super) struct Instruction {
    pub word: u32,
    pub operands: String,
    pub reads: u128,
    pub writes: u128,
    pub store: bool,
}

pub(super) fn vector(s: &str) -> Result<usize> {
    let id = s.strip_prefix('v').ok_or("expected vN")?;
    let (q, _) = register(&format!("q{id}"))?;
    Ok(q - isa::VECTOR)
}

pub(super) fn lanes(v: usize) -> std::ops::Range<usize> {
    let start = 128 + 4 * v;
    start..start + 4
}

fn gp(s: &str, expected: Width) -> Result<usize> {
    let (n, width) = register(s)?;
    if width != expected {
        return Err(format!("expected {expected:?} register"));
    }
    Ok(n)
}

fn arranged(s: &str, shape: &str) -> Result<usize> {
    vector(
        s.strip_suffix(shape)
            .ok_or_else(|| format!("expected vN{shape}"))?,
    )
}

pub(super) fn element(s: &str) -> Result<(usize, usize)> {
    let (v, k) = s.split_once(".s[").ok_or("expected vN.s[lane]")?;
    let index = match k {
        "0]" => 0,
        "1]" => 1,
        "2]" => 2,
        "3]" => 3,
        _ => return Err("expected lane 0 through 3".into()),
    };
    Ok((vector(v)?, index))
}

fn vbit(v: usize) -> u128 {
    1 << (32 + v)
}

fn indexed(s: &str, prefix: char) -> Result<usize> {
    vector(&format!(
        "v{}",
        s.strip_prefix(prefix).ok_or("expected vector alias")?
    ))
}

pub(super) fn parse(row: &str) -> Result<Option<Instruction>> {
    let Some((op, rest)) = row.split_once(char::is_whitespace) else {
        return Ok(None);
    };
    let rest = rest.trim();
    if !matches!(
        op,
        "add"
            | "sub"
            | "mla"
            | "movi"
            | "dup"
            | "ldr"
            | "ldp"
            | "str"
            | "stp"
            | "ins"
            | "mov"
            | "umov"
            | "addv"
            | "cmeq"
            | "eor"
            | "orr"
            | "and"
            | "bic"
    ) {
        return Ok(None);
    }
    if !rest.starts_with(['v', 'q', 's']) && op != "umov" && !(op == "add" && rest.contains("uxtw"))
    {
        return Ok(None);
    }
    let args = rest.split(',').map(str::trim).collect::<Vec<_>>();
    let fields = |d: usize, a: usize| d as u32 | (a as u32) << 5;
    let (word, code, reads, writes) = match (op, args.as_slice()) {
        ("add", [dst, base, i, "uxtw #2"]) => {
            let d = gp(dst, Width::X)?;
            let a = gp(base, Width::X)?;
            let b = gp(i, Width::W)?;
            (
                0x8b204800 | fields(d, a) | (b as u32) << 16,
                format!("address {d} {a} {b}"),
                (1 << a) | (1 << b),
                1 << d,
            )
        }
        ("ldr" | "str", [dst, ptr]) | ("ldp" | "stp", [dst, _, ptr]) => {
            let d = indexed(dst, 'q')?;
            let a = gp(
                ptr.strip_prefix('[')
                    .and_then(|x| x.strip_suffix(']'))
                    .ok_or("expected [xN]")?
                    .trim(),
                Width::X,
            )?;
            if op == "stp" {
                let b = indexed(args[1], 'q')?;
                (
                    0xad000000 | fields(d, a) | (b as u32) << 10,
                    format!("savePair {d} {b} {a}"),
                    (1 << a) | vbit(d) | vbit(b),
                    0,
                )
            } else if op == "str" {
                (
                    0x3d800000 | fields(d, a),
                    format!("save {d} {a}"),
                    (1 << a) | vbit(d),
                    0,
                )
            } else if op == "ldp" {
                let b = indexed(args[1], 'q')?;
                if d == b {
                    return Err("paired load needs distinct destinations".into());
                }
                (
                    0xad400000 | fields(d, a) | (b as u32) << 10,
                    format!("pair {d} {b} {a}"),
                    1 << a,
                    vbit(d) | vbit(b),
                )
            } else {
                (
                    0x3dc00000 | fields(d, a),
                    format!("load {d} {a}"),
                    1 << a,
                    vbit(d),
                )
            }
        }
        ("movi", [dst, k]) => {
            let d = arranged(dst, ".4s")?;
            let n = k
                .strip_prefix('#')
                .and_then(|i| i.parse::<u8>().ok().filter(|x| x.to_string() == i))
                .ok_or("expected unsigned 8-bit immediate")? as u32;
            (
                0x4f000400 | ((n & 224) << 11) | ((n & 31) << 5) | d as u32,
                format!("splat {d} {n}"),
                0,
                vbit(d),
            )
        }
        // @ref LLP 0049.017.013.014#word-sources — one logical word,
        // one physical vector read. Source and destination may alias.
        ("dup", [dst, src]) if src.starts_with('v') => {
            let d = arranged(dst, ".4s")?;
            let (a, j) = element(src)?;
            (
                0x4e040400 | fields(d, a) | (j as u32) << 19,
                format!("broadcast {d} {}", lanes(a).start + j),
                vbit(a),
                vbit(d),
            )
        }
        ("dup", [dst, src]) => {
            let d = arranged(dst, ".4s")?;
            let a = gp(src, Width::W)?;
            (
                0x4e040c00 | fields(d, a),
                format!("broadcast {d} {a}"),
                1 << a,
                vbit(d),
            )
        }
        ("mov" | "ins", [dst, src]) => {
            let (d, j) = element(dst)?;
            let a = gp(src, Width::W)?;
            (
                0x4e041c00 | fields(d, a) | (j as u32) << 19,
                format!("insert {d} {j} {a}"),
                vbit(d) | (1 << a),
                vbit(d),
            )
        }
        ("umov", [dst, src]) => {
            let d = gp(dst, Width::W)?;
            let (a, j) = element(src)?;
            (
                0x0e043c00 | fields(d, a) | (j as u32) << 19,
                format!("extract {d} {a} {j}"),
                vbit(a),
                1 << d,
            )
        }
        // @ref LLP 0049.017.013.015#checked-arithmetic
        ("mla", [dst, lhs, rhs]) => {
            let d = arranged(dst, ".4s")?;
            let a = arranged(lhs, ".4s")?;
            let (b, j) = element(rhs)?;
            let lane = ((j as u32 & 1) << 21) | ((j as u32 >> 1) << 11);
            (
                0x6f800000 | fields(d, a) | (b as u32) << 16 | lane,
                format!("accumulate {d} {a} {}", lanes(b).start + j),
                vbit(d) | vbit(a) | vbit(b),
                vbit(d),
            )
        }
        ("addv", [dst, src]) => {
            let d = indexed(dst, 's')?;
            let a = arranged(src, ".4s")?;
            (
                0x4eb1b800 | fields(d, a),
                format!("sum {d} {a}"),
                vbit(a),
                vbit(d),
            )
        }
        ("cmeq", [dst, src, "#0"]) => {
            let d = arranged(dst, ".4s")?;
            let a = arranged(src, ".4s")?;
            (
                0x4ea09800 | fields(d, a),
                format!("zero {d} {a}"),
                vbit(a),
                vbit(d),
            )
        }
        (_, [dst, x, y]) => {
            let (fixed, shape, op) = match op {
                "add" => (0x4ea08400, ".4s", "plus"),
                "sub" => (0x6ea08400, ".4s", "minus"),
                "eor" => (0x6e201c00, ".16b", "bxor"),
                "and" => (0x4e201c00, ".16b", "band"),
                "orr" => (0x4ea01c00, ".16b", "bor"),
                "bic" => (0x4e601c00, ".16b", "clear"),
                _ => return Err("unsupported four-word operation".into()),
            };
            let d = arranged(dst, shape)?;
            let a = arranged(x, shape)?;
            let b = arranged(y, shape)?;
            let code = if op == "clear" {
                format!("clear {d} {a} {b}")
            } else {
                format!("binary .{op} {d} {a} {b}")
            };
            (
                fixed | fields(d, a) | (b as u32) << 16,
                code,
                vbit(a) | vbit(b),
                vbit(d),
            )
        }
        _ => return Err("unsupported four-word operands".into()),
    };
    Ok(Some(Instruction {
        word,
        operands: format!(".quad (.{code})"),
        reads,
        writes,
        store: matches!(op, "str" | "stp"),
    }))
}

#[test]
fn four_word_encodings_match_llvm_mc() {
    // llvm-mc -triple=arm64-apple-darwin -show-encoding
    // Separate from the Lean decoder, including encodings that the
    // selected applications don't exercise, and high register fields.
    for (source, word) in [
        ("add x6,x0,w4,uxtw #2", 0x8b244806),
        ("ldr q3,[x6]", 0x3dc000c3),
        ("str q3,[x6]", 0x3d8000c3),
        ("stp q3,q5,[x6]", 0xad0014c3),
        ("stp q31,q31,[x15]", 0xad007dff),
        ("ldp q3,q5,[x6]", 0xad4014c3),
        ("movi v3.4s,#0", 0x4f000403),
        ("movi v31.4s,#255", 0x4f0707ff),
        ("mov v2.s[3],w7", 0x4e1c1ce2),
        ("dup v3.4s,w7", 0x4e040ce3),
        ("dup v3.4s,v7.s[0]", 0x4e0404e3),
        ("dup v5.4s,v20.s[1]", 0x4e0c0685),
        ("dup v21.4s,v21.s[2]", 0x4e1406b5),
        ("dup v31.4s,v31.s[3]", 0x4e1c07ff),
        ("umov w6,v3.s[2]", 0x0e143c66),
        ("addv s6,v29.4s", 0x4eb1bba6),
        ("cmeq v3.4s,v4.4s,#0", 0x4ea09883),
        ("eor v16.16b,v20.16b,v19.16b", 0x6e331e90),
        ("and v3.16b,v5.16b,v7.16b", 0x4e271ca3),
        ("bic v3.16b,v5.16b,v7.16b", 0x4e671ca3),
        ("orr v3.16b,v5.16b,v7.16b", 0x4ea71ca3),
        ("add v3.4s,v5.4s,v7.4s", 0x4ea784a3),
        ("sub v3.4s,v5.4s,v7.4s", 0x6ea784a3),
    ] {
        assert_eq!(parse(source).unwrap().unwrap().word, word, "{source}");
    }
}

#[test]
fn lane_broadcast_reads_one_slot_and_clobbers_one_vector() {
    for a in 0usize..32 {
        for d in 0usize..32 {
            for j in 0..4 {
                let source = format!("dup v{d}.4s,v{a}.s[{j}]");
                let parsed = parse(&source);
                if (8..16).contains(&a) || (8..16).contains(&d) {
                    assert!(parsed.is_err(), "{source}");
                    continue;
                }
                let op = parsed.unwrap().unwrap();
                assert_eq!(
                    op.word,
                    (0x4e040400 | j << 19 | a << 5 | d) as u32,
                    "{source}"
                );
                assert_eq!(op.reads, 1 << (32 + a));
                assert_eq!(op.writes, 1 << (32 + d));
                assert_eq!(
                    op.operands,
                    format!(".quad (.broadcast {d} {})", 128 + 4 * a + j)
                );
            }
        }
    }
    for bad in [
        "v8.4s,v1.s[0]",
        "v0.4s,v15.s[0]",
        "v0.4s,v32.s[0]",
        "v0.4s,v0.s[4]",
        "v0.2s,v0.s[0]",
        "v0.4s,v0.s[01]",
        "v0.4s,v0.4s",
        "v0.4s,x4",
    ] {
        assert!(parse(&format!("dup {bad}")).is_err(), "{bad}");
    }
}

#[test]
fn multiply_add_keeps_the_accumulator_live() {
    for (line, w) in [
        ("mla v0.4s,v1.4s,v2.s[0]", 0x6f820020),
        ("mla v0.4s,v1.4s,v2.s[1]", 0x6fa20020),
        ("mla v0.4s,v1.4s,v2.s[2]", 0x6f820820),
        ("mla v0.4s,v1.4s,v2.s[3]", 0x6fa20820),
        ("mla v2.4s,v3.4s,v31.s[3]", 0x6fbf0862),
        ("mla v31.4s,v31.4s,v31.s[3]", 0x6fbf0bff),
    ] {
        let v = parse(line).unwrap().unwrap();
        assert_eq!(v.word, w, "{line}");
        let d = (w & 31) as usize;
        let a = (w >> 5 & 31) as usize;
        let b = (w >> 16 & 31) as usize;
        assert_eq!(v.reads, vbit(d) | vbit(a) | vbit(b));
        assert_eq!(v.writes, vbit(d));
    }
    for row in [
        "v0.4s,v1.4s,v2.s[4]",
        "v8.4s,v0.4s,v1.s[2]",
        "v0.4s,v15.4s,v1.s[0]",
        "v1.4s,v0.4s,v10.s[1]",
        "v0.4h,v1.4h,v20.h[2]",
    ] {
        assert!(parse(&format!("mla {row}")).is_err(), "{row}");
    }
}
