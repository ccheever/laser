//! Exercise the real two-language binding outside the compiler process.
use super::*;
use laser_ir::elaborate_source;
use laser_syntax::compact::host_owner;
use laser_verify::verify_module;
use std::{fs, process::Command};

fn bind(source: &str) -> Result<EmittedBundle, String> {
    let (beam, owner) = host_owner(source, "Ring")?;
    let mut m = elaborate_source("rings", &beam);
    assert!(!m.has_errors(), "{:?}", m.diagnostics);
    verify_module(&mut m);
    emit_owner(
        &m,
        &owner,
        EmitOptions {
            symbol_prefix: "test_".into(),
            ..Default::default()
        },
    )
}

const RING: &str = r#"
record Piece:
	value: u32

owner Ring:
	session count: u64=5000
	index: u32=1
	first: Pool[Piece]=pool_new(4096)
	second: Pool[Piece]=pool_new(1024)
	tail: Handle[Piece]=second.insert(Piece(value: 89))
	scratch: Arena[Piece]=arena_new(16384)

	record Reply:
		a: u64
		b: u64
		c: u64
		cursor: u32

	fn issue(n: u64) -> Reply:
		facets no_gc
		count=count+1
		return Reply(a: count, b: n, c: 7, cursor: index)

	fn read(r: Reply) -> u64:
		facets no_gc
		if r.cursor!=index: return 0
		return r.a+r.b+r.c

	fn grow(n: u32) -> u32:
		facets no_gc, fuel
		for i in 0..<n:
			let pushed=scratch.push(Piece(value: i))
			if not pushed: return 0
		return scratch.len

	fn check(divisor: u32) -> u32:
		facets no_gc
		let item=second.get(tail)
		index=index+1
		return item.value/divisor
"#;

#[test]
fn refuses_unrepresentable_owners() {
    assert!(host_owner(RING, "Absent").is_err());
    let u32_counter = "owner Meter:\n  session n: u32=4294967296\n  value: u32=0\n  fn read() -> u32:\n    return n\n";
    assert!(host_owner(u32_counter, "Meter").is_err());
    assert!(host_owner(&u32_counter.replace("4294967296", "4294967295"), "Meter").is_ok());
    assert!(bind(&RING.replace("arena_new(16384)", "arena_new(0)")).is_ok());
    assert!(
        bind(&RING.replace("pool_new(4096)", "pool_new(0)"))
            .err()
            .unwrap()
            .contains("positive pool_new")
    );
    assert!(
        bind(&RING.replace("fn grow(", "fn restart("))
            .err()
            .unwrap()
            .contains("reserved")
    );
    assert!(
        bind(&RING.replace("index: u32=1", "index: u32=1+2"))
            .err()
            .unwrap()
            .contains("literal")
    );
    let exposed = RING.replace("fn check(divisor: u32)", "fn check(p: Piece, divisor: u32)");
    assert!(bind(&exposed).err().unwrap().contains("private messages"));
    let pre = RING.replace(
        "let item=second.get",
        "requires divisor>0\n\t\tlet item=second.get",
    );
    assert!(bind(&pre).err().unwrap().contains("preconditions"));
}

// Count only allocations in the native runtime. Refuse the second heap pool
// to exercise admission failure with exactly one initialized allocation.
const COUNTERS: &str = r#"
#include <stdlib.h>
static int live, attempts, reject;
int allocated(void) { return live; }
int allocation_attempts(void) { return attempts; }
void refuse(int n) { reject = n; attempts = 0; }
static void *test_alloc(size_t n) {
    if (++attempts == reject) return NULL;
    void *p = malloc(n);
    if (p) live++;
    return p;
}
static void test_free(void *p) { if (p) live--; free(p); }
static void *test_realloc(void *p, size_t n) {
    if (++attempts == reject) return NULL;
    if (!p) {
        void *q = malloc(n);
        if (q) live++;
        return q;
    }
    return realloc(p, n);
}
#define realloc(p,n) test_realloc(p,n)
#define malloc(n) test_alloc(n)
#define free(p) test_free(p)
"#;

const DRIVER: &str = r#"
use host::{Error::*, Session};
unsafe extern "C" { fn allocated() -> i32; fn refuse(n: i32); }
fn main() {
    let mut s = Session::new(3).unwrap();
    for n in [1, 2] {
        unsafe { refuse(n) };
        assert_eq!(s.create(0), Err(Refused));
        assert_eq!(s.check(0, 1), Err(Closed));
        assert_eq!(unsafe { allocated() }, 0);
    }
    unsafe { refuse(0) };
    s.create(0).unwrap();
    let a = s.issue(0, 10).unwrap();
    s.create(1).unwrap();
    assert_eq!(s.read(1, &a), Ok(5018));
    let b = s.issue(1, 20).unwrap();
    assert_eq!(s.read(0, &b), Ok(5029));
    assert_eq!(s.grow(1, 1024), Ok(1024));
    assert_eq!(unsafe { allocated() }, 5);
    s.destroy(0).unwrap();
    s.destroy(0).unwrap();
    assert_eq!(unsafe { allocated() }, 3);
    assert_eq!(s.check(1, 0), Err(Trap));
    assert_eq!(s.create(0), Err(Trap));
    assert_eq!(s.read(1, &a), Err(Trap));
    s.restart();
    assert_eq!(unsafe { allocated() }, 0);
    s.create(2).unwrap();
    assert_eq!(s.read(2, &b), Err(WrongSession));
    let c = s.issue(2, 10).unwrap();
    assert_eq!(s.read(2, &c), Ok(5018));
    assert_eq!(s.check(2, 1), Ok(89));
    drop(s);
    assert_eq!(unsafe { allocated() }, 0);
}
"#;

