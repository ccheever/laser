use super::*;
use laser_ir::elaborate_source;
use std::{fs, process::Command};

const SUMS: &str = r#"@export_abi
pub fn total(n, start, step: u32) -> u32:
	facets no_gc, fuel
	var acc=start
	for i in 0..<n:
		acc+=step
	return acc

@export_abi
pub fn slots(k, n, start, d: u32) -> u32:
	facets no_gc, fuel
	var cells: FixedArray[u32, 3]=fixed_new()
	cells[0]=start
	for i in 0..<n:
		cells[k]+=i%d
	return cells.at(0)

@export_abi
pub fn sum_bytes(src: Slice[u8], n, start: u32) -> u32:
	facets no_gc, fuel
	var acc=start
	for i in 0..<n:
		acc+=as_u32(src[i])
	return acc

@export_abi
pub fn positions(n, start: u32) -> u32:
	facets no_gc, fuel
	var acc=start
	for i in 0..<n:
		acc+=i
	return acc
"#;

fn render(src: &str, opts: EmitOptions) -> EmittedBundle {
    let m = elaborate_source("sums", &laser_syntax::compact::lower(src).unwrap());
    assert!(!m.has_errors(), "{:?}", m.diagnostics);
    // Every residual check remains in the IR for this differential test.
    emit_module(&m, opts)
}
fn enabled() -> EmitOptions {
    EmitOptions {
        guard_sums: true,
        ..Default::default()
    }
}

#[test]
fn sum_guards_only_cover_single_private_updates() {
    let a = render(SUMS, EmitOptions::default());
    let b = render(SUMS, enabled());
    assert_eq!(a.guarded_sums, 0);
    assert_eq!(b.guarded_sums, 4);
    let big = SUMS.replace(
        "acc+=step",
        &format!("let t={}step\n\t\tacc+=step", "step+".repeat(24)),
    );
    assert_eq!(render(&big, enabled()).guarded_sums, 3);
    assert_eq!(b.guarded_checks, 4);
    assert_eq!(a.checks_emitted, b.checks_emitted);
    assert_eq!(a.checks_elided, b.checks_elided);
    for forced in [false, true] {
        let opts = EmitOptions {
            force_all_checks: forced,
            audit_deleted_checks: !forced,
            ..enabled()
        };
        let m = render(SUMS, opts.clone());
        assert_eq!(m.guarded_sums, 0);
        assert_eq!(
            m.c_source,
            render(
                SUMS,
                EmitOptions {
                    guard_sums: false,
                    ..opts
                }
            )
            .c_source
        );
    }
    for (from, to) in [
        ("cells[k]+=i%d", "cells[i]+=i%d"),
        ("cells[k]+=i%d", "cells[k]=cells.at(d)+i%d"),
        ("cells[k]+=i%d", "cells[k]=cells.at(k)+cells.at(0)"),
        ("acc+=step", "acc+=acc"),
        ("acc+=step", "acc+=step\n\t\tacc+=1"),
        ("acc+=step", "if i>0: acc+=step"),
        ("acc+=step", "acc+=step*step"),
        ("acc+=step", "acc=acc+%step"),
        ("acc+=step", "acc-=step"),
        ("acc+=step", "acc+=step%i"),
    ] {
        let src = SUMS.replace(from, to);
        assert_eq!(render(&src, enabled()).guarded_sums, 3, "{to}");
    }
}

#[test]
fn sum_guards_keep_overflow_bounds_and_division_in_order() {
    let emit = |name: &str, forced| {
        render(
            SUMS,
            EmitOptions {
                symbol_prefix: name.into(),
                force_all_checks: forced,
                ..enabled()
            },
        )
        .c_source
    };
    let mut quick = emit("quick_", false);
    // Record which path the compiled guard selects. Do not change its condition.
    let mut traced = String::new();
    let mut guard = false;
    for line in quick.lines() {
        traced.push_str(line);
        traced.push('\n');
        if line.contains("Runtime loop guards.") {
            guard = true;
        }
        if guard && line.trim_end().ends_with(") {") {
            traced.push_str("fast_entries++;\n");
            guard = false;
        }
    }
    quick = String::from("static unsigned fast_entries;\n") + &traced;
    let src = quick
        + &emit("checked_", true)
        + r#"
#include <assert.h>
static void slots(uint32_t k,uint32_t n,uint32_t start,uint32_t d,int fast){
    fast_entries=0;
    uint32_t p=77,q=77;
    uint32_t a=quick_slots(k,n,start,d,&p),b=checked_slots(k,n,start,d,&q);
    assert(a==b && p==q);
    if(fast>=0) assert(fast_entries==(unsigned)fast);
}
int main(void){
    uint32_t p=77,q=77;
    slots(0,100000,0,7,1);
    slots(0,100000,UINT32_MAX-600000,7,1);
    slots(0,100000,UINT32_MAX-599999,7,0);
    slots(0,0,0,0,0);
    slots(UINT32_MAX,0,9,0,0);
    slots(0,3,UINT32_MAX-3,9,1);
    slots(0,3,UINT32_MAX-2,9,0);
    assert(quick_slots(4,2,1,0,&p)==LASER_TRAP_BOUNDS);
    assert(quick_slots(0,2,1,0,&p)==LASER_TRAP_DIVZERO);
    assert(quick_total(UINT32_MAX,UINT32_MAX,UINT32_MAX,&p)==LASER_TRAP_OVERFLOW);
    assert(quick_positions(UINT32_MAX,UINT32_MAX,&p)==LASER_TRAP_OVERFLOW);
    assert(p==77);
    uint8_t bytes[64];
    for(int i=0;i<64;i++) bytes[i]=255;
    assert(quick_sum_bytes((LaserSliceU8){bytes,3},4,UINT32_MAX-765,&p)==LASER_TRAP_BOUNDS);
    assert(quick_sum_bytes((LaserSliceU8){bytes,3},4,UINT32_MAX-764,&p)==LASER_TRAP_OVERFLOW);
    assert(p==77);
    uint32_t seed=73502;
    for(unsigned t=0;t<25000;t++){
        seed=1664525u*seed+1013904223u;
        uint32_t n=(seed>>9)%75, k=seed%5, d=(seed>>18)%43;
        uint32_t step=(seed>>5)%1000;
        uint32_t start=UINT32_MAX-(t%2?step*n:n*(n-1)/2)+(t%3)-1;
        slots(k,n,start,d,-1);
        uint32_t a=quick_total(n,start,step,&p), b=checked_total(n,start,step,&q);
        assert(a==b && p==q);
        a=quick_positions(n,start,&p); b=checked_positions(n,start,&q);
        assert(a==b && p==q);
        LaserSliceU8 src={bytes,(seed>>1)%65};
        a=quick_sum_bytes(src,n,start,&p); b=checked_sum_bytes(src,n,start,&q);
        assert(a==b && p==q);
    }
    return 0;
}
"#;
    for sanitize in [false, true] {
        let exe =
            std::env::temp_dir().join(format!("laser-guard-sum-{}-{sanitize}", std::process::id()));
        compile_c_to_executable(&src, &exe, if sanitize { "-O1" } else { "-O3" }, sanitize)
            .unwrap();
        let result = Command::new(&exe).status().unwrap();
        fs::remove_file(exe).unwrap();
        assert!(result.success());
    }
}
