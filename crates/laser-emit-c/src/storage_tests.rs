//! @ref LLP 0015.001#3-deferred-non-trapping-pool-api-moved-to-phase-3 — handle checks stay dynamic.
use super::*;
use laser_ir::{RecordId, elaborate_source};
use laser_pilot::{ExecOutcome, PilotState, Val};
use std::{fs, process::Command};

mod line_hash;

fn executable(src: &str, name: &str, sanitized: bool) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!(
        "laser_storage_{}_{}_{}",
        std::process::id(),
        name,
        sanitized
    ));
    compile_c_to_executable(src, &path, if sanitized { "-O0" } else { "-O3" }, sanitized).unwrap();
    path
}

// @ref LLP 0034.007#mixed-integer-widths — assert the actual answer as
// well as agreement. A common truncation in all three arms would pass parity.
#[test]
fn literal_order_keeps_the_high_bit() {
    let source = r#"@export_abi
pub fn left(x: u64) -> bool:
	facets no_gc
	return (0|x)==0

@export_abi
pub fn right(x: u64) -> bool:
	facets no_gc
	return (x|0)==0

@export_abi
pub fn low(x: u64) -> bool:
	facets no_gc
	return (0|as_u32(x))==0

@export_abi
pub fn signed(x: i64) -> bool:
	facets no_gc
	return -9223372036854775808<x
"#;
    let mut m = elaborate_source("width", &laser_syntax::compact::lower(source).unwrap());
    assert!(!m.has_errors(), "{:?}", m.diagnostics);
    let mut pilot = PilotState::new(&m, 5000);
    for n in [0, 1, 1 << 32, 1 << 63, u64::MAX] {
        for (name, expected) in [("left", n == 0), ("right", n == 0), ("low", n as u32 == 0)] {
            let r = pilot.eval_fn(name, &mut [Val::Int(n.into())]);
            assert!(
                matches!(r, ExecOutcome::Return(Val::Bool(x)) if x == expected),
                "{name}({n}) = {r:?}"
            );
        }
    }
    for n in [i64::MIN, -1, 0, i64::MAX] {
        let r = pilot.eval_fn("signed", &mut [Val::Int(n.into())]);
        assert!(matches!(r, ExecOutcome::Return(Val::Bool(x)) if x == (n > i64::MIN)));
    }
    let driver = r#"
int main(void) {
    uint64_t ns[] = {0, 1, UINT64_C(1)<<32, UINT64_C(1)<<63, UINT64_MAX};
    int64_t signed_values[] = {INT64_MIN, -1, 0, INT64_MAX};
    bool r;
    for (size_t i=0; i<5; ++i) {
        uint64_t n=ns[i];
        if (laser_left(n,&r) || r!=(n==0)) return 1;
        if (laser_right(n,&r) || r!=(n==0)) return 2;
        if (laser_low(n,&r) || r!=((uint32_t)n==0)) return 3;
    }
    for (size_t i=0; i<4; ++i) {
        if (laser_signed(signed_values[i],&r) || r!=(i!=0)) return 4;
    }
    return 0;
}"#;
    run_key_driver(&mut m, driver, "width");
}

// @ref LLP 0035#constraint-space-keys — Exact3 b08a67701b07 Rust hashes.
// Modes in rows two and three share a hash, but must keep distinct words.
#[test]
fn constraint_keys_preserve_canonical_words_and_hashes() {
    let src = include_str!("../../../examples/space_key.lsrk");
    let mut m = elaborate_source("space_key", &laser_syntax::compact::lower(src).unwrap());
    assert!(!m.has_errors(), "{:?}", m.diagnostics);
    let record = |id, words: &[u64]| {
        Val::Record(
            RecordId(id),
            words.iter().map(|&n| Val::Int(n.into())).collect(),
        )
    };
    let mut driver = String::from("\nint main(void) {\n");
    for (flags, available, env, hash) in [
        (0, 0, 0, 889144089994370920u64),
        (1 << 24, 0, 0, 12341709306177113913),
        (1 << 21, 0, 0, 12341709306177113913),
        (0x1c0eab, 0, 0, 17975176523733212913),
        (
            0xc28,
            0xffffffff80000000,
            0xfffffffeff80,
            11645575794385930946,
        ),
    ] {
        let canonical = [flags, 0, available, 0, 0, 0, 0, 0, env];
        for clear in [false, true] {
            if clear && flags != 0 {
                continue;
            }
            let mut input = canonical;
            let mut deps = [1, 0, 1, 0, 1, 0, 0];
            if clear {
                // Both percent bases, both sizes and the origin disappear.
                input = [0x40c28, 0, 17 | (9 << 32), 0, 34 | (5 << 32), 0, 7, 0, 0];
                deps = [1, 0, 0, 0, 0, 0, 3];
            }
            let mut args = [record(0, &input), record(1, &deps)];
            let expected = Val::Record(
                RecordId(2),
                vec![record(0, &canonical), Val::Int(hash.into())],
            );
            let r = PilotState::new(&m, 5000).eval_fn("space_key", &mut args);
            assert!(
                matches!(&r, ExecOutcome::Return(v) if *v == expected),
                "{r:?}"
            );
            let list = |words: &[u64]| {
                words
                    .iter()
                    .map(|n| format!("UINT64_C({n}),"))
                    .collect::<String>()
            };
            driver.push_str(&format!(
                "{{ Space s={{{}}}, want={{{}}}, result; Needs d={{{}}}; Key k;\n\
                if (laser_space_key(&s,&d,&k) || k.hash!=UINT64_C({hash}) ||\n\
                    memcmp(&k.value,&want,sizeof want) || laser_normalize(&s,&d,&result) ||\n\
                    memcmp(&result,&want,sizeof want)) return 1; }}\n",
                list(&input),
                list(&canonical),
                list(&deps),
            ));
        }
    }
    driver.push_str("return 0; }\n");
    run_key_driver(&mut m, &driver, "keys");
}

fn run_key_driver(m: &mut laser_ir::IrModule, driver: &str, name: &str) {
    laser_verify::verify_module(m);
    for forced in [false, true] {
        let code = emit_module(
            m,
            EmitOptions {
                force_all_checks: forced,
                ..Default::default()
            },
        )
        .c_source;
        let exe = executable(&(code + driver), name, forced);
        let status = Command::new(&exe).status().unwrap();
        fs::remove_file(exe).unwrap();
        assert!(status.success(), "{status}");
    }
}