#[test]
fn persistent_heap_and_large_message() {
    let bundle = bind(RING).unwrap();
    let dir = std::env::temp_dir().join(format!("laser-owner-test-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let obj = dir.join("rings.o");
    compile_c_to_object(
        &format!("{COUNTERS}{}", bundle.c_source),
        &obj,
        "-O3",
        false,
    )
    .unwrap();
    let source = dir.join("use_ring.rs");
    let exe = dir.join("use_ring");
    let run = |driver: &str| {
        fs::write(&source, format!("{}\n{driver}", bundle.rust_ffi)).unwrap();
        Command::new("rustc")
            .arg("--edition=2024")
            .arg(&source)
            .arg("-C")
            .arg(format!("link-arg={}", obj.display()))
            .arg("-o")
            .arg(&exe)
            .output()
            .unwrap()
    };
    let built = run(DRIVER);
    assert!(
        built.status.success(),
        "{}",
        String::from_utf8_lossy(&built.stderr)
    );
    assert!(Command::new(&exe).status().unwrap().success());
    let bad = run("fn reveal(x: host::Reply) { let _ = x.raw; } fn main() {}");
    assert!(!bad.status.success() && String::from_utf8_lossy(&bad.stderr).contains("E0616"));
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn rejects_early_or_missing_constructor_return() {
    let (beam, owner) = host_owner(RING, "Ring").unwrap();
    let mut m = elaborate_source("ring", &beam);
    let idx = m
        .functions
        .iter()
        .position(|f| f.name.ends_with("_construct"))
        .unwrap();
    let end = m.functions[idx].body.pop().unwrap();
    assert!(
        emit_owner(&m, &owner, EmitOptions::default())
            .err()
            .unwrap()
            .contains("terminal")
    );
    m.functions[idx].body.insert(0, end.clone());
    m.functions[idx].body.push(end);
    assert!(
        emit_owner(&m, &owner, EmitOptions::default())
            .err()
            .unwrap()
            .contains("early")
    );
}

#[test]
fn stereo_buffers_are_borrowed_for_one_call() {
    let src = include_str!("../../../examples/pcm_history.lsrk");
    let (beam, owner) = host_owner(src, "History").unwrap();
    let mut m = elaborate_source("pcm", &beam);
    assert!(!m.has_errors(), "{:?}", m.diagnostics);
    verify_module(&mut m);
    for guard_loops in [false, true] {
        let bundle = emit_owner(
            &m,
            &owner,
            EmitOptions {
                guard_loops,
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(bundle.guarded_loops, if guard_loops { 2 } else { 0 });
        exercise_stereo(bundle);
    }
}

fn exercise_stereo(bundle: EmittedBundle) {
    assert!(bundle.rust_ffi.contains("arg_samples: &[f32]"));
    assert!(bundle.rust_ffi.contains("arg_output: &mut [f32]"));
    let main = r#"
unsafe extern "C" {fn allocated()->i32; fn allocation_attempts()->i32; fn refuse(n:i32);}
fn main() {
    let mut h=host::Session::new(1).unwrap();
    h.create(0).unwrap();
    assert!(h.prepare(0,129).unwrap());
    assert_eq!(unsafe { allocated() },1);
    unsafe { refuse(1) };
    let data:Vec<_>=(0..(129*4+1)).map(|i| f32::from_bits(0x7fc00000+i)).collect();
    assert_eq!(h.push(0,&data),Ok(258));
    assert_eq!(unsafe { allocation_attempts() },0);
    assert!(!h.prepare(0,8192).unwrap());
    assert_eq!(unsafe { allocation_attempts() },1);
    unsafe { refuse(0) };
    assert_eq!(h.length(0),Ok(129));
    let mut output=[-0.0;7];
    assert_eq!(h.reverse(0,0,&mut output),Ok(3));
    assert_eq!(output.map(f32::to_bits),[data[514],data[515],data[512],data[513],data[510],data[511],-0.0].map(f32::to_bits));
    assert_eq!(h.reverse(0,128,&mut output),Ok(1));
    assert_eq!(h.reverse(0,129,&mut output),Ok(0));
    for i in 0..4000 {
        let end = 2*((i*71)%128);
        assert_eq!(h.push(0,&data[..end]),Ok(end as u32/2));
        assert_eq!(h.reverse(0,0,&mut output),Ok(3));
    }
    assert_eq!(unsafe { allocation_attempts() },0);
    assert_eq!(h.reset(0),Ok(true));
    assert_eq!(h.reverse(0,0,&mut output),Ok(0));
    drop(h);
    assert_eq!(unsafe { allocated() },0);
}
"#;
    run_binding(bundle, "pcm", main);
}

fn run_binding(bundle: EmittedBundle, name: &str, main: &str) {
    let dir = std::env::temp_dir().join(format!("laser-{name}-test-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let obj = dir.join("binding.o");
    compile_c_to_object(
        &format!("{COUNTERS}{}", bundle.c_source),
        &obj,
        "-O3",
        false,
    )
    .unwrap();
    let source = dir.join("main.rs");
    let exe = dir.join("main");
    fs::write(&source, bundle.rust_ffi.as_str().to_owned() + main).unwrap();
    assert!(
        Command::new("rustc")
            .arg("--edition=2024")
            .arg(&source)
            .arg("-C")
            .arg(format!("link-arg={}", obj.display()))
            .arg("-o")
            .arg(&exe)
            .status()
            .unwrap()
            .success()
    );
    assert!(Command::new(exe).status().unwrap().success());
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn owned_directory_rolls_back_a_failed_demotion_and_drains_in_steps() {
    let source = include_str!("../../../examples/directory.lsrk");
    let (beam, owner) = host_owner(source, "Directory").unwrap();
    let mut m = elaborate_source("directory", &beam);
    assert!(!m.has_errors(), "{:?}", m.diagnostics);
    assert!(verify_module(&mut m).certify_ok);
    let bundle = emit_paged_owner(&m, &owner, EmitOptions::default()).unwrap();
    assert!(bundle.checks_emitted > 0);
    assert_eq!(bundle.checks_elided, 0);
    run_binding(
        bundle,
        "directory",
        r#"
use host::{Session,Error};
unsafe extern "C" { fn allocated() -> i32; fn refuse(n: i32); }
fn live()->i32 { unsafe { allocated() } }
fn get(s:&Session,n:u64)->u32 { s.get(0,0,n).unwrap() }
fn main(){
    let mut s=Session::new(1).unwrap();
    assert_eq!(s.get(0,0,0),Err(Error::Closed));
    s.create(0).unwrap();
    assert_eq!(s.get(1,0,0),Err(Error::Bounds));
    assert_eq!(get(&s,0),u32::MAX);
    for n in 0..16384 {assert_eq!(s.put(0,0,n,n as u32),Ok(true));}
    let before=live();
    unsafe { refuse(9) };
    assert_eq!(s.put(0,0,16384,15),Ok(false));
    assert_eq!(live(),before);
    assert_eq!(s.page_stats(0,"links").unwrap().len,0);
    for n in 0..16384 {assert_eq!(get(&s,n),n as u32);}
    assert_eq!(get(&s,16384),u32::MAX);
    unsafe { refuse(0) };
    assert_eq!(s.put(0,0,16384,15),Ok(true));
    assert_eq!(s.first(0),Ok(1));
    assert_eq!(get(&s,16384),15);
    for n in 0..256 {assert_eq!(s.erase(0,0,n),Ok(true));}
    assert_eq!(s.page_stats(0,"links").unwrap().blocks,0);
    for n in 512..768 { assert_eq!(s.erase(0,0,n),Ok(true)); }
    assert_eq!(s.put(0,0,521,42),Ok(true));
    assert_eq!(get(&s,521),42);
    assert_eq!(get(&s,16384),15);
    let mut iter=s.retire();
    assert_eq!(iter.size_hint(),(65,Some(65)));
    iter.next().unwrap();
    assert_eq!(iter.size_hint(),(64,Some(64)));
    drop(iter);
    assert_eq!(live(),0);
}"#,
    );
}

#[test]
fn paged_admission_and_trap_cleanup() {
    let src = "record Row:\n\tx: u32\nowner Table:\n\trows: Arena[Row]=arena_new(0)\n\tfn add() -> bool:\n\t\treturn rows.push(Row(x: 1))\n\tfn read() -> u32:\n\t\tlet v=rows.at(1)\n\t\treturn v.x\n";
    let emit = |src: &str| {
        let (beam, owner) = host_owner(src, "Table").unwrap();
        let mut m = elaborate_source("table", &beam);
        assert!(!m.has_errors(), "{:?}", m.diagnostics);
        verify_module(&mut m);
        emit_paged_owner(&m, &owner, EmitOptions::default())
    };
    assert!(emit(&src.replace("arena_new(0)", "arena_new(8)")).is_err());
    assert!(emit(&src.replace("return rows.push", "rows.clear()\n\t\treturn rows.push")).is_err());
    run_binding(
        emit(src).unwrap(),
        "trap",
        r#"
unsafe extern "C" { fn allocated() -> i32; }
fn main(){
    let mut s=host::Session::new(1).unwrap();
    s.create(0).unwrap();
    assert_eq!(s.add(0),Ok(true));
    assert_eq!(s.read(0),Err(host::Error::Trap));
    assert_eq!(s.add(0),Err(host::Error::Trap));
    assert_eq!(s.retire().count(),1);
    assert_eq!(unsafe{allocated()},0);
}"#,
    );
}

#[test]
fn exported_record_includes_private_field_types_in_both_bindings() {
    // Only Outer occurs in the ABI. Definitions are intentionally outside-in.
    let src = r#"record Outer:
	pair: Pair

record Unused:
	n: u32

record Pair:
	a: Leaf
	b: Leaf

record Leaf:
	value: u64

@export_abi
pub fn echo(x: Outer) -> Outer:
	facets no_gc
	return x
"#;
    let beam = laser_syntax::compact::lower(src).unwrap();
    let mut m = elaborate_source("nested", &beam);
    assert!(!m.has_errors(), "{:?}", m.diagnostics);
    verify_module(&mut m);
    let bundle = emit_module(&m, EmitOptions::default());
    for text in [&bundle.c_header, &bundle.rust_ffi] {
        assert!(!text.contains("Unused"));
    }
    let header = bundle
        .c_header
        .replace("#include \"laser_rt.h\"", LASER_RT_H);
    let obj = std::env::temp_dir().join(format!("laser-nested-{}.o", std::process::id()));
    compile_c_to_object(&header, &obj, "-O3", false).unwrap();
    fs::remove_file(obj).unwrap();
    run_binding(
        bundle,
        "nested",
        r#"
fn main() {
    let pair = Pair { a: Leaf { value: 3 }, b: Leaf { value: u64::MAX } };
    let x = Outer { pair };
    assert_eq!(echo(x), Ok(x));
}
"#,
    );
}

#[test]
fn exact_cache_matches_four_slots_without_allocating() {
    let src = include_str!("../../../examples/fragment_cache.lsrk");
    let beam = laser_syntax::compact::lower(src).unwrap();
    let mut m = elaborate_source("fragment_cache", &beam);
    assert!(!m.has_errors(), "{:?}", m.diagnostics);
    verify_module(&mut m);
    let bundle = emit_module(&m, EmitOptions::default());
    run_binding(
        bundle,
        "fragment-cache",
        r#"
unsafe extern "C" { fn allocation_attempts() -> i32; fn refuse(n: i32); }
const MISS: u64 = 1 << 32;
fn id(e: Answer) -> u64 {
    if e.live { u64::from(e.fragment) } else { MISS }
}
fn main() {
    let mut slots = [Answer::default(); 4];
    let (mut a, mut b) = (AnswerPair::default(), AnswerPair::default());
    let mut seed = 0x88f2b2ea38f2dcc1u64;
    unsafe { refuse(1) };
    for i in 0..20_000u32 {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        let epoch = [0, 1, 2, u64::MAX][seed as usize & 3];
        let space = if seed & 4 == 0 { 0 } else { u32::MAX };
        let solver = (seed >> 3) as u32 & 1;
        let fragment = match i % 5 { 0 => 0, 1 => u32::MAX, _ => i };
        let matches = |e: &Answer| e.live && (e.epoch,e.space,e.solver) == (epoch,space,solver);
        for (pair, two) in [(&a, &slots[..2]), (&b, &slots[2..])] {
            let want = two.iter().position(matches).map_or(MISS, |p| id(two[p]));
            assert_eq!(cache_find(pair, epoch, space, solver), Ok(want));
        }
        if seed % 7 == 0 {
            let all = seed % 49 == 0;
            for (pair, two) in [&mut a, &mut b].into_iter().zip(slots.chunks_mut(2)) {
                let old = cache_take(pair, epoch, all).unwrap();
                for (s, ret) in two.iter_mut().zip([old.first, old.second]) {
                    let want = if all || s.epoch < epoch { std::mem::take(s) } else { Answer::default() };
                    assert_eq!(ret, want);
                }
            }
        } else {
            let item = Answer { epoch, space, solver, fragment, live: true };
            let index = slots.iter().position(matches).unwrap_or(3);
            let old = id(slots[index]);
            slots[..=index].rotate_right(1);
            slots[0] = item;
            assert_eq!(cache_store(&mut a, &mut b, &item), Ok(old));
        }
        assert_eq!([a.first, a.second, b.first, b.second], slots);
    }
    assert_eq!(unsafe { allocation_attempts() }, 0);
}
"#,
    );
}

#[test]
fn intrinsic_cache_rotates_across_holes_and_keeps_missing_distinct_from_zero() {
    let src = include_str!("../../../examples/intrinsic_cache.lsrk");
    let beam = laser_syntax::compact::lower(src).unwrap();
    let mut m = elaborate_source("intrinsic_cache", &beam);
    assert!(!m.has_errors(), "{:?}", m.diagnostics);
    verify_module(&mut m);
    let bundle = emit_module(&m, EmitOptions::default());
    run_binding(
        bundle,
        "intrinsic-cache",
        r#"
unsafe extern "C" { fn allocation_attempts() -> i32; fn refuse(n: i32); }
fn main() {
    unsafe { refuse(1) };
    let mut hot = WidthPair::default();
    let mut tail = hot;
    let absent = Width { x: 17, low: i32::MIN, ..Default::default() };
    let zero = Width { has_x: true, x: 0, low: 42, ..absent };
    assert_eq!(width_store(&mut hot, &mut tail, &absent), Ok(false));
    assert_eq!(width_store(&mut hot, &mut tail, &zero), Ok(false));
    let same = Width { x: -1, ..absent };
    assert_eq!(width_find(&hot, &same).unwrap().low, i32::MIN);
    assert_eq!(width_find(&hot, &zero).unwrap().low, 42);
    assert_eq!(width_store(&mut hot, &mut tail, &same), Ok(true));
    // Mutating any one of the 253 meaningful bits must prevent a hit.
    let full = Width {
        x: i32::MIN, y: i32::MAX, block: -1, epoch: u64::MAX, env: u64::MAX,
        solver: 255, mode: 255, direction: 255, has_x: true, has_y: true, definite: true,
        ignore_preferred: true, ignore_bounds: true, ..absent
    };
    let mut pair = WidthPair::default();
    assert_eq!(width_store(&mut pair, &mut tail, &full), Ok(false));
    let miss = |k| assert!(!width_find(&pair, &k).unwrap().found);
    for bit in 0..64 {
        miss(Width { epoch: full.epoch ^ (1 << bit), ..full });
        miss(Width { env: full.env ^ (1 << bit), ..full });
    }
    for bit in 0..32 {
        miss(Width { x: full.x ^ (1 << bit), ..full });
        miss(Width { y: full.y ^ (1 << bit), ..full });
        miss(Width { block: full.block ^ (1 << bit), ..full });
    }
    for bit in 0..8 {
        miss(Width { solver: full.solver ^ (1 << bit), ..full });
        miss(Width { mode: full.mode ^ (1 << bit), ..full });
        miss(Width { direction: full.direction ^ (1 << bit), ..full });
    }
    // A zero payload isolates each presence bit from its dimension.
    let zeros = Width { x: 0, y: 0, block: 0, ..full };
    let mut check = WidthPair::default();
    assert_eq!(width_store(&mut check, &mut tail, &zeros), Ok(false));
    for absent in [Width { has_x: false, ..zeros }, Width { has_y: false, ..zeros },
                   Width { definite: false, ..zeros }] {
        assert!(!width_find(&check, &absent).unwrap().found);
    }
    miss(Width { ignore_preferred: false, ..full });
    miss(Width { ignore_bounds: false, ..full });
    assert!(width_find(&pair, &Width { low: 2, high: 3, ..full }).unwrap().found);
    let [mut a, mut b, mut c, mut d] = [WidthPair::default(); 4];
    let key = |n: i32| Width {
        definite: true, block: n, epoch: if n == 5 { 1 } else { u64::MAX },
        high: n, ..absent
    };
    for n in 0..8 {
        assert_eq!(width_store_block(&mut a, &mut b, &mut c, &mut d, &key(n)), Ok(false));
    }
    assert_eq!(width_evict(&mut b, u64::MAX), Ok(true));
    let update = Width { high: i32::MAX, ..key(0) };
    assert_eq!(width_store_block(&mut a, &mut b, &mut c, &mut d, &update), Ok(true));
    let held = [a.first,a.second,b.first,b.second,c.first,c.second,d.first,d.second];
    assert_eq!(held.map(|e| e.live.then_some(e.high)),
               [Some(i32::MAX),Some(7),Some(6),None,Some(4),Some(3),Some(2),Some(1)]);
    assert_eq!(unsafe { allocation_attempts() }, 0);
}
"#,
    );
}

#[test]
fn release_fifo_refuses_without_publishing_and_drains_without_allocating() {
    let source = include_str!("../../../examples/release_queue.lsrk");
    let (beam, owner) = host_owner(source, "Pending").unwrap();
    let mut m = elaborate_source("release_queue", &beam);
    assert!(!m.has_errors(), "{:?}", m.diagnostics);
    assert!(verify_module(&mut m).certify_ok);
    let bundle = emit_paged_owner(&m, &owner, EmitOptions::default()).unwrap();
    run_binding(
        bundle,
        "release-fifo",
        r#"
use host::Session;
use std::collections::VecDeque;
unsafe extern "C" { fn allocated() -> i32; fn allocation_attempts() -> i32; fn refuse(n: i32); }
fn main() {
    let mut s = Session::new(2).unwrap();
    for i in 0..2 { s.create(i).unwrap(); }
    assert_eq!(s.append(0, 0, 1), Ok(false));
    for n in 1..=2 {
        unsafe { refuse(n) };
        assert_eq!(s.append(0, 1, 0), Ok(false));
        assert_eq!(s.size(0), Ok(0));
        assert_eq!(unsafe { allocated() }, 0);
    }
    unsafe { refuse(0) };
    // @ref LLP 0039.002#compare-against-a-direct-test — the seeded stream
    // below only appends nonzero tags and rarely repeats a whole packed job.
    for (tag, id) in [(1, u32::MAX), (2, 3), (1, u32::MAX)] {
        assert_eq!(s.append(1, tag, id), Ok(true));
    }
    assert_eq!(s.size(1), Ok(3));
    assert_eq!(s.append(1, 0, 4), Ok(false));
    assert_eq!(s.size(1), Ok(3));
    assert_eq!(s.take(1), Ok(0x1_ffff_ffff));
    assert_eq!(s.append(1, 3, 0), Ok(true));
    for (size, work) in [(3, 0x2_0000_0003), (2, 0x1_ffff_ffff), (1, 0x3_0000_0000), (0, 0)] {
        assert_eq!(s.size(1), Ok(size));
        assert_eq!(s.take(1), Ok(work));
    }
    let mut expected = [VecDeque::new(), VecDeque::new()];
    for n in 0..1024 {
        assert_eq!(s.append(0, u32::MAX, n), Ok(true));
        expected[0].push_back(0xffff_ffff_0000_0000 | u64::from(n));
    }
    let live = unsafe { allocated() };
    for n in 1..=2 {
        unsafe { refuse(n) };
        assert_eq!(s.append(0, 1, 0), Ok(false));
        assert_eq!(s.size(0), Ok(1024));
        assert_eq!(unsafe { allocated() }, live);
    }
    unsafe { refuse(0) };
    let mut seed = 0x2201737f5506b9cau64;
    for _ in 0..120_000 {
        seed ^= seed << 13; seed ^= seed >> 7; seed ^= seed << 17;
        let index = (seed & 1) as u32;
        let q = &mut expected[index as usize];
        if seed % 9 < 5 {
            let tag = ((seed >> 32) as u32).max(1);
            let id = seed as u32;
            assert_eq!(s.append(index, tag, id), Ok(true));
            q.push_back((u64::from(tag)<<32) | u64::from(id));
        } else {
            assert_eq!(s.take(index), Ok(q.pop_front().unwrap_or(0)));
        }
        assert_eq!(s.size(index), Ok(q.len() as u32));
    }
    unsafe { refuse(1) };
    for (i, q) in expected.into_iter().enumerate() {
        for item in q { assert_eq!(s.take(i as u32), Ok(item)); }
        assert_eq!(s.take(i as u32), Ok(0));
        assert_eq!(s.page_stats(i as u32, "tasks").unwrap().blocks, 0);
    }
    assert_eq!(unsafe { allocation_attempts() }, 0);
    assert_eq!(unsafe { allocated() }, 0);
}
"#,
    );
}

#[test]
fn reference_reservations_survive_reacquisition_and_reject_double_release() {
    let src = include_str!("../../../examples/fragment_refs.lsrk");
    let beam = laser_syntax::compact::lower(src).unwrap();
    let mut m = elaborate_source("fragment_refs", &beam);
    assert!(!m.has_errors(), "{:?}", m.diagnostics);
    assert!(verify_module(&mut m).certify_ok);
    run_binding(
        emit_module(&m, EmitOptions::default()),
        "fragment-refs",
        r#"
unsafe extern "C" { fn allocation_attempts() -> i32; fn refuse(n: i32); }
fn main() {
    unsafe { refuse(1) };
    // @ref LLP 0035#single-lookup-and-typed-results — publishing a reservation
    // is a host decision. Dropping a plan or retrying cannot change the object.
    let first = Refs { count: 1, queued: false };
    let last = plan_release(first).unwrap();
    assert!(last.accepted && last.enqueue);
    assert_eq!(plan_release(first), Ok(last));
    let mut held = last.next;
    assert_eq!(held, Refs { count: 1, queued: true });
    assert_eq!(plan_release(held), Ok(Deferral { next: held, accepted: false, enqueue: false }));
    assert_eq!(plan_finish(held, false), Ok(Completion { next: held, accepted: false, remove: false }));
    assert_eq!(try_acquire(&mut held), Ok(true));
    let drained = plan_finish(held, true).unwrap();
    assert!(drained.accepted && !drained.remove);
    assert_eq!(drained.next, first);
    assert!(!plan_finish(drained.next, true).unwrap().accepted);
    let removed = plan_finish(drained.next, false).unwrap();
    assert!(removed.accepted && removed.remove);
    assert_eq!(removed.next, Refs::default());

    // Count holders separately from the queue ticket in the reference model.
    for count in [0, 1, 2, 3, 1 << 31, u32::MAX - 1, u32::MAX] {
        for queued in [false, true] {
            let r = Refs { count, queued };
            let live = u64::from(count);
            let holders = live.saturating_sub(u64::from(queued));
            let mut copy = r;
            let add = live > 0 && live < u64::from(u32::MAX);
            assert_eq!(try_acquire(&mut copy), Ok(add));
            assert_eq!((u64::from(copy.count), copy.queued), (live + u64::from(add), queued));
            if add {
                let retry = plan_release(copy).unwrap();
                assert!(retry.accepted && !retry.enqueue);
                assert_eq!(retry.next, r);
            }
            let plan = plan_release(r).unwrap();
            let ok = holders > 0;
            let send = holders == 1 && !queued;
            assert_eq!((plan.accepted, plan.enqueue), (ok, send));
            assert_eq!(u64::from(plan.next.count), live + u64::from(send) - u64::from(ok));
            assert_eq!(plan.next.queued, queued || send);
            for deferred in [false, true] {
                let done = plan_finish(r, deferred).unwrap();
                let available = if deferred { queued && live > 0 } else { holders > 0 };
                let left = live - u64::from(available);
                assert_eq!((done.accepted, done.remove), (available, available && left == 0));
                assert_eq!(u64::from(done.next.count), left);
                assert_eq!(done.next.queued, queued && !(available && deferred));
            }
        }
    }
    assert_eq!(unsafe { allocation_attempts() }, 0);
}
"#,
    );
}

#[test]
fn break_tokens_preserve_owned_bytes_through_growth_and_recycle_storage() {
    let source = include_str!("../../../examples/break_tokens.lsrk");
    let (beam, owner) = host_owner(source, "BreakTokens").unwrap();
    let mut m = elaborate_source("break_tokens", &beam);
    assert!(!m.has_errors(), "{:?}", m.diagnostics);
    assert!(verify_module(&mut m).certify_ok);
    let bundle = emit_owner(&m, &owner, EmitOptions::default()).unwrap();
    run_binding(
        bundle,
        "break-tokens",
        r#"
use host::Session;
unsafe extern "C" { fn allocated() -> i32; fn allocation_attempts() -> i32; fn refuse(n: i32); }
fn main() {
    let mut s = Session::new(1).unwrap();
    s.create(0).unwrap();
    // Both have digest 3190342125 and the same inline prefix.
    let mut a = [12345u64.to_le_bytes(), 45843u64.to_le_bytes()].concat();
    let b = [12345u64.to_le_bytes(), 19547u64.to_le_bytes()].concat();
    assert_eq!(s.intern(0, &a), Ok(0));
    assert_eq!(s.intern(0, &b), Ok(1));
    assert_eq!(s.intern(0, &a), Ok(0));
    let saved = a.clone();
    a.fill(0);
    let payload = vec![91; 16385];
    unsafe { refuse(2) };
    assert_eq!(s.intern(0, &payload), Ok(u32::MAX));
    assert_eq!(s.count(0), Ok(2));
    let mut out = [42; 17];
    assert_eq!(s.copy_bytes(0, 0, &mut out[..15]), Ok(false));
    assert_eq!(out, [42; 17]);
    assert_eq!(s.copy_bytes(0, 0, &mut out), Ok(true));
    assert_eq!(&out[..16], saved);
    assert_eq!(out[16], 42);
    unsafe { refuse(0) };
    assert_eq!(s.intern(0, &payload), Ok(2));
    for i in 0..512u32 {
        assert_eq!(s.intern(0, &i.to_le_bytes()), Ok(3+i));
    }
    unsafe { refuse(1) };
    for j in 0..512u32 {
        let i = (j * 53) % 512;
        assert_eq!(s.intern(0, &i.to_le_bytes()), Ok(3+i));
        assert_eq!(s.release(0, 3+i), Ok(1));
        assert_eq!(s.release(0, 3+i), Ok(2));
    }
    assert_eq!(s.release(0, 0), Ok(1));
    assert_eq!(s.release(0, 0), Ok(2));
    assert_eq!(s.copy_bytes(0, 1, &mut out), Ok(true));
    assert_eq!(&out[..16], b);
    assert_eq!(s.release(0, 1), Ok(2));
    assert_eq!(s.release(0, 2), Ok(2));
    assert_eq!(s.intern(0, &payload), Ok(515));
    assert_eq!(s.retain(0, 2), Ok(false));
    assert_eq!(s.release(0, 2), Ok(0));
    assert_eq!(s.length(0, 2), Ok(u32::MAX));
    assert_eq!(s.count(0), Ok(1));
    assert_eq!(unsafe { allocation_attempts() }, 0);
    drop(s);
    assert_eq!(unsafe { allocated() }, 0);
}
"#,
    );
}

// @ref LLP 0034.005#nested-arena-values — stress the private representation
// against a host that only receives IDs, copied values and copied edges.
#[test]
fn space_table_keeps_nested_values_private_and_preserves_each_hold() {
    let source = include_str!("../../../examples/space_table.lsrk");
    let (beam, owner) = host_owner(source, "SpaceTable").unwrap();
    let mut m = elaborate_source("space_table", &beam);
    assert!(!m.has_errors(), "{:?}", m.diagnostics);
    assert!(verify_module(&mut m).certify_ok);
    let bundle = emit_owner(&m, &owner, EmitOptions::default()).unwrap();
    let paged = emit_paged_owner(&m, &owner, EmitOptions::default()).unwrap();
    let id = |name: &str| m.records.iter().find(|r| r.name == name).unwrap().id;
    let entry = id("Entry");
    let space = id("Space");
    use laser_ir::{ScalarTy, Ty};
    // Inject invalid IR after elaboration to isolate the host check.
    for ty in [
        Ty::Handle(space),
        Ty::Arena(space),
        Ty::Record(entry),
        Ty::OwnByteBuf,
        Ty::Slice {
            elem: ScalarTy::U64,
            writable: false,
        },
    ] {
        m.records[space.0 as usize].fields[0].ty = ty;
        assert!(emit_paged_owner(&m, &owner, EmitOptions::default()).is_err());
        let error = emit_owner(&m, &owner, EmitOptions::default())
            .err()
            .unwrap();
        assert!(error.contains("unsupported persistent local"), "{error}");
    }
    let main = r#"
use host::Session;
unsafe extern "C" { fn allocated() -> i32; fn allocation_attempts() -> i32; fn refuse(n: i32); }
fn value(i:u32)->[u64;9] {
    [u64::MAX, i as u64, 2, 3, 4, 5, 6, 7, 8]
}
fn main() {
    let mut s=Session::new(1).unwrap();
    s.create(0).unwrap();
    let mut data=[42;9];
    let mut out=[42;2];
    // @ref LLP 0034.010.001#compare-a-helper — keep the first slot
    // alive as IDs wrap the 64-bucket mask. ID 64 precedes ID 0
    // in both lists, so removing 0 must preserve both updated links.
    assert_eq!(s.intern(0,0,&value(0)),Ok(0));
    assert_eq!(s.read(0,0,&mut data),Ok(true));
    for id in 1..64 {
        assert_eq!(s.intern(0,0,&value(id)),Ok(id));
        assert_eq!(s.edges(0,id,2,&mut out),Ok(2));
    }
    assert_eq!(s.intern(0,0,&value(64)),Ok(64));
    assert_eq!(s.edges(0,0,2,&mut out),Ok(2));
    assert_eq!(s.read(0,0,&mut data),Ok(false));
    assert_eq!(s.lookup(0,0,&value(0)),Ok(u32::MAX));
    assert_eq!(s.read(0,64,&mut data),Ok(true));
    assert_eq!(data,value(64));
    assert_eq!(s.lookup(0,0,&value(64)),Ok(64));
    s.restart();
    s.create(0).unwrap();
    data=[42;9];
    out=[42;2];
    assert_eq!(s.intern(0,0,&data[..8]),Ok(u32::MAX));
    assert_eq!(s.count(0),Ok(0));
    unsafe{refuse(1)};
    let mut stopped=false;
    for i in 0..512 {
        let mut input=value(i);
        let id=s.intern(0,0,&input).unwrap();
        if id==u32::MAX {
            assert!(!stopped);
            stopped=true;
            assert_eq!(s.count(0),Ok(i));
            for j in 0..i {assert_eq!(s.lookup(0,0,&value(j)),Ok(j));}
            unsafe{refuse(0)};
            assert_eq!(s.intern(0,0,&input),Ok(i));
        } else {assert_eq!(id,i);}
        input[1]=u64::MAX;
        assert_eq!(s.lookup(0,0,&input),Ok(u32::MAX));
    }
    assert!(stopped);
    unsafe{refuse(1)};
    assert_eq!(s.read(0,0,&mut data[..8]),Ok(false));
    assert_eq!(data,[42;9]);
    assert_eq!(s.edges(0,0,2,&mut out[..1]),Ok(0));
    assert_eq!(s.edges(0,0,3,&mut out),Ok(0));
    assert_eq!(out,[42;2]);
    for k in 0..512 {
        let i=(k*53)%512;
        assert_eq!(s.intern(0,0,&value(i)),Ok(i));
        assert_eq!(s.edges(0,i,1,&mut out),Ok(1));
        for status in [1,1,2] {
            assert_eq!(s.read(0,i,&mut data),Ok(true));
            assert_eq!(data,value(i));
            out=[0,0];
            assert_eq!(s.edges(0,i,2,&mut out),Ok(status));
            assert_eq!(out,[u64::MAX,i as u64]);
        }
        assert_eq!(s.lookup(0,0,&value(i)),Ok(u32::MAX));
        assert_eq!(s.edges(0,i,2,&mut out),Ok(0));
    }
    assert_eq!(s.count(0),Ok(0));
    for i in 0..512 {
        assert_eq!(s.intern(0,0,&value(i)),Ok(512+i));
        assert_eq!(s.read(0,i,&mut data),Ok(false));
    }
    assert_eq!(unsafe{allocation_attempts()},0);
    drop(s);
    assert_eq!(unsafe{allocated()},0);
}
"#;
    run_binding(bundle, "space-table", main);
    run_binding(paged, "paged-space-table", main);
}

// Nested leaves can have padding, and two fields can share a type.
// Both private backings enforce identical numeric layout checks.
#[test]
fn nested_rows_need_an_exact_private_layout() {
    use laser_ir::{OwnershipKind, Ty};
    let source = "record Leaf:
	small: u8
	wide: u64
record Pair:
	first: Leaf
	second: Leaf
record Row:
	pair: Pair
owner Table:
	rows: Arena[Row]=arena_new(0)
	fn count() -> u32:
		facets no_gc
		return rows.len
	fn push(a, b: u64) -> bool:
		facets no_gc
		let first=Leaf(small: as_u8(a), wide: a)
		let second=Leaf(small: as_u8(b), wide: b)
		return rows.push(Row(pair: Pair(first:, second:)))
	fn check(i: u32, a, b: u64) -> bool:
		facets no_gc
		let row=rows.at(i)
		let both=row.pair
		let first=both.first
		let second=both.second
		if first.small!=as_u8(a) or second.small!=as_u8(b): return false
		return first.wide==a and second.wide==b
";
    let (beam, owner) = host_owner(source, "Table").unwrap();
    let mut m = elaborate_source("pads", &beam);
    assert!(!m.has_errors(), "{:?}", m.diagnostics);
    verify_module(&mut m);
    let bundle = emit_owner(&m, &owner, EmitOptions::default()).unwrap();
    let main = r#"
fn main() {
    let mut s = host::Session::new(1).unwrap();
    s.create(0).unwrap();
    for i in 0..512u64 {
        assert!(s.push(0, i, !i).unwrap());
    }
    for i in 0..512u64 {
        assert!(s.check(0, i as u32, i, !i).unwrap());
    }
}"#;
    run_binding(bundle, "private-padding", main);
    let paged = emit_paged_owner(&m, &owner, EmitOptions::default()).unwrap();
    run_binding(paged, "paged-padding", main);
    let index = |name: &str| m.records.iter().position(|r| r.name == name).unwrap();
    let leaf = index("Leaf");
    let row = index("Pair");
    for case in 0..8 {
        let mut bad = m.clone();
        match case {
            0 => bad.records[leaf].align = 0,
            1 => bad.records[leaf].fields[1].offset = 0,
            2 => bad.records[row].size -= 1,
            3 => bad.records[leaf].fields[0].align = 8,
            4 => bad.records[row].fields[1].size = 0,
            5 => bad.records[leaf].ownership = OwnershipKind::AffineRaii,
            6 => bad.records[row].fields[1].ty = Ty::Handle(m.records[leaf].id),
            _ => bad.records[row].fields[0].ty = Ty::Record(laser_ir::RecordId(u32::MAX)),
        }
        assert!(emit_paged_owner(&bad, &owner, EmitOptions::default()).is_err());
        let err = emit_owner(&bad, &owner, EmitOptions::default())
            .err()
            .unwrap();
        assert!(err.contains("unsupported persistent local"), "{case} {err}");
        if case == 1 {
            assert!(err.contains("Leaf.wide"));
        }
        if case == 6 {
            assert!(err.contains("Pair.second"));
        }
    }
}

// @ref LLP 0035#layout-lifetime-graph — a refused reservation must leave
// both the space and any already queued request intact, including its place.
#[test]
fn layout_graph_retries_a_pair_without_releasing_half() {
    let source = include_str!("../../../examples/layout_graph.lsrk");
    let (beam, owner) = host_owner(source, "LayoutGraph").unwrap();
    let mut m = elaborate_source("layout_graph", &beam);
    assert!(!m.has_errors(), "{:?}", m.diagnostics);
    assert!(verify_module(&mut m).certify_ok);
    let bundle = emit_owner(&m, &owner, EmitOptions::default()).unwrap();
    let main = r#"
use host::Session;
unsafe extern "C" { fn allocated() -> i32; fn allocation_attempts() -> i32; fn refuse(n:i32); }

fn trial(direct: bool, one_spare: bool, cancel: bool) {
    unsafe {refuse(0)};
    let mut s=Session::new(1).unwrap();
    s.create(0).unwrap();
    let mut key=[0u64;9];
    key[0]=3;
    assert_eq!(s.exclusion_intern(0,&[7;17]),Ok(0));
    // A missing second edge must not increment the first edge.
    assert_eq!(s.intern(0,5,&key),Ok(u32::MAX));
    assert_eq!(s.count(0),Ok(0));
    assert_eq!(s.token_intern(0,&[4;33]),Ok(0));
    assert_eq!(s.intern(0,5,&key),Ok(0));
    assert_eq!(s.exclusion_release(0,0),Ok(1));
    assert_eq!(s.token_release(0,0),Ok(1));
    assert_eq!(s.append(0,7,0),Ok(false));
    if one_spare {assert_eq!(s.append(0,4,99),Ok(true));}
    if !direct {assert_eq!(s.append(0,1,0),Ok(true));}
    unsafe {refuse(1)};
    let mut n=0u32;
    while s.append(0,4,n).unwrap() {
        n+=1;
        assert!(n<65536);
    }
    if one_spare {assert_eq!(s.advance(0,false,0,1),Ok((4u64<<32)|99));}
    let before=s.pending(0).unwrap();
    assert_eq!(before,n+u32::from(!direct));
    assert_eq!(s.advance(0,false,0,0),Ok(0));
    assert_eq!(s.advance(0,false,0,257),Ok(2));
    // A queued parent makes one cell reusable at commit. With one
    // spare this path must now succeed even if growth is refused.
    let credit=!direct && one_spare;
    for _ in 0..if credit {0}else{2} {
        unsafe {refuse(1)};
        assert_eq!(s.advance(0,direct,0,1),Ok(3));
        assert_eq!(unsafe{allocation_attempts()},1);
        assert_eq!(s.pending(0),Ok(before));
        assert_eq!(s.lookup(0,5,&key),Ok(0));
        assert_eq!(s.exclusion_length(0,0),Ok(17));
        assert_eq!(s.token_length(0,0),Ok(33));
    }
    if !cancel {
        unsafe {refuse(if credit{1}else{0})};
        assert_eq!(s.advance(0,direct,0,1),Ok(1));
        if credit {assert_eq!(unsafe{allocation_attempts()},0);}
        assert_eq!(s.pending(0),Ok(n+2));
        assert_eq!(s.lookup(0,5,&key),Ok(u32::MAX));
        unsafe {refuse(1)};
        for i in 0..n {assert_eq!(s.advance(0,false,0,1),Ok((4u64<<32)|u64::from(i)));}
        assert_eq!(s.advance(0,false,0,1),Ok(1));
        assert_eq!(s.exclusion_length(0,0),Ok(u32::MAX));
        assert_eq!(s.token_length(0,0),Ok(33));
        assert_eq!(s.advance(0,false,0,1),Ok(1));
        assert_eq!(s.token_length(0,0),Ok(u32::MAX));
        assert_eq!(s.advance(0,false,0,1),Ok(0));
        assert_eq!(unsafe{allocation_attempts()},0);
    }
    drop(s);
    assert_eq!(unsafe{allocated()},0);
}
fn boundary() {
    unsafe {refuse(0)};
    let mut s=Session::new(1).unwrap();
    s.create(0).unwrap();
    for i in 0..257u32 {
        assert_eq!(s.token_intern(0,&i.to_le_bytes()),Ok(i));
        assert_eq!(s.append(0,3,i),Ok(true));
    }
    assert_eq!(s.append(0,6,0),Ok(true));
    assert_eq!(s.append(0,5,u32::MAX),Ok(true));
    assert_eq!(s.advance(0,false,0,256),Ok((7u64<<32)|256));
    assert_eq!(s.advance(0,false,0,256),Ok(1));
    assert_eq!(s.pending(0),Ok(2));
    assert_eq!(s.advance(0,false,0,256),Ok(6u64<<32));
    assert_eq!(s.advance(0,false,0,1),Ok((5u64<<32)|u32::MAX as u64));
    assert_eq!(s.advance(0,false,0,256),Ok(0));
}
fn full_after_progress() {
    unsafe {refuse(0)};
    let mut s=Session::new(1).unwrap();
    s.create(0).unwrap();
    let mut key=[0u64;9];
    assert_eq!(s.exclusion_intern(0,&[1]),Ok(0));
    assert_eq!(s.token_intern(0,&[]),Ok(0));
    // Two one-child parents keep the FIFO full. The third needs
    // one additional cell. All three keys collide on purpose.
    for i in 0..3 {
        key[0]=if i==2 {3}else{1};
        key[8]=i;
        assert_eq!(s.intern(0,23,&key),Ok(i as u32));
        assert_eq!(s.append(0,1,i as u32),Ok(true));
    }
    assert_eq!(s.token_release(0,0),Ok(1));
    assert_eq!(s.exclusion_release(0,0),Ok(1));
    unsafe {refuse(1)};
    let mut n=0u32;
    while s.append(0,4,n).unwrap(){n+=1;assert!(n<65536);}
    unsafe {refuse(1)};
    assert_eq!(s.advance(0,false,0,3),Ok((7u64<<32)|2));
    assert_eq!(unsafe{allocation_attempts()},0);
    assert_eq!(s.advance(0,false,0,1),Ok(3));
    assert_eq!(s.lookup(0,23,&key),Ok(2));
    unsafe {refuse(1)};
    assert_eq!(s.append(0,6,0),Ok(false));
    assert_eq!(s.pending(0),Ok(n+3));
    unsafe {refuse(0)};
    assert_eq!(s.advance(0,false,0,3),Ok(1));
    for i in 0..n {
        assert_eq!(s.advance(0,false,0,256),Ok((4u64<<32)|u64::from(i)));
    }
    assert_eq!(s.advance(0,false,0,3),Ok((7u64<<32)|3));
    assert_eq!(s.exclusion_length(0,0),Ok(u32::MAX));
    assert_eq!(s.token_length(0,0),Ok(0));
    assert_eq!(s.advance(0,false,0,1),Ok(1));
    assert_eq!(s.token_length(0,0),Ok(u32::MAX));
    assert_eq!(s.pending(0),Ok(0));
}
// A consumed parent can collapse two runs to one when both cursors
// relocate onto the same slot. Publish both children without growth.
fn collapse() {
    unsafe {refuse(0)};
    let mut s=Session::new(1).unwrap();
    s.create(0).unwrap();
    let mut key=[0u64;9];
    key[0]=3;
    assert_eq!(s.exclusion_intern(0,&[1]),Ok(0));
    assert_eq!(s.token_intern(0,&[]),Ok(0));
    assert_eq!(s.intern(0,23,&key),Ok(0));
    assert_eq!(s.exclusion_release(0,0),Ok(1));
    assert_eq!(s.token_release(0,0),Ok(1));
    for i in 0..31 {assert!(s.append(0,4,i).unwrap());}
    assert!(s.append(0,1,0).unwrap());
    unsafe {refuse(1)};
    for i in 0..31u64 {assert_eq!(s.advance(0,false,0,1),Ok((4u64<<32)|i));}
    assert_eq!(s.advance(0,false,0,1),Ok(1));
    assert_eq!(s.pending(0),Ok(2));
    assert_eq!(s.advance(0,false,0,1),Ok(1));
    assert_eq!(s.exclusion_length(0,0),Ok(u32::MAX));
    assert_eq!(s.token_length(0,0),Ok(0));
    assert_eq!(s.advance(0,false,0,1),Ok(1));
    assert_eq!(s.token_length(0,0),Ok(u32::MAX));
    assert_eq!(s.pending(0),Ok(0));
    assert_eq!(unsafe{allocation_attempts()},0);
}
fn main() {
    collapse();
    full_after_progress();
    boundary();
    for direct in [false,true] {
        for one_spare in [false,true] {
            for cancel in [false,true] {trial(direct,one_spare,cancel);}
        }
    }
}
"#;
    run_binding(bundle, "layout-graph", main);
    let paged = emit_paged_owner(&m, &owner, EmitOptions::default()).unwrap();
    run_binding(paged, "paged-layout-graph", main);
}

// @ref LLP 0035.000#combined-owner — a trap after a store must invalidate
// the session, including projections through another slot. No slice escapes.
#[test]
fn paged_views_are_checked_borrows_and_retire_after_partial_output() {
    let source = r#"record Item:
	bits: u64
owner Table:
	rows: Arena[Item]=arena_new(0)
	fn add(data: Slice[u8]) -> bool:
		facets no_gc
		return rows.push(Item(bits: data.read_u64_le(0)))
	fn read(i: u32, edit outbuf: Slice[u64]) -> u32:
		facets no_gc
		let item=rows.at(i)
		outbuf[0]=item.bits
		outbuf[1]=item.bits
		return rows.len
	fn count() -> u32:
		return rows.len
"#;
    let view = source.replace(
        "return rows.push(Item(bits: data.read_u64_le(0)))",
        "let suffix=data.tail(1)\n\t\treturn rows.push(Item(bits: suffix.read_u64_le(0)))",
    );
    let (beam, owner) = host_owner(&view, "Table").unwrap();
    let m = elaborate_source("subview", &beam);
    assert!(!m.has_errors(), "{:?}", m.diagnostics);
    assert!(emit_paged_owner(&m, &owner, EmitOptions::default()).is_err());
    let (beam, owner) = host_owner(source, "Table").unwrap();
    let mut m = elaborate_source("views", &beam);
    assert!(!m.has_errors(), "{:?}", m.diagnostics);
    verify_module(&mut m);
    let bundle = emit_paged_owner(&m, &owner, EmitOptions::default()).unwrap();
    run_binding(
        bundle,
        "paged-views",
        r#"
use host::{Error, Session};
unsafe extern "C" { fn allocated() -> i32; }
fn main() {
    let mut s = Session::new(2).unwrap();
    s.create(0).unwrap();
    s.create(1).unwrap();
    let mut input = [5;9];
    for i in 0..257u64 {
        input[..8].copy_from_slice(&i.to_le_bytes());
        assert_eq!(s.add(0,&input),Ok(true));
    }
    input.fill(0);
    assert_eq!(s.page_stats(0,"rows").unwrap().blocks,2);
    let mut words=[42;3];
    assert_eq!(s.read(0,256,&mut words),Ok(257));
    assert_eq!(words,[256,256,42]);
    assert_eq!(s.read(0,123,&mut words[..1]),Err(Error::Trap));
    assert_eq!(words,[123,256,42]);
    assert_eq!(s.count(1),Err(Error::Trap));
    s.restart();
    assert_eq!(unsafe{allocated()},0);
    s.create(1).unwrap();
    assert_eq!(s.add(1,&[42;7]),Err(Error::Trap));
    assert_eq!(s.add(1,&[42;8]),Err(Error::Trap));
    drop(s);
    assert_eq!(unsafe{allocated()},0);
}
"#,
    );
}

// @ref LLP 0035#packed-release-ring — check both cursors at every wrap,
// including two runs with a shared neighbor and a relocated final run.
#[test]
fn paged_release_ring_reclaims_a_spike_and_reuses_boundary_slack() {
    let (beam, owner) = host_owner(
        include_str!("../../../examples/layout_graph.lsrk"),
        "LayoutGraph",
    )
    .unwrap();
    let mut m = elaborate_source("layout_graph", &beam);
    assert!(!m.has_errors(), "{:?}", m.diagnostics);
    assert!(verify_module(&mut m).certify_ok);
    let bundle = emit_paged_owner(&m, &owner, EmitOptions::default()).unwrap();
    run_binding(
        bundle,
        "paged-release-ring",
        r#"
use host::Session;
unsafe extern "C" { fn allocated() -> i32; fn allocation_attempts() -> i32; fn refuse(n:i32); }
fn main(){
    let mut s=Session::new(1).unwrap();
    s.create(0).unwrap();
    let mut first=0u32;
    let mut end=0u32;
    for n in [31,32,93,62,248,249,247,992,993,16_385,1,0,16_385,0] {
        while end-first<n {
            assert!(s.append(0,4,end).unwrap());
            end+=1;
        }
        unsafe {refuse(1)};
        while end-first>n {
            assert_eq!(s.advance(0,false,0,256), Ok((4u64<<32)|u64::from(first)));
            first+=1;
        }
        assert_eq!(s.pending(0),Ok(n));
        assert_eq!(unsafe{allocation_attempts()},0);
        if n<=1 {assert_eq!(s.page_stats(0,"cells").unwrap().blocks,1);}
        unsafe {refuse(0)};
    }
    for _ in 0..249 {
        assert!(s.append(0,4,end).unwrap());
        end+=1;
    }
    unsafe {refuse(1)};
    for _ in 0..10_000 {
        assert_eq!(s.advance(0,false,0,1),Ok((4u64<<32)|u64::from(first)));
        first+=1;
        assert!(s.append(0,4,end).unwrap());
        end+=1;
    }
    assert_eq!(unsafe{allocation_attempts()},0);
    assert_eq!(s.retire().count(),2);
    assert_eq!(unsafe{allocated()},0);
}
"#,
    );
}

// A well-typed declaration must not mask a mismatched access or argument
// if an earlier pass rewrites a helper after source elaboration.
#[test]
fn paged_helpers_check_actual_slice_operands() {
    use laser_ir::{IrStmt, PureExpr};
    let src = r#"record Item:
	x: u64
fn copy_one(src: Slice[u8], edit output: Slice[u8]) -> u64:
	output[0]=src[0]
	return src.read_u64_le(0)
owner Table:
	rows: Arena[Item]=arena_new(0)
	fn append(src: Slice[u8], edit output: Slice[u8]) -> bool:
		let x=copy_one(src:, edit output:)
		return rows.push(Item(x:))
	fn first(src: Slice[u8]) -> u32:
		return as_u32(src[0])
"#;
    let (beam, owner) = host_owner(src, "Table").unwrap();
    let mut m = elaborate_source("views", &beam);
    assert!(!m.has_errors(), "{:?}", m.diagnostics);
    verify_module(&mut m);
    let emit = |v: &laser_ir::IrModule| emit_paged_owner(v, &owner, EmitOptions::default());
    let binding = emit(&m).unwrap();
    assert!(binding.rust_ffi.contains("pub fn r#first(&self,"));
    for case in 0..4 {
        let mut bad = m.clone();
        let mut changes = 0;
        for f in &mut bad.functions {
            let Some(src) = f.locals.iter().find(|v| v.name == "src") else {
                continue;
            };
            for stmt in &mut f.body {
                match (case, stmt) {
                    (0, IrStmt::SliceStore { slice, .. }) => *slice = src.id,
                    (1, IrStmt::SliceReadLe { width, .. }) => *width = 1,
                    (2, IrStmt::Call { args, .. }) if args.len() == 2 => {
                        let PureExpr::Local(actual, ..) = &mut args[1].1 else {
                            panic!()
                        };
                        *actual = src.id;
                    }
                    (3, IrStmt::Call { args, .. }) if args.len() == 2 => {
                        // Legal reborrow in isolation, but it overlaps this call's edit.
                        args[0].1 = args[1].1.clone();
                    }
                    _ => continue,
                }
                changes += 1;
            }
        }
        assert_eq!(changes, 1);
        let err = emit(&bad).err().unwrap();
        let name = if case >= 2 { "call_append" } else { "copy_one" };
        assert!(
            err.contains("unsupported function") && err.contains(name),
            "mutation {case}: {err}"
        );
    }
}

// @ref LLP 0035.000#combined-owner — reject escapes and extra authorities
// at the source boundary as well as in post-elaboration rewrites.
#[test]
fn paged_borrows_have_no_storable_or_derived_form() {
    let source = r#"record Item:
	x: u64
fn one(data: Slice[u8]) -> u64:
	return data.read_u64_le(0)
owner Table:
	rows: Arena[Item]=arena_new(0)
	fn append(data: Slice[u8]) -> bool:
		let x=one(data:)
		return rows.push(Item(x:))
"#;
    for (expected, text) in [
        (
            "LSR1001",
            source.replace("x: u64", "x: u64\n\tview: Slice[u8]"),
        ),
        (
            "LSR1002",
            source.replace(
                "owner Table:",
                "fn escape(data: Slice[u8]) -> Slice[u8]:\n\treturn data\nowner Table:",
            ),
        ),
        (
            "call_append in page trial",
            source.replace(
                "let x=one(data:)",
                "let copy=data\n\t\tlet x=one(data: copy)",
            ),
        ),
        (
            "call_append in page trial",
            source.replace("one(data:)", "one(data: data.tail(1))"),
        ),
        ("LSR0107", source.replace("one(data:)", "one(edit data:)")),
        (
            "unsupported slice other in length",
            source.replace(
                "owner Table:",
                "fn length(other: Slice[i64]) -> u32:\n\treturn other.len\nowner Table:",
            ),
        ),
        (
            "nested persistent field",
            source.replace(
                "owner Table:",
                "record Pair:\n\tentry: Item\nowner Table:\n\tfield: Pair=Pair(entry: Item(x: 0))",
            ),
        ),
    ] {
        let (beam, owner) = host_owner(&text, "Table").unwrap();
        let m = elaborate_source("borrow", &beam);
        let e = if m.has_errors() {
            m.diagnostics
                .iter()
                .map(|d| d.code)
                .collect::<Vec<_>>()
                .join(" ")
        } else {
            emit_paged_owner(&m, &owner, EmitOptions::default())
                .err()
                .expect("invalid borrow or field accepted")
        };
        assert!(e.contains(expected), "expected {expected}, got {e}");
    }
}

// @ref LLP 0035#fragment-reference-owner — compare the outstanding holds
// with the subset already promised to the queue, including repeated IDs.
#[test]
fn fragment_queue_reserves_each_claim_until_its_own_step() {
    let (beam, owner) = host_owner(
        include_str!("../../../examples/layout_graph.lsrk"),
        "LayoutGraph",
    )
    .unwrap();
    let mut m = elaborate_source("layout_graph", &beam);
    assert!(!m.has_errors(), "{:?}", m.diagnostics);
    assert!(verify_module(&mut m).certify_ok);
    let main = r#"
use host::Session;
unsafe extern "C" { fn allocated() -> i32; }
fn main(){
    for n in 1..=4u32 {
        let mut s=Session::new(1).unwrap();
        s.create(0).unwrap();
        assert_eq!(s.intern(0,0,&[0;9]),Ok(0));
        assert_eq!(s.retain(0,0),Ok(true));
        assert_eq!(s.fragment_new(0),Ok(0));
        assert_eq!(s.fragment_new(0),Ok(1+(1<<32)));
        for _ in 1..n {assert_eq!(s.fragment_retain(0,0,0),Ok(true));}
        assert_eq!(s.fragment_release(0,1,1),Ok(true));
        assert_eq!(s.fragment_release(0,1,1),Ok(false));
        assert_eq!(s.advance(0,false,0,1),Ok((8<<32)|1));
        for invalid in [vec![0;n as usize+1],vec![1<<32],vec![1],vec![u64::MAX]] {
            assert_eq!(s.fragment_finish(0,1,1,8,0,0,0,0,0,0,&invalid),Ok(0));
            assert_eq!(s.pending(0),Ok(1));
            assert_eq!(s.fragment_count(0,1,1),Ok(1));
        }
        assert_eq!(s.fragment_finish(0,1,1,8,0,0,0,0,0,0,&vec![0;n as usize]),Ok(2));
        assert_eq!(s.fragment_new(0),Ok(2+(1<<32)));
        assert_eq!(s.fragment_retain(0,1,1),Ok(false));
        assert_eq!(s.fragment_release(0,1,1),Ok(false));
        assert_eq!(s.fragment_count(0,2,1),Ok(1));
        assert_eq!(s.advance(0,false,0,256),Ok(1));
        for left in (1..=n).rev() {
            assert_eq!(s.advance(0,false,0,256),Ok(9<<32));
            assert_eq!(s.fragment_release(0,0,0),Ok(false));
            assert_eq!(s.fragment_retain(0,0,0),Ok(true));
            assert_eq!(s.fragment_release(0,0,0),Ok(true));
            assert_eq!(s.fragment_count(0,0,0),Ok(left));
            assert_eq!(s.pending(0),Ok(left));
            assert_eq!(s.fragment_finish(0,0,0,8,0,0,0,0,0,0,&[]),Ok(0));
            assert_eq!(s.fragment_finish(0,0,0,9,0,0,0,0,0,0,&[]),Ok(if left==1{2}else{1}));
        }
        assert_eq!(s.advance(0,false,0,256),Ok(1));
        assert_eq!(s.pending(0),Ok(0));
        assert_eq!(s.fragment_count(0,0,0),Ok(0));
    }
    assert_eq!(unsafe{allocated()},0);
}
"#;
    let bundle = emit_owner(&m, &owner, EmitOptions::default()).unwrap();
    run_binding(bundle, "fragment-claims", main);
    let paged = emit_paged_owner(&m, &owner, EmitOptions::default()).unwrap();
    run_binding(paged, "paged-fragment-claims", main);
}

mod fixed;
mod release;
mod scratch;
mod scalar;
mod construction;
