use super::*;
use laser_ir::elaborate_source;
use laser_pilot::{ExecOutcome, PilotState, Val};
use laser_syntax::compact::{self, Layout, lower_with_asm};

const BITS: &str = include_str!("../../../examples/native_bits.lsrk");
const REVERSE: &str = include_str!("../../../examples/bit_reverse.lsrk");
const WIDTH: &str = include_str!("../../../examples/bit_width.lsrk");
const PRODUCT: &str = include_str!("../../../examples/range_map.lsrk");
const PAGE: &str = include_str!("../../../examples/marked_span.lsrk");
const PRESSURE: &str = r#"fn combine(a,b,c,d,e,f: u32) -> u32:
	unsafe asm arm64 "add {tmp}, {a}, {b}" "eor {out}, {c}, {d}" "add {out}, {out}, {tmp}" "add {out}, {out}, {e}" "eor {out}, {out}, {f}" "add {out}, {out}, {a}"
	unsafe asm x86_64 "mov {a}, {tmp}" "add {b}, {tmp}" "mov {c}, {out}" "xor {d}, {out}" "add {tmp}, {out}" "add {e}, {out}" "xor {f}, {out}" "add {a}, {out}"
	facets no_gc
	let t=a+%b
	return ((((c^d)+%t)+%e)^f)+%a

@export_abi
pub fn pressure(a,b,c,d,e,f: u32) -> u32:
	facets no_gc
	let first=combine(a: a,b: b,c: c,d: d,e: e,f: f)
	let second=combine(a: first,b: first,c: b,d: a,e: d,f: e)
	return ((second^c)+%d)^f
"#;
fn render(k: &str, arch: &str, check: bool, pfx: &str) -> Result<EmittedBundle, String> {
    let (src, v) = lower_with_asm(k)?;
    let m = elaborate_source("bits", &src);
    assert!(!m.has_errors(), "{:?}", m.diagnostics);
    emit_assembly(
        &m,
        &v,
        arch,
        check,
        EmitOptions {
            symbol_prefix: pfx.into(),
            ..Default::default()
        },
    )
}

#[test]
fn portable_reference_survives_every_layout_and_runs_in_pilot() {
    for src in [BITS, REVERSE, WIDTH, PRODUCT, PAGE, PRESSURE] {
        let pair = lower_with_asm(src).unwrap();
        for layout in [Layout::Compact, Layout::Spaces, Layout::Readable] {
            let formatted = compact::format(src, layout).unwrap();
            assert_eq!(pair, lower_with_asm(&formatted).unwrap());
            assert_eq!(formatted, compact::format(&formatted, layout).unwrap());
        }
        assert!(!pair.0.contains("unsafe asm"));
        let m = elaborate_source("portable", &pair.0);
        assert!(!m.has_errors(), "{:?}", m.diagnostics);
        assert!(
            !emit_module(
                &m,
                EmitOptions {
                    external_rt_h: true,
                    ..Default::default()
                }
            )
            .c_source
            .contains("__asm__(")
        );
        let mut pilot = PilotState::new(&m, 1000000);
        for x in [0u64, 1, 0x8000_0000, 0x0102_0304_0506_0708, u64::MAX] {
            let arg = Val::Int(x.into());
            let y = x as u32;
            let int = Val::Int(y.into());
            let run = |n: u64| ExecOutcome::Return(Val::Int(n.into()));
            match src {
                BITS => {
                    assert_eq!(pilot.eval_fn("swap_bytes", &mut [arg]), run(x.swap_bytes()));
                    assert_eq!(
                        pilot.eval_fn("mix", &mut [int, Val::Int(5)]),
                        run((y ^ 5).rotate_right(7).wrapping_add(y).into())
                    );
                }
                WIDTH => assert_eq!(
                    pilot.eval_fn("leading_zeros", &mut [int]),
                    run(y.leading_zeros().into())
                ),
                REVERSE => assert_eq!(
                    pilot.eval_fn("reverse_bits", &mut [int]),
                    run(y.reverse_bits().into())
                ),
                PRODUCT => assert_eq!(
                    pilot.eval_fn("high_product", &mut [arg.clone(), arg]),
                    run(((x as u128 * x as u128) >> 64) as u64)
                ),
                _ => {}
            }
        }
    }
}

