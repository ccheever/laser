use super::*;
use laser_ir::elaborate_source;
use std::{fs, process::Command};

const K: &str = r#"@export_abi
pub fn back(src: Slice[u32], edit dst: Slice[u32], n, base: u32) -> u32:
	facets no_gc, fuel
	for i in 0..<n:
		dst[i]=99
		dst[i]=src[(base-i)+2]
	return n

@export_abi
pub fn step(src: Slice[u32], edit dst: Slice[u32], n, base: u32) -> u32:
	facets no_gc, fuel
	for i in 0..<n:
		dst[i]=99
		dst[i]=src[2*(base+i)+1]
	return n

@export_abi
pub fn shifted(edit dst: Slice[u32], n: u32) -> u32:
	facets no_gc, fuel
	for i in 0..<n:
		dst[i+1]=dst[i]
	return n
"#;

fn module(k: &str) -> laser_ir::IrModule {
    let mut m = elaborate_source("scan", &laser_syntax::compact::lower(k).unwrap());
    assert!(!m.has_errors(), "{:?}", m.diagnostics);
    laser_verify::verify_module(&mut m);
    m
}

#[test]
fn dynamic_guards_are_separate_from_static_approval() {
    let m = module(K);
    let options = EmitOptions {
        guard_loops: true,
        ..Default::default()
    };
    let a = emit_module(&m, EmitOptions::default());
    let b = emit_module(&m, options.clone());
    assert_eq!(a.guarded_loops, 0);
    assert_eq!(b.guarded_loops, 3);
    assert!(b.guarded_checks > 3);
    assert_eq!(a.checks_elided, b.checks_elided);
    assert_eq!(a.checks_emitted, b.checks_emitted);
    assert_eq!(a.c_source, emit_module(&m, EmitOptions::default()).c_source);
    for forced in [true, false] {
        let opts = EmitOptions {
            force_all_checks: forced,
            audit_deleted_checks: !forced,
            ..options.clone()
        };
        let guard = emit_module(&m, opts.clone());
        assert_eq!(guard.guarded_loops, 0);
        assert_eq!(
            guard.c_source,
            emit_module(
                &m,
                EmitOptions {
                    guard_loops: false,
                    ..opts
                }
            )
            .c_source
        );
    }
    for change in ["src[i*i]", "src[i+%base]", "src[i/n]", "src[dst[i]]"] {
        let only = &K[..K[1..].find("@export_abi").unwrap() + 1];
        let input = module(&only.replace("src[(base-i)+2]", change));
        assert_eq!(
            emit_module(&input, options.clone()).guarded_loops,
            0,
            "{change}"
        );
    }
}

#[test]
fn unsuccessful_guard_preserves_partial_writes_and_traps() {
    let m = module(K);
    let emit = |prefix: &str, forced: bool| {
        emit_module(
            &m,
            EmitOptions {
                symbol_prefix: prefix.into(),
                guard_loops: true,
                force_all_checks: forced,
                ..Default::default()
            },
        )
        .c_source
    };
    let src = emit("quick_", false)
        + &emit("checked_", true)
        + r#"
#include <assert.h>
typedef uint32_t (*copy_fn)(LaserSliceU32,LaserMutSliceU32,uint32_t,uint32_t,uint32_t*);
static void compare(copy_fn a, copy_fn b, uint32_t n, uint32_t base, uint32_t in, uint32_t out) {
    uint32_t src[64], x[64], y[64], p=77,q=77;
    for (uint32_t i=0;i<64;++i) {src[i]=1000+i; x[i]=y[i]=0xdeadbeef;}
    uint32_t u=a((LaserSliceU32){src,in},(LaserMutSliceU32){x,out},n,base,&p);
    uint32_t v=b((LaserSliceU32){src,in},(LaserMutSliceU32){y,out},n,base,&q);
    assert(u==v && p==q && memcmp(x,y,sizeof x)==0);
}
int main(void) {
    uint32_t src[]={11,22,33,44},dst[]={5,6,7,8},result=77;
    // Final mathematical index 1 is valid, but the intermediate 1 - 2 traps.
    uint32_t code=quick_back((LaserSliceU32){src,4},(LaserMutSliceU32){dst,4},3,1,&result);
    assert(code==LASER_TRAP_OVERFLOW && result==77);
    assert(dst[0]==44 && dst[1]==33 && dst[2]==99 && dst[3]==8);
    // Overflow while forming an address expression must preserve the first write.
    code=quick_step((LaserSliceU32){src,4},(LaserMutSliceU32){dst,4},1,2147483648u,&result);
    assert(code==LASER_TRAP_OVERFLOW && dst[0]==99);
    code=quick_step((LaserSliceU32){src,4},(LaserMutSliceU32){dst,4},0,UINT32_MAX,&result);
    assert(code==LASER_OK && result==0 && dst[0]==99);
    // Same-buffer dependencies must keep scalar ordering.
    code=quick_shifted((LaserMutSliceU32){src,4},3,&result);
    assert(code==LASER_OK && result==3 && src[1]==11 && src[2]==11 && src[3]==11);
    const uint32_t edges[]={0,1,2,3,4,7,8,9,15,16,31,32,61,63,64,65,2147483646u,2147483647u,2147483648u,UINT32_MAX-1,UINT32_MAX};
    uint32_t seed=38911;
    for(unsigned t=0;t<50000;t++){
        seed=seed*1664525u+1013904223u;
        uint32_t n=(t&1)?(seed>>16)%66:edges[(t/2)%21];
        uint32_t base=(t%3)?(seed>>7)%65:edges[(t/3)%21];
        uint32_t in=(seed>>12)%65,out=seed%65;
        compare(quick_step,checked_step,n,base,in,out);
        compare(quick_back,checked_back,n,base,in,out);
    }
    return 0;
}
"#;
    for sanitize in [false, true] {
        let exe =
            std::env::temp_dir().join(format!("laser-loopguard-{}-{sanitize}", std::process::id()));
        compile_c_to_executable(&src, &exe, if sanitize { "-O1" } else { "-O3" }, sanitize)
            .unwrap();
        assert!(Command::new(&exe).status().unwrap().success());
        fs::remove_file(exe).unwrap();
    }
}