#[test]
fn pilot_retires_a_slot_at_generation_limit() {
    let beam = r#"record Row { height: u32 }
pub fn retire(inout rows: Pool[Row], in last: Handle[Row], in first: Handle[Row]) -> bool {
  let released = rows.remove(last)
  let new = rows.insert(Row(height: 77))
  return released && (!rows.is_live(first)) && (!rows.is_live(new)) && (rows.len == 0)
}"#;
    let module = elaborate_source("retire", beam);
    assert!(!module.has_errors(), "{:?}", module.diagnostics);
    let mut args = [
        Val::Pool {
            slots: vec![Some(Val::Record(RecordId(0), vec![Val::Int(42)]))],
            gens: vec![u32::MAX],
            free_stack: vec![],
            len: 1,
        },
        Val::Handle {
            idx: 0,
            generation: u32::MAX,
        },
        Val::Handle {
            idx: 0,
            generation: 1,
        },
    ];
    let result = PilotState::new(&module, 1000).eval_fn("retire", &mut args);
    assert!(
        matches!(result, ExecOutcome::Return(Val::Bool(true))),
        "{result:?}"
    );
}

#[test]
fn native_retires_only_the_exhausted_slot() {
    // Seed the last two generations to exercise exhaustion without billions of removals.
    let driver = r#"
int main(void) {
    LaserPool p;
    uint32_t v = 12;
    LaserHandle a, b, c, next;
    if (!laser_pool_init(&p, (LaserLayoutDesc){4,4,NULL}, 2)) return 1;
    if (!laser_pool_insert(&p, &v, &a) || !laser_pool_insert(&p, &v, &b)) return 2;
    LaserHandle first = a;
    uint32_t *gens = (uint32_t *)(laser_pool_base(&p) + p.off_gens);
    gens[a.idx] = a.gen = UINT32_MAX - 1;
    if (!laser_pool_remove(&p, a) || !laser_pool_insert(&p, &v, &c)) return 3;
    if (c.idx != a.idx || c.gen != UINT32_MAX || laser_pool_get_mut(&p, a)) return 4;
    if (!laser_pool_remove(&p, c) || laser_pool_remove(&p, c)) return 5;
    if (laser_pool_insert(&p, &v, &next) || laser_pool_get_mut(&p, first)) return 6;
    if (p.len != 1 || !laser_pool_get_mut(&p, b)) return 7;
    if (!laser_pool_remove(&p, b) || !laser_pool_insert(&p, &v, &next)) return 8;
    if (next.idx != b.idx || laser_pool_get_mut(&p, b)) return 9;
    laser_pool_drop(&p);
    return 0;
}"#;
    for sanitized in [false, true] {
        let exe = executable(&format!("{LASER_RT_H}\n{driver}"), "retire", sanitized);
        let status = Command::new(&exe).status().unwrap();
        let _ = fs::remove_file(exe);
        assert!(status.success(), "{status}");
    }
}

type Event = [u32; 4];

fn events(cap: u32, first: u32) -> Vec<Event> {
    let issue = [1, 0, 0, 0];
    let reset = [3, 0, 0, 0];
    let remove = [4, 0, 0, 0];
    let second = first.saturating_add(1);
    let mut v = vec![
        issue,
        [5, 700, 0, 0],
        [2, first, 0, 66],
        [2, first, 0, 67],
        issue,
        remove,
        remove,
        [5, 80, 0, 0],
        [2, first, 1, 900],
        issue,
        [2, first, 2, 88],
        reset,
        issue,
        [2, first, 0, 200],
        [2, second, 0, 71],
        [2, second, u32::MAX, 300],
        [99, 0, 0, 0],
    ];
    // Force a full arena, fail one more request, then accept the previous ticket.
    if first != u32::MAX {
        v.push(reset);
        let third = second.saturating_add(1);
        v.extend(std::iter::repeat_n(issue, (cap + 1) as usize));
        v.push([2, third, 0, 19]);
        v.push([2, third, cap.saturating_sub(1), u32::MAX]);
    }
    let mut seed = 0x5130_7ea1u32;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        seed
    };
    let mut epoch = first.saturating_add(2);
    for _ in 0..4096 {
        v.push(match next() % 16 {
            0 => {
                epoch = epoch.saturating_add(1);
                reset
            }
            1 => remove,
            2 | 3 => [5, next(), 0, 0],
            4..=9 => issue,
            10 => [2, epoch - 1, 0, next()],
            _ => [2, epoch, next() % 6, next()],
        });
    }
    v
}

// Independent model. Never recycle a row identity. The last request in a
// frame is the only possible current request for the single editable row.
fn oracle(ops: &[Event], cap: u32, mut epoch: u32) -> (Vec<u32>, [u32; 4]) {
    let mut id = 1u64;
    let mut current = Some(32);
    let mut jobs: Vec<(u64, bool)> = vec![];
    let mut log = vec![];
    for &[op, a, b, c] in ops {
        let status = match op {
            1 if current.is_none() => 3,
            1 if jobs.len() == cap as usize => 5,
            1 => {
                jobs.push((id, false));
                1
            }
            2 if a != epoch => 2,
            2 if b as usize >= jobs.len() => 6,
            2 if jobs[b as usize].1 => 4,
            2 if current.is_none() || jobs[b as usize].0 != id => 3,
            2 if b as usize + 1 != jobs.len() => 7,
            2 => {
                jobs[b as usize].1 = true;
                current = Some(c);
                1
            }
            3 if epoch == u32::MAX => 8,
            3 => {
                jobs.clear();
                epoch += 1;
                1
            }
            4 if current.take().is_some() => 1,
            4 => 3,
            5 if current.is_some() => 5,
            5 => {
                id += 1;
                current = Some(a);
                1
            }
            _ => 9,
        };
        log.extend([status, epoch, jobs.len() as u32, current.unwrap_or(0)]);
    }
    let bottom = current
        .unwrap_or(0)
        .saturating_add(17)
        .clamp(40, i32::MAX as u32);
    (log, [0, 0, 320, bottom])
}

const COUNT_ALLOCATIONS: &str = r#"
#include <stdlib.h>
#include <stdio.h>
static int attempts, grows, releases, fail;
static void *count_alloc(size_t n) { ++attempts; return fail ? NULL : malloc(n); }
static void *count_grow(void *p, size_t n) { ++grows; return realloc(p,n); }
static void count_release(void *p) { if (p) ++releases; free(p); }
#define malloc count_alloc
#define realloc count_grow
#define free count_release
"#;

const DRIVER: &str = r#"
#undef malloc
#undef realloc
#undef free
int main(void) {
    uint32_t words, cap, first, out;
    if (scanf("%u %u %u", &words, &cap, &first)!=3 || words>20000) return 1;
    uint32_t ops[20000], trace[20000];
    int32_t rect[4] = {0};
    for (unsigned i=0; i<words; ++i) if (scanf("%u", &ops[i])!=1) return 2;
    LaserSliceU32 src={ops,words};
    LaserMutSliceU32 log={trace,words};
    LaserMutSliceI32 screen={rect,4};
    int heap = cap*sizeof(Pending) > sizeof(((LaserArena*)0)->inline_buf);
    if (heap) {
        fail=1;
        for (unsigned i=0;i<words;i++) trace[i]=777;
        if (laser_replay(src,cap,first,log,screen,&out) || out || attempts!=1 || grows || releases) return 3;
        for (unsigned i=0;i<words;i++) if (trace[i]!=777) return 4;
        for (unsigned i=0;i<4;i++) if (rect[i]) return 5;
    }
    attempts=0;
    fail=!heap;
    if (laser_replay(src,cap,first,log,screen,&out) || out!=1) return 6;
    if (attempts!=heap || grows || releases!=heap) return 7;
    if (fwrite(trace, sizeof(uint32_t), words, stdout)!=words) return 8;
    return fwrite(rect,sizeof(int32_t),4,stdout)!=4;
}
"#;