#[test]
fn reject_invalid_variants_even_on_portable_builds() {
    let good = "fn f(x: u32) -> u32:\n\tunsafe asm arm64 \"mov {out}, {x}\"\n\treturn x\n";
    for bad in [
        "arm64 \"mov {out}, {tmp}\"",
        "arm64 \"mov {tmp}, {x}\"",
        "arm64 \"clz {out}, {out}\"",
        "arm64 \"rev32 {out}, {x}\"",
        "arm64 \"umulh {out}, {x}, {x}\"",
        "arm64 \"ror {out}, {x}, 32\"",
        "arm64 \"mov {out}, x1\"",
        "arm64 \"mov {x}, {out}\"",
        "arm64 \"mov {out}, {z}\"",
        "arm64 \"mov {out}, {x}; nop\"",
        "arm64 \"ldr {out}, [{x}]\"",
        "arm64 \"br {x}\"",
        "x86_64 \"bswap {out}\"",
        "x86_64 \"add {x}, {out}\"",
        "x86_64 \"mov {tmp}, {out}\"",
        "x86_64 \"mov {x}, {out}\" \"shl {x}, {out}\"",
        "arm64 \".byte 0\"",
        "other \"mov {out}, {x}\"",
        "arm64 \"mov {out}, {x}\"\n\tunsafe asm arm64 \"mov {out}, {x}\"",
    ] {
        let src = good.replace("arm64 \"mov {out}, {x}\"", bad);
        assert!(compact::lower(&src).is_err(), "{bad}");
    }
    for bad in [
        good.replace("u32", "u8"),
        good.replace("x:", "edit x:"),
        good.replace("return x", ""),
        good.replace("unsafe asm", "let y=x\n\tunsafe asm"),
        good.replace("unsafe asm", "if true:\n\t\tunsafe asm"),
    ] {
        assert!(compact::lower(&bad).is_err(), "{bad}");
    }
}