const RESIDUES: &str = r#"@export_abi
pub fn write_mod(divisor, skip: u32, edit buf: Slice[u32]) -> u32:
	facets no_gc, fuel
	for i in 0..<65536:
		buf[i]=7
		if i>=skip:
			buf[i]=i%divisor
	return 65536
"#;

#[test]
fn bounded_remainder_respects_the_loop_and_audit_mode() {
    let opts = EmitOptions {
        guard_loops: true,
        ..Default::default()
    };
    let m = module(RESIDUES);
    let slow = emit_module(&m, EmitOptions::default());
    let fast = emit_module(&m, opts.clone());
    assert_eq!(slow.bounded_remainders, 0);
    assert_eq!(fast.bounded_remainders, 1);
    assert_eq!(slow.checks_elided, fast.checks_elided);
    assert_eq!(slow.checks_emitted, fast.checks_emitted);
    for force in [true, false] {
        let code = emit_module(
            &m,
            EmitOptions {
                force_all_checks: force,
                audit_deleted_checks: !force,
                ..opts.clone()
            },
        );
        assert_eq!(code.bounded_remainders, 0);
        assert!(!code.c_source.contains("_recip_"));
    }
    for (from, to) in [
        ("0..<65536", "0..<65537"),
        ("0..<65536", "0..<127"),
        ("0..<65536", "1..<65536"),
        ("0..<65536", "0..<skip"),
        ("i%divisor", "(i+1)%divisor"),
        ("i%divisor", "i%5"),
        ("i%divisor", "divisor%i"),
    ] {
        let input = module(&RESIDUES.replace(from, to));
        assert_eq!(
            emit_module(&input, opts.clone()).bounded_remainders,
            0,
            "{to}"
        );
    }
}

#[test]
fn bounded_remainder_preserves_zero_divisor_timing_and_wide_fallback() {
    let m = module(RESIDUES);
    let emit = |prefix: &str, guards: bool| {
        emit_module(
            &m,
            EmitOptions {
                guard_loops: guards,
                symbol_prefix: prefix.to_string(),
                ..Default::default()
            },
        )
        .c_source
    };
    let fast = emit("quick_", true);
    // Artificially widen an already selected loop. A transformed expression
    // must still handle x=65536, d=65536 without returning x as the remainder.
    let wider = fast
        .replace("quick_", "wider_")
        .replace("(uint32_t)(65536u);", "(uint32_t)(65541u);");
    assert!(wider.contains("(uint32_t)(65541u);"));
    let src = fast
        + &emit("slow_", false)
        + &wider
        + r#"
#include <assert.h>
int main(void) {
    static uint32_t x[65541], y[65541];
    const uint32_t ds[]={0,1,2,3,40,127,1024,32769,65534,65535,65536,65537,UINT32_MAX};
    for (unsigned j=0;j<sizeof(ds)/sizeof(*ds);++j) {
        const uint32_t d=ds[j];
        for (unsigned k=0;k<5;k++) {
            const uint32_t start=(uint32_t[]){0,1,19,65535,65536}[k];
            uint32_t a=42,b=42;
            memset(x,0xCD,sizeof x); memset(y,0xCD,sizeof y);
            uint32_t u=quick_write_mod(d,start,(LaserMutSliceU32){x,65536},&a);
            uint32_t v=slow_write_mod(d,start,(LaserMutSliceU32){y,65536},&b);
            assert(u==v && a==b && memcmp(x,y,sizeof x)==0);
            if(d==0 && start<65536) {
                assert(u==LASER_TRAP_DIVZERO && a==42 && x[start]==7 && x[start+1]==0xcdcdcdcdu);
            } else {
                assert(u==LASER_OK && a==65536);
                for (uint32_t i=0;i<65536;i++) assert(x[i]==(i<start ? 7 : i%d));
            }
        }
        if(d) {
            uint32_t a=0;
            assert(wider_write_mod(d,0,(LaserMutSliceU32){x,65541},&a)==LASER_OK);
            for (uint32_t i=65536;i<65541;i++) assert(x[i]==i%d);
        }
    }
    return 0;
}
"#;
    for sanitize in [false, true] {
        let exe = std::env::temp_dir().join(format!("laser-rem-{}-{sanitize}", std::process::id()));
        compile_c_to_executable(&src, &exe, if sanitize { "-O1" } else { "-O3" }, sanitize)
            .unwrap();
        let result = Command::new(&exe).status().unwrap();
        fs::remove_file(exe).unwrap();
        assert!(result.success());
    }
}

#[test]
fn pilot_counts_utf16_units_in_valid_utf8() {
    use laser_pilot::{ExecOutcome, PilotState, Val};
    let m = module(include_str!("../../../examples/utf16_len.lsrk"));
    for text in [
        "",
        "ASCII",
        "café",
        "é文🎛️",
        "x\u{0308}a\0b",
        "👩🏽‍💻",
        "\u{800}\u{ffff}\u{10000}\u{10ffff}",
    ] {
        let mut data = [Val::Bytes(text.as_bytes().to_vec())];
        let out = PilotState::new(&m, 10000).eval_fn("utf16_len", &mut data);
        assert_eq!(
            out,
            ExecOutcome::Return(Val::Int(text.encode_utf16().count() as i128)),
            "{text}"
        );
    }
}