#[test]
fn scroll_storage_matches_oracle() {
    use std::fmt::Write;
    let k = include_str!("../../../examples/scroll_store.lsrk");
    let beam = laser_syntax::compact::lower(k).unwrap();
    let mut module = elaborate_source("scroll_store", &beam);
    assert!(!module.has_errors(), "{:?}", module.diagnostics);
    let report = laser_verify::verify_module(&mut module);
    assert!(report.repair_queue.is_empty(), "{:?}", report.repair_queue);
    let binaries = [false, true].map(|sanitized| {
        let opts = EmitOptions {
            force_all_checks: sanitized,
            ..EmitOptions::default()
        };
        let src = emit_module(&module, opts).c_source;
        executable(
            &format!("{COUNT_ALLOCATIONS}\n{src}\n{DRIVER}"),
            "scroll",
            sanitized,
        )
    });
    for (cap, first) in [
        (0, 1),
        (1, 1),
        (2, 1),
        (32, 1),
        (85, 1),
        (86, 1),
        (256, 1),
        (32, u32::MAX - 1),
        (32, u32::MAX),
    ] {
        let ops = events(cap, first);
        let (mut expected, rect) = oracle(&ops, cap, first);
        let words = ops.len() * 4;
        let mut args = [
            Val::Slice(ops.iter().flatten().map(|&x| Val::Int(x.into())).collect()),
            Val::Int(cap.into()),
            Val::Int(first.into()),
            Val::Slice(vec![Val::Int(0); words]),
            Val::Slice(vec![Val::Int(0); 4]),
        ];
        let result = PilotState::new(&module, 100_000_000).eval_fn("replay", &mut args);
        assert!(
            matches!(result, ExecOutcome::Return(Val::Int(1))),
            "{result:?}"
        );
        expected.extend(rect);
        let mut actual = vec![];
        for a in &args[3..] {
            let Val::Slice(v) = a else { panic!() };
            for word in v {
                let Val::Int(n) = word else { panic!() };
                actual.push(u32::try_from(*n).unwrap());
            }
        }
        assert_eq!(actual.len(), expected.len());
        for (i, (&a, &b)) in actual.iter().zip(&expected).enumerate() {
            assert_eq!(
                a,
                b,
                "Pilot capacity {cap} epoch {first} event {} word {}",
                i / 4,
                i % 4
            );
        }
        let mut input = format!("{words} {cap} {first}");
        for word in ops.iter().flatten() {
            write!(input, " {word}").unwrap();
        }
        let file = binaries[0].with_extension("events");
        fs::write(&file, input).unwrap();
        for exe in &binaries {
            let run = Command::new(exe)
                .stdin(fs::File::open(&file).unwrap())
                .output()
                .unwrap();
            assert!(
                run.status.success(),
                "{} {}: {}",
                exe.display(),
                run.status,
                String::from_utf8_lossy(&run.stderr)
            );
            assert_eq!(run.stdout.len(), expected.len() * 4);
            for (i, (word, &want)) in run.stdout.chunks_exact(4).zip(&expected).enumerate() {
                assert_eq!(
                    u32::from_ne_bytes(word.try_into().unwrap()),
                    want,
                    "native capacity {cap} epoch {first} event {} word {}",
                    i / 4,
                    i % 4
                );
            }
        }
        fs::remove_file(file).unwrap();
        println!(
            "capacity={cap} first={first} events={} trace and final rectangle match all arms",
            ops.len()
        );
    }
    for exe in binaries {
        fs::remove_file(exe).unwrap();
    }
}

#[test]
fn dropping_the_epoch_guard_overwrites_the_new_frame() {
    let k = include_str!("../../../examples/scroll_store.lsrk");
    let mutant = k.replace("if frame!=epoch: return 2", "");
    assert_ne!(k, mutant);
    let replay = |src| {
        let beam = laser_syntax::compact::lower(src).unwrap();
        let m = elaborate_source("frame", &beam);
        assert!(!m.has_errors(), "{:?}", m.diagnostics);
        let ops = [[1, 0, 0, 0], [3, 0, 0, 0], [1, 0, 0, 0], [2, 1, 0, 999]];
        let mut args = [
            Val::Slice(ops.into_iter().flatten().map(Val::Int).collect()),
            Val::Int(1),
            Val::Int(1),
            Val::Slice(vec![Val::Int(0); 16]),
            Val::Slice(vec![Val::Int(0); 4]),
        ];
        assert_eq!(
            PilotState::new(&m, 10_000).eval_fn("replay", &mut args),
            ExecOutcome::Return(Val::Int(1))
        );
        let Val::Slice(ref trace) = args[3] else {
            panic!()
        };
        trace[12..].to_vec()
    };
    assert_eq!(replay(k), [2, 2, 1, 32].map(Val::Int));
    assert_eq!(replay(&mutant), [1, 2, 1, 999].map(Val::Int));
}

// Model logical identity with the event that created it. No recycled indices,
// counters, handles, or job array in this oracle.
fn owner_trace(ops: &[Event]) -> Vec<u32> {
    struct Store {
        opened: usize,
        frame: usize,
        row: usize,
        height: u32,
        issued: u32,
        latest: usize,
    }
    let new = |id, height| Store {
        opened: id,
        frame: id,
        row: id,
        height,
        issued: 0,
        latest: 0,
    };
    let mut delivered = std::collections::BTreeSet::new();
    let mut stores = [new(1, 32), new(2, 91)];
    let mut mail = [None; 2];
    let mut out = vec![];
    for (i, &[op, side, box_id, value]) in ops.iter().enumerate() {
        let id = i + 3;
        let s = &mut stores[side as usize];
        let msg = &mut mail[box_id as usize];
        let status = match op {
            1 => {
                *msg = if s.issued < 2 {
                    s.issued += 1;
                    s.latest = id;
                    Some((s.opened, s.frame, s.row, id))
                } else {
                    None
                };
                1
            }
            2 => match *msg {
                None => 5,
                Some((owner, _, _, _)) if owner != s.opened => 10,
                Some((_, frame, _, _)) if frame != s.frame => 2,
                Some((_, _, row, _)) if row != s.row => 3,
                Some((_, _, _, request)) if delivered.contains(&request) => 4,
                Some((_, _, _, request)) if request != s.latest => 7,
                Some((_, _, _, request)) => {
                    delivered.insert(request);
                    s.height = value;
                    1
                }
            },
            3 => {
                s.frame = id;
                s.issued = 0;
                1
            }
            4 => {
                s.row = id;
                s.height = value;
                1
            }
            5 => {
                *s = new(id, value);
                1
            }
            _ => unreachable!(),
        };
        out.extend([status, stores[0].height, stores[1].height, op]);
    }
    out
}