#[test]
fn require_target_total_body_and_uncertified_build() {
    assert!(render(REVERSE, "x86_64", false, "s_").is_err());
    assert!(render(REVERSE, "wasm32", true, "s_").is_err());
    for s in [
        BITS.replace("+%x", "+x"),
        BITS.replace("let v=x^y", "let v=x/y"),
        BITS.replace("let v=x^y", "let v=clz32(x+y)"),
        BITS.replace("let v=x^y", "requires x>0\n\tlet v=x^y"),
        BITS.replace("var word=x", "let w=swap_bytes(x: x)\n\tvar word=w"),
    ] {
        assert!(render(&s, "arm64", false, "s_").is_err());
    }
    let (src, vars) = lower_with_asm(BITS).unwrap();
    let mut m = elaborate_source("test", &src);
    assert!(
        emit_assembly(
            &m,
            &vars,
            "arm64",
            true,
            EmitOptions {
                guard_loops: true,
                ..Default::default()
            }
        )
        .is_err()
    );
    assert!(emit_assembly(&m, &[], "arm64", true, Default::default()).is_err());
    m.functions[0].certify.no_trap = true;
    assert!(emit_assembly(&m, &vars, "arm64", true, Default::default()).is_err());
    for arch in ["arm64", "x86_64"] {
        let out = render(BITS, arch, false, "fast_").unwrap();
        assert_eq!(out.checks_elided, 0);
        for unit in [&out.c_source, &out.c_header, &out.rust_ffi] {
            assert!(unit.starts_with(&format!("// Laser K trusted assembly for {arch}")));
        }
        assert!(
            out.c_source
                .contains("static LASER_ALWAYS_INLINE uint32_t fast_swap(")
        );
        assert!(out.c_source.contains(r#""=&r"(_result), "=&r"(_tmp)"#));
        assert!(!out.c_source.contains("__k_reference_"));
        assert!(out.c_source.contains(if arch == "arm64" {
            "rev %0, %1"
        } else {
            "{bswapq %0|bswap %0}"
        }));
    }
}

#[test]
#[cfg(any(target_arch = "aarch64", target_arch = "x86_64"))]
fn native_under_pressure_and_wrong_instruction_in_a_private_helper() {
    let arch = if cfg!(target_arch = "aarch64") {
        "arm64"
    } else {
        "x86_64"
    };
    let mutant = BITS
        .replace("rev {out}", "rev16 {out}")
        .replace("bswap {out}", "not {out}")
        .replace("}, 7\"", "}, 8\"")
        .replace("ror 7,", "ror 8,");
    let shifted = r#"@export_abi
pub fn shifted(x, y: u32) -> u32:
	unsafe asm arm64 "lsrv {out}, {x}, {y}"
	facets no_gc
	return as_u32(as_u64(x >> y))

@export_abi
pub fn narrowed(x: u32) -> u32:
	unsafe asm arm64 "lsl {out}, {x}, 24" "lsr {out}, {out}, 24"
	facets no_gc
	return as_u32(as_u8(x))
"#;
    let joined = format!("{BITS}\n{PRESSURE}");
    let mut c = render(&joined, arch, false, "a_").unwrap().c_source;
    c += &render(&joined, arch, true, "b_").unwrap().c_source;
    c += &render(&mutant, arch, true, "bad_").unwrap().c_source;
    if arch == "arm64" {
        c += &render(PAGE, arch, true, "p_").unwrap().c_source;
        c += &render(shifted, arch, true, "p_").unwrap().c_source;
    }
    c += r#"
#include <assert.h>
int main(void) {
#if defined(__aarch64__)
    uint64_t words[8]={0};
    Span span={0};
    assert(p_marked_span((LaserSliceU64){words,7},&span)==LASER_TRAP_CONTRACT);
    for(unsigned i=0;i<512;i++){
        words[i/64]=UINT64_C(1)<<(i%64);
        assert(!p_marked_span((LaserSliceU64){words,8},&span) && span.start==i && span.end==i+1);
        words[i/64]=0;
        uint32_t out=0;
        assert(!p_shifted(0x80000000u,i,&out) && out==(0x80000000u>>(i&31)));
        assert(!p_narrowed(i,&out) && out==(i&255));
    }
#endif
    uint64_t y=77;
    uint32_t z=99, w=0;
    assert(bad_swap_bytes(UINT64_C(0x0102030405060708), &y)==LASER_TRAP_CONTRACT && y==77);
    assert(bad_mix(1,0,&z)==LASER_TRAP_CONTRACT && z==99);
    uint64_t s=1234;
    for(unsigned i=0;i<50000;i++){
        s^=s<<13; s^=s>>7; s^=s<<17;
        uint32_t a=(uint32_t)s, b=(uint32_t)(s>>32), v=a^b;
        assert(a_swap_bytes(s,&y)==0 && y==__builtin_bswap64(s));
        assert(b_swap_bytes(s,&y)==0 && y==__builtin_bswap64(s));
        assert(a_mix(a,b,&z)==0 && z==(((v>>7)|(v<<25))+a));
        assert(b_mix(a,b,&w)==0 && w==z);
        assert(a_pressure(a,b,v,~a,~b,i,&z)==0);
        assert(b_pressure(a,b,v,~a,~b,i,&w)==0 && w==z);
    }
    return 0;
}
"#;
    for (opt, sanitize) in [("-O0", false), ("-O3", false), ("-O1", true)] {
        let exe = std::env::temp_dir().join(format!("laser-assembly-{}-{opt}", std::process::id()));
        compile_c_to_executable(&c, &exe, opt, sanitize).unwrap();
        let status = std::process::Command::new(&exe).status().unwrap();
        std::fs::remove_file(exe).unwrap();
        assert!(status.success());
    }
}
