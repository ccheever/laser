//! Check claims across module boundaries and compare them with native behavior.
use std::{fs, process::Command};

#[test]
fn no_alloc_is_checked_across_module_boundaries() {
    let root = std::env::temp_dir().join(format!("laser-borrowed-growth-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let provider = "pub fn append(inout data: Arena[u32], in value: u32) -> bool
  facets: no_gc
  certify: no_alloc
{
  let ok: bool = data.push(value)
  return ok
}
";
    let caller = "use store.{append}

pub fn wrapper(inout data: Arena[u32], in value: u32) -> bool
  facets: no_gc
  certify: no_alloc
{
  let ok: bool = append(inout data: data, value: value)
  return ok
}
";
    fs::write(root.join("caller.lsr"), caller).unwrap();
    fs::write(
        root.join("top.lsr"),
        caller
            .replace("store", "caller")
            .replace("wrapper", "outer")
            .replace("append", "wrapper"),
    )
    .unwrap();
    for lean in [false, true] {
        let checker = laser_verify::find_lean_check_bin();
        if lean && checker.is_none() {
            continue;
        }
        for allowed in [true, false] {
            let body = if allowed {
                provider.replace("data.push(value)", "true")
            } else {
                provider.to_owned()
            };
            fs::write(root.join("store.lsr"), body).unwrap();
            for entry in ["store.lsr", "caller.lsr", "top.lsr"] {
                for cmd in ["verify", "audit"] {
                    for json in [false, true] {
                        let mut command = Command::new(env!("CARGO_BIN_EXE_laser"));
                        command.current_dir(&root).args([cmd, entry]);
                        if lean {
                            command
                                .arg("--lean")
                                .env("LASER_LEAN_CHECK", checker.as_ref().unwrap());
                        }
                        if json {
                            command.arg("--json");
                        }
                        let out = command.output().unwrap();
                        let text = String::from_utf8(out.stdout).unwrap();
                        assert_eq!(
                            out.status.code(),
                            Some(i32::from(!allowed)),
                            "{command:?} {text} {:?}",
                            out.stderr
                        );
                        if json {
                            assert!(text.contains(&format!("\"ok\":{allowed}")), "{text}");
                            assert!(
                                text.contains(&format!("\"certify_ok\":{allowed}")),
                                "{text}"
                            );
                        } else if cmd == "verify" {
                            assert_eq!(text.contains("PROVED"), allowed, "{text}");
                        }
                        if !allowed {
                            assert!(
                                text.contains("store.append failed certify no_alloc"),
                                "{text}"
                            );
                        }
                    }
                }
            }
        }
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn guarded_abi_checks_the_same_claims_as_verify() {
    let root = std::env::temp_dir().join(format!("laser-guard-claims-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let text = "pub fn put(edit data: Arena[u32], v: u32) -> bool:\n  facets no_gc\n  certify no_alloc\n  return data.push(v)\n";
    fs::write(root.join("grow.lsrk"), text).unwrap();
    for mode in ["--lean", "--tier1-only"] {
        let result = Command::new(env!("CARGO_BIN_EXE_laser"))
            .current_dir(&root)
            .args([
                "build",
                "grow.lsrk",
                "--guard-sums",
                "--emit-abi",
                "out",
                mode,
            ])
            .output()
            .unwrap();
        assert_eq!(result.status.code(), Some(1), "{result:?}");
        assert!(
            String::from_utf8_lossy(&result.stderr).contains("certification"),
            "{result:?}"
        );
        assert!(!root.join("out/grow.c").exists());
    }
    fs::remove_dir_all(root).unwrap();
}

// @ref LLP 0035.002#bounds-in-the-live-cursor-loop — each reusable slot
// needs its own proof, even when two children can share a claim.
#[test]
fn live_claim_slots_need_independent_bounds() {
    let graph = include_str!("../../../examples/layout_graph.lsrk");
    let queue = &graph[graph.find("record Cell:").unwrap()..graph.find("record Claim:").unwrap()];
    let batch = include_str!("../../../examples/fragment_batch.lsrk");
    let (counts, _) = batch.split_once("fn plan_tickets(").unwrap();
    let step = include_str!("../../laser-emit-c/src/owner_tests/live_step.lsrk.in");
    let root = std::env::temp_dir().join(format!("laser-live-claims-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let checker = laser_verify::find_lean_check_bin().unwrap().canonicalize().unwrap();
    let residuals = |body: &str| {
        let source = format!("const NONE: u32=4294967295\n{queue}{counts}{body}");
        fs::write(root.join("cursor.lsrk"), source).unwrap();
        let result = Command::new(env!("CARGO_BIN_EXE_laser"))
            .current_dir(&root)
            .env("LASER_LEAN_CHECK", &checker)
            .env("LASER_CACHE_DIR", root.join("cache"))
            .args(["verify", "cursor.lsrk", "--lean", "--json"])
            .output()
            .unwrap();
        assert!(result.status.success(), "{result:?}");
        let json = String::from_utf8(result.stdout).unwrap();
        assert!(json.contains(r#""lean_certify_ok":true"#), "{json}");
        // The preliminary Tier 1 repair queue also contains unscaled
        // integer checks that Lean can discharge using complete rows.
        let (_, sites) = json.split_once(r#""lean_residuals":["#).unwrap();
        sites.matches(r#""fn":"step_live""#).count()
    };
    let checked = residuals(step);
    assert!(checked <= 2, "unexpected residuals: {checked}");
    for guard in ["a>=slots", "b>=slots"] {
        let weaker = step.replace(guard, &guard.replace(">=", ">"));
        assert_ne!(weaker, step);
        assert!(residuals(&weaker) > checked);
    }
    fs::remove_dir_all(root).unwrap();
}

// @ref LLP 0039.002#compare-against-a-direct-test — a proved count says
// nothing about the representatives that the caller will actually follow.
#[test]
fn roots_checks_final_values_independently_of_the_count_clause() {
    let root = std::env::temp_dir().join(format!("laser-roots-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let checker = laser_verify::find_lean_check_bin()
        .unwrap()
        .canonicalize()
        .unwrap();
    let original = include_str!("../../../examples/island_roots.lsrk");
    let constant = original.replace("as_u64(j)", "as_u64(0)");
    let omitted = original.replace("  for j in 0..<dst.len:\n    dst[j]=as_u64(j)\n", "");
    let short = original.replace("return dst.len", "return 0");
    let weaker = short.replace("result==dst.len", "result<=dst.len");
    let trap = omitted.replace("return dst.len", "return dst.len/(dst.len-dst.len)");
    let mut original_lock = None;
    for (name, source, proved, mismatches) in [
        ("identity", original, true, 0),
        ("constant", &constant, true, 8),
        ("omitted", &omitted, true, 5),
        ("short", &short, false, 10),
        ("weaker", &weaker, true, 10),
        ("trap", &trap, false, 0),
    ] {
        // Same module name and a fresh output directory even after a failed audit.
        let dir = root.join(name);
        fs::create_dir(&dir).unwrap();
        fs::write(dir.join("roots.lsrk"), source).unwrap();
        let run = |program: &str, args: &[&str], code| {
            let out = Command::new(program)
                .args(args)
                .current_dir(&dir)
                .env("LASER_LEAN_CHECK", &checker)
                .env("LASER_CACHE_DIR", dir.join("cache"))
                .output()
                .unwrap();
            assert_eq!(
                out.status.code(),
                Some(code),
                "{name} {program} {args:?} {out:?}"
            );
            String::from_utf8(out.stdout).unwrap()
        };
        let laser = env!("CARGO_BIN_EXE_laser");
        let json = run(laser, &["spec-lock", "roots.lsrk", "--json"], 0);
        let (_, value) = json.split_once(r#""spec_locks":{"roots":""#).unwrap();
        let (lock, _) = value.split_once('"').unwrap();
        assert!(!lock.is_empty(), "{name} {json}");
        let control = original_lock.get_or_insert_with(|| lock.to_owned());
        assert_eq!(lock != control.as_str(), name == "weaker", "{name} {lock}");
        let verdict = if proved { "Proved" } else { "Unproved" };
        for action in ["verify", "audit"] {
            let json = run(laser, &[action, "roots.lsrk", "--json"], i32::from(!proved));
            let clause = format!(r#""fn":"roots","clause":1,"status":"{verdict}""#);
            assert!(json.contains(&clause), "{name} {action} {json}");
        }
        run(
            laser,
            &[
                "build",
                "roots.lsrk",
                "--lean",
                "--release",
                "--emit-abi",
                "out",
                "--json",
            ],
            0,
        );
        fs::write(dir.join("driver.c"), ROOTS_DRIVER).unwrap();
        run(
            "clang",
            &[
                "-std=c11",
                "-O3",
                "-fno-strict-aliasing",
                "-ffp-contract=off",
                "-fno-fast-math",
                "-Werror=unknown-attributes",
                "-Iout",
                "out/roots.c",
                "driver.c",
                "-o",
                "trial",
            ],
            0,
        );
        let trace = run("./trial", &[], 0);
        assert_eq!(trace, run("./trial", &[], 0), "{name}");
        check_roots_trace(name, &trace, mismatches);
    }
    fs::remove_dir_all(root).unwrap();
}

const ROOTS_DRIVER: &str = r#"
#include "roots.h"
#include <stdio.h>
#include <inttypes.h>
int main(void) {
    const unsigned lengths[] = {0,1,2,7,8,9};
    for (unsigned k = 0; k < sizeof lengths / sizeof *lengths; ++k) {
        unsigned len = lengths[k];
        for (unsigned clean = 0; clean < 2; ++clean) {
            uint64_t words[11] = {88};
            for (unsigned i = 0; i < len; ++i) words[i+1] = clean ? i : 99;
            words[len+1] = 77;
            uint32_t count = 42;
            uint32_t rc = laser_roots((LaserMutSliceU64){words+1, len}, &count);
            printf("%" PRIu32, rc);
            if (rc == LASER_OK) printf(" %" PRIu32, count);
            for (unsigned i = 0; i < len+2; ++i) printf(" %" PRIu64, words[i]);
            putchar('\n');
        }
    }
}
"#;

fn check_roots_trace(name: &str, trace: &str, mismatches: usize) {
    let mut lines = trace.lines();
    let mut failures = 0;
    for len in [0, 1, 2, 7, 8, 9] {
        let identity = (0..len as u64).collect::<Vec<_>>();
        for initial in [vec![99; len], identity.clone()] {
            let line = lines.next().unwrap();
            let mut words = line.split_whitespace().map(|x| x.parse::<u64>().unwrap());
            let status = words.next().unwrap();
            let count = (status == 0).then(|| words.next().unwrap());
            let left = words.next().unwrap();
            let right = words.next_back().unwrap();
            let cells = words.collect::<Vec<_>>();
            let first = cells.iter().zip(&identity).position(|(a, b)| a != b);
            let context = format!(
                "{name} len={len} initial={initial:?} status={status} count={count:?} \
                 cells={cells:?} first difference from identity={first:?}"
            );
            assert_eq!((left, right), (88, 77), "{context}");
            if name == "trap" {
                // This body traps before any store. Inspect only this disposable buffer.
                assert_eq!(status, 3, "{context}");
                assert_eq!(cells, initial, "{context}");
                continue;
            }
            assert_eq!(status, 0, "{context}");
            let expected_count = if matches!(name, "short" | "weaker") {
                0
            } else {
                len as u64
            };
            let expected_cells = match name {
                "constant" => vec![0; len],
                "omitted" => initial,
                _ => identity.clone(),
            };
            assert_eq!(count, Some(expected_count), "{context}");
            assert_eq!(cells, expected_cells, "{context}");
            if count != Some(len as u64) || cells != identity {
                failures += 1;
            }
        }
    }
    assert_eq!(lines.next(), None, "{name}");
    assert_eq!(failures, mismatches, "{name} {trace}");
}

// @ref LLP 0038.009#diagnostic-trial — a suggestion is local to the
// failing function and does not discharge the loop or its accesses.
#[test]
fn direct_field_bounds_verify_without_masking_bad_indices() {
    let root = std::env::temp_dir().join(format!("laser-field-bound-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let checker = laser_verify::find_lean_check_bin()
        .unwrap()
        .canonicalize()
        .unwrap();
    let verify = |source: &str, success| {
        fs::write(root.join("reader.lsrk"), source).unwrap();
        let result = Command::new(env!("CARGO_BIN_EXE_laser"))
            .current_dir(&root)
            .env("LASER_LEAN_CHECK", &checker)
            .env("LASER_CACHE_DIR", root.join("cache"))
            .args(["verify", "reader.lsrk", "--lean", "--json"])
            .output()
            .unwrap();
        assert_eq!(result.status.success(), success, "{result:?}");
        let json = String::from_utf8(result.stdout).unwrap();
        assert!(
            json.contains(&format!(r#""lean_certify_ok":{success}"#)),
            "{json}"
        );
        json
    };
    let reader = include_str!("../../../examples/line_break/cmap/cmap.lsrk");
    let direct = reader
        .replace("let count=t.count\n\t\tfor i", "for i")
        .replace("..<count:", "..<t.count:")
        .replace("as_u64(count)", "as_u64(t.count)");
    // @ref LLP 0041#counted-field-bounds — the three direct bounds
    // used to need a hand-written local before each loop.
    assert_eq!(direct.matches("..<t.count:").count(), 3);
    for source in [&direct[..], reader] {
        let report = verify(source, true);
        assert!(report.contains(r#""lean_approved_sites":43"#), "{report}");
        assert!(report.contains(r#""lean_total_sites":43"#), "{report}");
        assert!(!report.contains("try binding"));
    }

    let unchecked = "record Page:\n\tcount: u32\n\n\
        pub fn wrong(data: Slice[u8], n: u32) -> u32:\n\
        \tfacets no_gc, fuel\n\tcertify no_alloc, no_trap\n\
        \tlet p=Page(count: n)\n\tvar last=0\n\tfor i in 0..<p.count:\n\
        \t\tlast=as_u32(data[i])\n\treturn last\n";
    let direct_refusal = verify(unchecked, false);
    assert!(!direct_refusal.contains("try binding"));
    assert!(direct_refusal.contains("bounds_check"), "{direct_refusal}");
    assert!(!direct_refusal.contains("LEAN_CUTPOINT_FAIL"), "{direct_refusal}");
    let named = unchecked.replace(
        "for i in 0..<p.count:",
        "let nrows=p.count\n\tfor i in 0..<nrows:",
    );
    let refusal = verify(&named, false);
    assert!(!refusal.contains("try binding"));
    assert!(refusal.contains("index"), "{refusal}");
    let mutable = unchecked.replace("let p=", "var p=");
    assert!(!verify(&mutable, false).contains("try binding"));
    fs::remove_dir_all(root).unwrap();
}