#[test]
fn two_owners_match_event_identity_without_heap_allocation() {
    use std::fmt::Write;
    let k = include_str!("../../../examples/scroll_owner.lsrk");
    let beam = laser_syntax::compact::lower(k).unwrap();
    let mut module = elaborate_source("scroll_owner", &beam);
    assert!(!module.has_errors(), "{:?}", module.diagnostics);
    let report = laser_verify::verify_module(&mut module);
    assert!(report.repair_queue.is_empty(), "{:?}", report.repair_queue);

    // Force both stores to issue at the same slot, then stale delivery after
    // reopening, a duplicate, a superseded reply, a reset and row replacement.
    let mut ops = vec![
        [1, 0, 0, 0],
        [1, 1, 1, 0],
        [2, 1, 0, 999],
        [2, 1, 1, 60],
        [2, 1, 1, 777],
        [5, 0, 0, 32],
        [1, 0, 1, 0],
        [2, 0, 0, 999],
        [1, 0, 0, 0],
        [2, 0, 1, 999],
        [3, 0, 0, 0],
        [1, 0, 1, 0],
        [2, 0, 0, 999],
        [4, 0, 0, 43],
        [2, 0, 1, 999],
        [1, 0, 1, 0],
        [1, 0, 0, 0],
        [2, 0, 0, 999],
        [2, 0, 1, 42],
    ];
    let mut seed = 0x72aa_1931u32;
    for _ in 0..4096 {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        let op = match seed % 16 {
            0 => 5,
            1 => 4,
            2 => 3,
            3..=7 => 1,
            _ => 2,
        };
        ops.push([op, (seed >> 8) & 1, (seed >> 16) & 1, seed]);
    }
    let words = ops.len() * 4;
    let expected = owner_trace(&ops);
    let mut args = [
        Val::Slice(ops.iter().flatten().map(|&x| Val::Int(x.into())).collect()),
        Val::Slice(vec![Val::Int(0); words]),
    ];
    let result = PilotState::new(&module, 100_000_000).eval_fn("replay_owners", &mut args);
    assert!(
        matches!(result, ExecOutcome::Return(Val::Int(1))),
        "{result:?}"
    );
    let Val::Slice(trace) = &args[1] else {
        panic!()
    };
    for (i, &want) in expected.iter().enumerate() {
        assert!(
            matches!(trace[i],Val::Int(x) if x==i128::from(want)),
            "Pilot event {} word {} expected {want}, got {:?}",
            i / 4,
            i % 4,
            trace[i]
        );
    }
    let mut input = format!("{words}");
    for word in ops.iter().flatten() {
        write!(input, " {word}").unwrap();
    }
    let driver = r#"
#undef malloc
#undef realloc
#undef free
int main(void) {
    uint32_t n, result, ops[20000], trace[20000];
    if (scanf("%u",&n)!=1 || n>20000) return 1;
    for (unsigned i=0;i<n;i++) if (scanf("%u",&ops[i])!=1) return 2;
    fail=1;
    if (laser_replay_owners((LaserSliceU32){ops,n},(LaserMutSliceU32){trace,n},&result) || result!=1) return 3;
    if (attempts || grows || releases) return 4;
    return fwrite(trace,sizeof(uint32_t),n,stdout)!=n;
}"#;
    for sanitized in [false, true] {
        let src = emit_module(
            &module,
            EmitOptions {
                force_all_checks: sanitized,
                ..EmitOptions::default()
            },
        )
        .c_source;
        let exe = executable(
            &format!("{COUNT_ALLOCATIONS}\n{src}\n{driver}"),
            "owners",
            sanitized,
        );
        let file = exe.with_extension("events");
        fs::write(&file, &input).unwrap();
        let run = Command::new(&exe)
            .stdin(fs::File::open(&file).unwrap())
            .output()
            .unwrap();
        fs::remove_file(file).unwrap();
        fs::remove_file(exe).unwrap();
        assert!(
            run.status.success(),
            "{} {}",
            run.status,
            String::from_utf8_lossy(&run.stderr)
        );
        assert_eq!(run.stdout.len(), words * 4);
        for (i, (word, &want)) in run.stdout.chunks_exact(4).zip(&expected).enumerate() {
            assert_eq!(
                u32::from_ne_bytes(word.try_into().unwrap()),
                want,
                "native event {} word {}",
                i / 4,
                i % 4
            );
        }
    }
    for status in [1, 2, 3, 4, 5, 7, 10] {
        let count = expected
            .chunks_exact(4)
            .filter(|e| e[3] == 2 && e[0] == status)
            .count();
        assert!(count > 0);
        println!("delivery status {status} count {count}");
    }
    println!(
        "{} events, every status and both heights match in all three modes, no native heap requests",
        ops.len()
    );
}

#[test]
fn exhausted_owner_counters_leave_live_work_intact() {
    let (def, _) = include_str!("../../../examples/scroll_owner.lsrk")
        .split_once("pub fn test_live_stores")
        .unwrap();
    // Inject the initial state in the implementation, never in the caller.
    let seeded = def
        .replace(
            "session last: u64=0",
            "session last: u64=18446744073709551614",
        )
        .replace("frame=1", "frame=4294967294");
    let client = r#"pub fn test_last() -> bool:
	facets no_gc
	var a: Store=Store()
	var b: Store=Store()
	if not a.open(height: 7): return false
	if not a.next_frame(): return false
	let token=a.request()
	if b.open(height: 41): return false
	if a.open(height: 22): return false
	if a.next_frame(): return false
	if a.height()!=7: return false
	let result=a.redeem(token: token, value: 13)
	return result==1 and a.height()==13
"#;
    let beam = laser_syntax::compact::lower(&format!("{seeded}{client}")).unwrap();
    let module = elaborate_source("counters", &beam);
    assert!(!module.has_errors(), "{:?}", module.diagnostics);
    let result = PilotState::new(&module, 100_000).eval_fn("test_last", &mut []);
    assert!(
        matches!(result, ExecOutcome::Return(Val::Bool(true))),
        "{result:?}"
    );
}

#[test]
fn shape_queue_returns_ordered_swaps_and_validates_before_mutation() {
    let q = include_str!("../../../examples/shape_queue.lsrk");
    let src = laser_syntax::compact::lower(q).unwrap();
    let mut m = elaborate_source("shape_queue", &src);
    assert!(!m.has_errors(), "{:?}", m.diagnostics);
    let report = laser_verify::verify_module(&mut m);
    assert!(report.repair_queue.is_empty(), "{:?}", report.repair_queue);

    // Three requests starting at a non-zero run. The first receipt moves
    // the last payload to slot zero, so the next valid claim must return zero.
    let record = |rid, fields: &[i128]| {
        Val::Record(
            RecordId(rid),
            fields.iter().copied().map(Val::Int).collect(),
        )
    };
    let route = |n| record(0, &[3, 4, 5, 44, 3, n]);
    let ticket = |i: i128| record(2, &[3, 4, 5, 8 + i, 11 + i, 12, 44 + i]);
    let targets = Val::Slice((0..3).map(|i| record(1, &[8 + i, 11 + i, 12])).collect());
    let words = |s: &[i128]| Val::Slice(s.iter().copied().map(Val::Int).collect());
    let empty = || record(0, &[0; 6]);
    let mut pilot = PilotState::new(&m, 1_000_000);
    let mut prepare = [
        empty(),
        Val::Slice(vec![ticket(0), ticket(2), ticket(1)]),
        words(&[9; 3]),
        words(&[8; 3]),
    ];
    assert!(matches!(
        pilot.eval_fn("prepare_runs", &mut prepare),
        ExecOutcome::Return(Val::Bool(false))
    ));
    assert_eq!(prepare[0], empty());
    assert_eq!(prepare[2], words(&[9; 3]));
    assert_eq!(prepare[3], words(&[8; 3]));
    prepare[1] = Val::Slice(vec![ticket(0), ticket(1), ticket(2)]);
    assert!(matches!(
        pilot.eval_fn("prepare_runs", &mut prepare),
        ExecOutcome::Return(Val::Bool(true))
    ));
    assert_eq!(prepare[0], route(3));
    assert!(matches!(
        pilot.eval_fn("prepare_runs", &mut prepare),
        ExecOutcome::Return(Val::Bool(false))
    ));
    let bad = record(2, &[3, 4, 5, 8, 11, 13, 44]);
    let replies = Val::Slice(vec![
        bad,
        ticket(0),
        ticket(0),
        ticket(2),
        ticket(1),
        ticket(1),
    ]);
    let mut args = [
        prepare[0].clone(),
        targets,
        prepare[2].clone(),
        prepare[3].clone(),
        replies,
        words(&[7; 5]),
    ];
    assert!(matches!(
        pilot.eval_fn("claim_runs", &mut args),
        ExecOutcome::Return(Val::Bool(false))
    ));
    assert_eq!(args[0], route(3));
    assert_eq!(args[2], words(&[0, 1, 2]));
    args[5] = words(&[7; 6]);
    assert!(matches!(
        pilot.eval_fn("claim_runs", &mut args),
        ExecOutcome::Return(Val::Bool(true))
    ));
    let invalid = i128::from(u32::MAX);
    assert_eq!(args[5], words(&[invalid, 0, invalid, 0, 0, invalid]));
    assert_eq!(args[0], route(0));
    assert_eq!(args[2], words(&[invalid; 3]));

    let driver = r#"
int main(void) {
    ShapeRoute route={0};
    ShapeTarget targets[3]={{8,11,12},{9,12,12},{10,13,12}};
    ShapeReply issued[3]={{3,4,5,8,11,12,44},{3,4,5,9,12,12,45},{3,4,5,10,13,12,46}};
    ShapeReply replies[6]={issued[0],issued[0],issued[0],issued[2],issued[1],issued[1]};
    replies[0].version++;
    uint32_t pos[3]={9,9,9},live[3]={8,8,8},out[6]={7};
    LaserMutSliceU32 p={pos,3},l={live,3};
    SlabView_ShapeReply in={issued,3}, batch={replies,6};
    SlabView_ShapeTarget keys={targets,3};
    bool ok=false;
    fail=1;
    issued[2].run++;
    if (laser_prepare_runs(&route,in,p,l,&ok) || ok || route.posted || pos[0]!=9 || live[2]!=8) return 1;
    issued[2].run--;
    if (laser_prepare_runs(&route,in,p,l,&ok) || !ok || route.remaining!=3) return 2;
    if (laser_claim_runs(&route,keys,p,l,batch,(LaserMutSliceU32){out,5},&ok) || ok || route.remaining!=3 || pos[0] || out[0]!=7) return 3;
    if (laser_claim_runs(&route,keys,p,l,batch,(LaserMutSliceU32){out,6},&ok) || !ok || route.remaining) return 4;
    uint32_t expected[]={UINT32_MAX,0,UINT32_MAX,0,0,UINT32_MAX};
    return memcmp(out,expected,sizeof(out)) || attempts || grows || releases;
}"#;
    for sanitized in [false, true] {
        let bundle = emit_module(
            &m,
            EmitOptions {
                force_all_checks: sanitized,
                ..Default::default()
            },
        );
        let exe = executable(
            &format!("{COUNT_ALLOCATIONS}\n{}\n{driver}", bundle.c_source),
            "shape_queue",
            sanitized,
        );
        let status = Command::new(&exe).status().unwrap();
        fs::remove_file(exe).unwrap();
        assert!(status.success(), "{status}");
    }
}

#[test]
fn cached_row_bases_require_stable_storage() {
    fn emit(body: &str) -> String {
        let k = format!(
            "fn f(edit a: Arena[u32], n: u32) -> u32:\n  facets no_gc, fuel\n  for i in 0..<n:\n    {body}\n  return a.len\n"
        );
        let m = elaborate_source("snapshot", &laser_syntax::compact::lower(&k).unwrap());
        assert!(!m.has_errors(), "{:?}", m.diagnostics);
        emit_module(&m, EmitOptions::default()).c_source
    }
    assert!(emit("a[i]=a[i]+1").contains("_arena_base_"));
    for change in ["let ok=a.push(1)", "let ok=a.fill(n, 1)", "a.clear()"] {
        let body = format!("if i==0:\n      {change}\n    a[i]=1");
        assert!(!emit(&body).contains("_arena_base_"), "{change}");
    }
}

#[test]
fn distance_uses_two_rows_across_inline_and_heap_sizes() {
    let k = include_str!("../../../examples/levenshtein.lsrk");
    let mut m = elaborate_source("distance", &laser_syntax::compact::lower(k).unwrap());
    assert!(!m.has_errors(), "{:?}", m.diagnostics);
    let mut pilot = PilotState::new(&m, 1_000_000);
    for (a, b, n) in [
        ("kitten", "sitting", 3),
        ("", "abc", 3),
        ("abc", "a", 2),
        ("abc", "abc", 0),
    ] {
        let word = |s: &str| Val::Slice(s.bytes().map(|c| Val::Int(c as i128)).collect());
        let result = pilot.eval_fn("distance", &mut [word(a), word(b)]);
        assert!(
            matches!(result,ExecOutcome::Return(Val::Int(d)) if d==n),
            "{result:?}"
        );
    }
    laser_verify::verify_module(&mut m);
    let driver = r#"
int main(void) {
    uint8_t a[770], b[770];
    memset(a, 'a', sizeof a);
    memset(b, 'x', sizeof b);
    const uint32_t sizes[] = {0,1,7,8,9,255,256,257,750};
    for (unsigned i=0; i<sizeof sizes/sizeof sizes[0]; ++i) {
        const uint32_t n=sizes[i];
        uint32_t out=0;
        if (laser_distance((LaserSliceU8){a,n},(LaserSliceU8){b,n+3},&out) || out!=n+3) return 1;
        if (laser_distance((LaserSliceU8){a,n+3},(LaserSliceU8){a,n},&out) || out!=3) return 2;
    }
    return 0;
}
"#;
    for forced in [false, true] {
        let code = emit_module(
            &m,
            EmitOptions {
                force_all_checks: forced,
                ..Default::default()
            },
        )
        .c_source;
        assert!(code.contains("_arena_base_"));
        let exe = executable(&(code + driver), "two_rows", forced);
        assert!(Command::new(&exe).status().unwrap().success());
        fs::remove_file(exe).unwrap();
    }
}

#[test]
fn pop_forgets_previous_bounds_and_never_allocates() {
    let src = r#"pub fn test_pop() -> bool:
	facets no_gc
	var a: Arena[u32]=arena_new(0)
	if a.pop(): return false
	if not a.push(123): return false
	if not a.push(456): return false
	if not a.pop(): return false
	if a.len!=1: return false
	let x=a.at(0)
	if x!=123: return false
	if not a.pop(): return false
	return a.len==0

pub fn stale(edit a: Arena[u32]) -> u32:
	facets no_gc
	certify no_alloc
	if a.len==0: return 0
	a.pop()
	return a.at(0)
"#;
    let mut m = elaborate_source("pop", &laser_syntax::compact::lower(src).unwrap());
    assert!(!m.has_errors(), "{:?}", m.diagnostics);
    let report = laser_verify::verify_module(&mut m);
    let stale = report
        .functions
        .iter()
        .find(|f| f.fn_name == "stale")
        .unwrap();
    assert!(stale.certified_no_alloc && !stale.certified_bounds_eliminated);
    assert!(matches!(
        PilotState::new(&m, 1000).eval_fn("test_pop", &mut []),
        ExecOutcome::Return(Val::Bool(true))
    ));
    let driver = r#"
int main(void) {
    bool ok = false;
    if (laser_test_pop(&ok) || !ok) return 1;
    LaserArena a;
    uint32_t x=42,out=0;
    laser_arena_init(&a,(LaserLayoutDesc){4,4,NULL},0);
    if (!laser_arena_push(&a,&x)) return 2;
    if (laser_stale(&a,&out)!=LASER_TRAP_BOUNDS || a.len) return 3;
    laser_arena_drop(&a);
    return 0;
}"#;
    for sanitized in [false, true] {
        let bundle = emit_module(
            &m,
            EmitOptions {
                force_all_checks: sanitized,
                ..Default::default()
            },
        );
        let exe = executable(&format!("{}\n{driver}", bundle.c_source), "pop", sanitized);
        let status = Command::new(&exe).status().unwrap();
        fs::remove_file(exe).unwrap();
        assert!(status.success(), "{status}");
    }
}

// @ref LLP 0035#bounded-fragment-completion — the helper borrows read-only,
// then the caller writes back through the same original mutable descriptor.
#[test]
fn batch_borrows_the_input_then_applies_only_a_valid_plan() {
    let src = include_str!("../../../examples/fragment_batch.lsrk");
    let mut m = elaborate_source("batch", &laser_syntax::compact::lower(src).unwrap());
    assert!(!m.has_errors(), "{:?}", m.diagnostics);
    let cases: &[(&[u32], u32, &[u32])] = &[
        (&[], 0, &[]),
        (&[1, 1], 0, &[1, 1]),
        // @ref LLP 0035#one-row-completion — all refusals leave both counts intact.
        (&[u32::MAX, 1, 1], 0, &[u32::MAX, 1, 1]),
        (&[1, 0, 0], 0, &[1, 0, 0]),
        (&[1, 0, 1], 0, &[1, 0, 1]),
        (&[1, 1, 0], 0, &[1, 1, 0]),
        (&[1, 1, 2], 0, &[1, 1, 2]),
        (&[1, 1, 1], 2, &[1, 0, 0]),
        (&[1, 2, 1], 1, &[1, 1, 0]),
        (&[1, 2, 2], 1, &[1, 1, 1]),
        (
            &[0, u32::MAX, u32::MAX],
            1,
            &[0, u32::MAX - 1, u32::MAX - 1],
        ),
        (&[1, 1, 1, 0], 0, &[1, 1, 1, 0]),
        // A child refusal must leave even a retiring head untouched.
        (&[7, 1, 1, 8, 0, 0], 0, &[7, 1, 1, 8, 0, 0]),
        (&[7, 1, 1, 8, 1, 2], 0, &[7, 1, 1, 8, 1, 2]),
        (&[7, 1, 1, 8, 1, 1], 4, &[7, 1, 1, 8, 1, 1]),
        (&[7, 1, 0, 8, 1, 1], 0, &[7, 1, 0, 8, 1, 1]),
        (&[7, 1, 1, 8, 1, 0], 2, &[7, 0, 0, 8, 1, 1]),
        (
            &[7, 2, 1, 8, u32::MAX, u32::MAX - 1],
            1,
            &[7, 1, 0, 8, u32::MAX, u32::MAX],
        ),
        (&[7, 1, 1, 7, 1, 1], 4, &[7, 1, 1, 7, 1, 1]),
        (&[7, 2, 1, 7, 2, 0], 0, &[7, 2, 1, 7, 2, 0]),
        (&[7, 2, 1, 7, 2, 1], 1, &[7, 1, 1, 7, 1, 1]),
        (
            &[1, 1, 1, 3, 1, 0, 3, 1, 0],
            4,
            &[1, 1, 1, 3, 1, 0, 3, 1, 0],
        ),
        (
            &[1, 1, 1, 3, 2, 0, 3, 2, 0],
            2,
            &[1, 0, 0, 3, 2, 2, 3, 2, 2],
        ),
        (
            &[1, 1, 1, 3, 2, 0, 3, 3, 0],
            0,
            &[1, 1, 1, 3, 2, 0, 3, 3, 0],
        ),
    ];
    // @ref LLP 0039.005.000#independent-oracle — keep compatibility codes
    // separate from the map. A capacity error can hide a later bad snapshot.
    let mut driver = String::from(
        "\n#include <stdio.h>\nstatic const struct { uint32_t len, code, input[23], want[23]; } cases[] = {\n",
    );
    let mut check = |before: &[u32], status: u32, after: &[u32]| {
        let slice = |s: &[u32]| Val::Slice(s.iter().map(|&v| Val::Int(v.into())).collect());
        let code = ExecOutcome::Return(Val::Int(status.into()));
        let mut pilot = PilotState::new(&m, 5000);
        let mut args = [slice(before)];
        assert_eq!(pilot.eval_fn("settle", &mut args), code, "{before:?}");
        assert_eq!(args[0], slice(after), "settle {before:?}");

        // @ref LLP 0039.005.002#first-deliverable — a skipped write of
        // zero passes every fixture with fresh scratch. Exercise reused storage
        // too, including both short paths that settle can bypass.
        let accepted = matches!(status, 1 | 2);
        let shape = (3..=18).contains(&before.len()) && before.len() % 3 == 0;
        for fill in [0, u32::MAX] {
            let mut pair = [slice(before), slice(&[fill; 6])];
            let mut pilot = PilotState::new(&m, 5000);
            assert_eq!(pilot.eval_fn("plan_tickets", &mut pair), code, "{before:?}");
            assert_eq!(pair[0], slice(before));
            if accepted {
                let Val::Slice(next) = &pair[1] else {
                    panic!("expected ticket plan")
                };
                for (i, row) in after.chunks_exact(3).enumerate() {
                    assert_eq!(next[i], Val::Int(row[2].into()), "plan {before:?} at {i}");
                }
            }
            // Probe the two independent application guards even without a plan.
            if accepted || !shape || before[1] == 0 {
                let plan = pair[1].clone();
                assert_eq!(
                    pilot.eval_fn("apply_tickets", &mut pair),
                    ExecOutcome::Return(Val::Bool(accepted)),
                    "{before:?}"
                );
                assert_eq!(pair[1], plan);
            }
            assert_eq!(pair[0], slice(after), "helper pair {before:?}, fill {fill}");
        }

        assert!(before.len() <= 21);
        let values = |s: &[u32]| s.iter().map(|v| format!("{v},")).collect::<String>();
        driver.push_str(&format!(
            "{{{}, {status}, {{66,{}77}}, {{66,{}77}}}},\n",
            before.len(),
            values(before),
            values(after),
        ));
    };
    for &(before, status, after) in cases {
        let oracle = ticket_commit(before);
        if matches!(status, 1 | 2) {
            assert_eq!(oracle, Some((status, after.to_vec())));
        } else {
            assert!(oracle.is_none());
            assert_eq!(before, after);
        }
        check(before, status, after);
    }
    consistent_ticket_batches(&mut check);
    let max = u32::MAX;
    let directed: &[(&[u32], u32)] = &[
        (&[0, 1, 1, 0, 1, 1, 1, 0, 0], 4),
        (&[0, 1, 1, 1, 0, 0, 0, 1, 1], 4),
        (&[0, 1, 1, 1, 1, 1, 1, 2, 1], 4),
        (&[0, 1, 1, 1, 2, 1, 1, 1, 1], 0),
        (&[1, 5, 1, 2, 1, 1, 2, 9, 0], 4),
        (&[1, 5, 1, 2, 9, 0, 2, 1, 1], 0),
        (&[1, 5, 1, 2, 1, 1, max, 1, 0], 4),
        (&[1, 5, 1, max, 1, 0, 2, 1, 1], 0),
        (&[1, 1, 1, 2, max, max, 2, max, max], 4),
        (&[1, 1, 1, 2, max, max - 2, 2, max, max - 2], 2),
        (&[7, 2, 1, 8, 1, 0], 1),
        (&[7, 3, 1, 7, 3, 1, 8, 1, 0], 1),
        (&[7, 3, 1, 7, 3, 1, 7, 3, 1], 1),
        (&[7, 3, 1, 7, 3, 1, 7, 3, 1, 7, 3, 1], 4),
        (&[7, 3, 1, 8, 1, 0, 7, 3, 1, 9, 6, 4, 7, 3, 1, 9, 6, 4], 1),
        (&[1; 19], 0),
        (&[1; 21], 0),
    ];
    for &(before, status) in directed {
        let oracle = ticket_commit(before);
        assert_eq!(
            oracle.as_ref().map(|p| p.0),
            matches!(status, 1 | 2).then_some(status)
        );
        check(before, status, oracle.as_ref().map_or(before, |p| &p.1));
    }
    driver.push_str(
        r#"};
int main(void) {
    for (size_t i = 0; i < sizeof cases / sizeof cases[0]; ++i) {
        uint32_t words[23], code = 99;
        LaserMutSliceU32 rows = {words + 1, cases[i].len};
        memcpy(words, cases[i].input, sizeof words);
        if (laser_settle(rows, &code) || code != cases[i].code ||
            memcmp(words, cases[i].want, sizeof words)) {
            fprintf(stderr, "settle case %zu\n", i + 1);
            return 1;
        }
        bool accepted = cases[i].code == 1 || cases[i].code == 2;
        bool shape = rows.len >= 3 && rows.len <= 18 && rows.len % 3 == 0;
        for (int reused = 0; reused <= 1; ++reused) {
            memcpy(words, cases[i].input, sizeof words);
            LaserFixed_u32_6 next;
            memset(&next, reused ? 0xff : 0, sizeof next);
            code = 99;
            if (laser_plan_tickets((LaserSliceU32){rows.ptr, rows.len}, &next, &code) ||
                code != cases[i].code || memcmp(words, cases[i].input, sizeof words)) {
                fprintf(stderr, "plan case %zu reused %d\n", i + 1, reused);
                return 2;
            }
            if (accepted) {
                for (uint32_t j = 0; j < rows.len / 3; ++j) {
                    if (next.data[j] != cases[i].want[3*j + 3]) {
                        fprintf(stderr, "plan case %zu reused %d slot %u\n", i + 1, reused, j);
                        return 3;
                    }
                }
            }
            LaserFixed_u32_6 plan = next;
            bool applied = !accepted;
            if (((accepted || !shape || !rows.ptr[1]) &&
                 (laser_apply_tickets(rows, &next, &applied) || applied != accepted)) ||
                memcmp(words, cases[i].want, sizeof words) ||
                memcmp(plan.data, next.data, sizeof plan.data)) {
                fprintf(stderr, "apply case %zu reused %d\n", i + 1, reused);
                return 4;
            }
        }
    }
    return 0;
}
"#,
    );
    run_key_driver(&mut m, &driver, "batch");
}

fn consistent_ticket_batches(check: &mut impl FnMut(&[u32], u32, &[u32])) {
    // Enumerate both IDs at every successor position for all six lengths.
    // All snapshots here are consistent, so only capacity can cause refusal.
    let snapshots: Vec<_> = (1..=3).flat_map(|c| (0..=c).map(move |t| (c, t))).collect();
    for n in 0..=5 {
        for mask in 0..1 << n {
            for &(a, t) in snapshots.iter().filter(|p| p.1 > 0) {
                for &(b, u) in &snapshots {
                    let mut rows = vec![0, a, t];
                    for i in 0..n {
                        rows.extend(if mask & (1 << i) == 0 {
                            [0, a, t]
                        } else {
                            [1, b, u]
                        });
                    }
                    match ticket_commit(&rows) {
                        Some((code, after)) => check(&rows, code, &after),
                        None => check(&rows, 4, &rows),
                    }
                }
            }
        }
    }
}

fn ticket_commit(words: &[u32]) -> Option<(u32, Vec<u32>)> {
    if !(3..=18).contains(&words.len()) || words.len() % 3 != 0 || words[2] == 0 {
        return None;
    }
    // Use wider arithmetic, even for an already full child at u32::MAX.
    let mut by_id = std::collections::BTreeMap::new();
    for (i, row) in words.chunks_exact(3).enumerate() {
        let (id, count, tickets) = (row[0], u64::from(row[1]), u64::from(row[2]));
        if id == u32::MAX || count == 0 || tickets > count {
            return None;
        }
        let entry = by_id.entry(id).or_insert((count, tickets, 0u64));
        if (entry.0, entry.1) != (count, tickets) {
            return None;
        }
        entry.2 += u64::from(i > 0);
    }
    if by_id.values().any(|&(c, t, successors)| successors > c - t) {
        return None;
    }
    let mut out = words.to_vec();
    for row in out.chunks_exact_mut(3) {
        let (c, t, successors) = by_id[&row[0]];
        let spent = u64::from(row[0] == words[0]);
        row[1] = u32::try_from(c - spent).unwrap();
        row[2] = u32::try_from(t - spent + successors).unwrap();
    }
    Some((if words[1] == 1 { 2 } else { 1 }, out))
}

#[test]
fn field_store_keeps_checks_and_order_across_storage_changes() {
    let k = r#"record Entry:
  keep: u32
  left: u32
  right: u32

@export_abi
pub fn update(edit rows: Arena[Entry], a, b, n: u32) -> u32:
  facets no_gc, fuel
  certify no_alloc
  for i in 0..<n:
    rows[a].left=37
    rows[b].right=42
  return rows.len
"#;
    let mut m = elaborate_source("fields", &laser_syntax::compact::lower(k).unwrap());
    assert!(!m.has_errors(), "{:?}", m.diagnostics);
    assert!(laser_verify::verify_module(&mut m).functions[0].certified_no_alloc);
    let paged = emit_checked_pages(&m).unwrap();
    assert!(!paged.contains("_arena_base_"));
    let driver = r#"
int main(void) {
    LaserArena rows;
    laser_arena_init(&rows,(LaserLayoutDesc){sizeof(Entry), _Alignof(Entry),NULL},0);
    const Entry initial={.keep=99, .left=1, .right=2};
    const uint32_t sizes[]={0,1,2,85,86,255,256,1,0};
    for (unsigned t=0; t<sizeof sizes/sizeof sizes[0]; ++t) {
        uint32_t n=sizes[t], out;
        for (unsigned k=0; k<5; ++k) {
            if (!laser_arena_fill_sized(&rows,n,&initial,sizeof(Entry))) return 1;
            const uint32_t a=k==1?n:0, b=k==2?n:(k==3 && n?n-1:0), count=k?3:0;
            uint32_t expected=count && (a>=n || b>=n)?LASER_TRAP_BOUNDS:LASER_OK;
            attempts=grows=releases=0;
            if (laser_update(&rows,a,b,count,&out)!=expected) return 2;
            if (attempts || grows || releases || rows.len!=n || (!expected && out!=n)) return 3;
            for (uint32_t j=0; j<n; ++j) {
                Entry item;
                memcpy(&item,laser_arena_buf(&rows)+j*sizeof(Entry),sizeof item);
                if (item.keep!=99 || item.left!=(count && j==a?37:1) ||
                    item.right!=(count && a<n && j==b?42:2)) return 4;
            }
        }
    }
    laser_arena_drop(&rows);
    return 0;
}
"#;
    for (forced, audit, sanitized) in [
        (false, false, false),
        (false, false, true),
        (true, false, true),
        (false, true, false),
    ] {
        let bundle = emit_module(
            &m,
            EmitOptions {
                force_all_checks: forced,
                audit_deleted_checks: audit,
                ..Default::default()
            },
        );
        let code = bundle.c_source;
        assert_eq!(code.contains("_arena_len_"), !forced && !audit);
        assert_eq!(code.contains("+ offsetof(Entry, left)"), !forced && !audit);
        assert_eq!(code.contains("+ offsetof(Entry, right)"), !forced && !audit);
        let exe = executable(
            &format!("{COUNT_ALLOCATIONS}\n{code}\n{driver}"),
            "fields",
            sanitized,
        );
        let status = Command::new(&exe).status().unwrap();
        fs::remove_file(exe).unwrap();
        assert!(status.success(), "{status}");
    }
}

#[test]
fn only_an_adjacent_same_slot_edit_gets_a_narrow_store() {
    fn emit(body: &str) -> String {
        let k = format!(
            "record Row:\n  x: u32\n  y: u32\nfn reset(edit a: Arena[Row]) -> bool:\n  a.clear()\n  return true\nfn change(edit a: Arena[Row], edit b: Arena[Row], edit param: Row, j, n: u32) -> u32:\n  facets no_gc, fuel\n  for i in 0..<n:\n    {body}\n  return a.len\n"
        );
        let m = elaborate_source("fields", &laser_syntax::compact::lower(&k).unwrap());
        assert!(!m.has_errors(), "{body} {:?}", m.diagnostics);
        emit_module(&m, EmitOptions::default()).c_source
    }
    let store = "+ offsetof(Row, x)";
    let code = emit("if i==j:\n      a[i].x=j\n    a[j]=param");
    assert_eq!(code.matches(store).count(), 1);
    assert!(code.contains("sizeof(Row), &_asv_"));
    for change in [
        "let ok=a.push(param)",
        "let ok=a.fill(n, param)",
        "a.clear()",
        "a.pop()",
        "let ok=reset(edit a:)",
        "param.x=j",
    ] {
        let body = format!("a[i].x=j\n    if i==j:\n      {change}");
        assert!(!emit(&body).contains("_arena_base_"), "{body}");
    }
    let manual = emit("var row=a.at(i)\n    row.x=j\n    a[i]=row");
    assert!(manual.contains(store));
    for tail in [
        "a[j]=row",
        "b[i]=row",
        "a[i]=param",
        "a[j]=param\n    a[i]=row",
    ] {
        let body = format!("var row=a.at(i)\n    row.x=j\n    {tail}");
        assert!(!emit(&body).contains(store), "{body}");
    }
}
