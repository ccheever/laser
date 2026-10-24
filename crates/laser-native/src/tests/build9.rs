use super::*;

#[test]
fn build9_fixtures_pass_both_emitters_and_c_sanitizers() {
    let sources = [
        include_str!("../../../../tests/conformance/collections/build9_lists.lsr").to_owned(),
        include_str!("../../../../tests/conformance/numeric/integer_parse.lsr").to_owned(),
        include_str!("../../../../tests/conformance/capabilities/native_fakes.lsr").to_owned(),
        include_str!("../../../../tests/native/build9_list_traps.lsr").to_owned(),
    ];
    let (files, tables) = checked(&sources);
    for emitter in [Emitter::C, Emitter::Rust] {
        let dir = scratch(&format!("build9-{}", emitter.name()));
        let built = match build(&files, &tables, emitter, Mode::Tests, &dir) {
            Ok(b) => b,
            Err(BuildError::Unsupported(u)) => panic!("{u:?}"),
            Err(BuildError::Toolchain(t)) => panic!("{t}"),
        };
        for i in 0..built.tests.len() {
            let outcome = run_test(&built.binary, i);
            if i < 15 {
                assert_eq!(
                    outcome.status, "passed",
                    "{}: {:?}",
                    built.tests[i], outcome.message
                );
            } else {
                assert_eq!(outcome.status, "trap", "{}", built.tests[i]);
            }
        }
        if emitter == Emitter::C {
            assert_c_sanitizers(&built, &dir);
        }
    }
}

#[test]
fn relative_roots_use_the_caps_cwd_snapshot_and_keep_containment() {
    let source = r#"
fn main(caps: Caps) {
  let dot = caps.fs.read_dir(".").unwrap()
  assert dot.read("fixtures/public/input").unwrap() == b"inside"
  assert caps.fs.read_dir("").unwrap().read("fixtures/public/input").unwrap() == b"inside"
  let root = caps.fs.read_dir("fixtures/public").unwrap()
  assert root.read("input").unwrap() == b"inside"
  assert root.read("../public/input").err() == Some(FsError.Escapes)
  assert root.read("escape").err() == Some(FsError.Escapes)
}
"#;
    let (files, tables) = checked(&[source.into()]);
    for emitter in [Emitter::C, Emitter::Rust] {
        let dir = scratch(&format!("build9-cwd-{}", emitter.name()));
        let cwd = dir.join("cwd");
        let other = dir.join("other");
        std::fs::create_dir_all(cwd.join("fixtures/public")).unwrap();
        std::fs::create_dir_all(&other).unwrap();
        std::fs::write(cwd.join("fixtures/public/input"), "inside").unwrap();
        std::fs::write(other.join("outside"), "outside").unwrap();
        let link = cwd.join("fixtures/public/escape");
        let _ = std::fs::remove_file(&link);
        std::os::unix::fs::symlink(other.join("outside"), &link).unwrap();
        let built = match build(&files, &tables, emitter, Mode::Main, &dir) {
            Ok(b) => b,
            Err(BuildError::Unsupported(u)) => panic!("{u:?}"),
            Err(BuildError::Toolchain(t)) => panic!("{t}"),
        };
        let text = std::fs::read_to_string(&built.source).unwrap();
        let text = match emitter {
            Emitter::C => text.replace("    f_main(&caps);", "    if (chdir(getenv(\"OTHER_CWD\"))) return 2;\n    f_main(&caps);"),
            Emitter::Rust => text.replace("f_main(&caps::new(true));", "let c = caps::new(true); std::env::set_current_dir(std::env::var_os(\"OTHER_CWD\").unwrap()).unwrap(); f_main(&c);"),
        };
        std::fs::write(&built.source, text).unwrap();
        let sanitizers: &[&str] = if emitter == Emitter::C {
            &["address", "undefined"]
        } else {
            &[""]
        };
        for sanitizer in sanitizers {
            let mut compile = Command::new(if emitter == Emitter::C { "cc" } else { "rustc" });
            if emitter == Emitter::C {
                compile.args([
                    "-std=c11",
                    "-O1",
                    "-w",
                    "-g",
                    "-fno-sanitize-recover=all",
                    &format!("-fsanitize={sanitizer}"),
                ]);
            } else {
                compile.args(["--edition", "2021", "-O", "-Awarnings"]);
            }
            let compile = compile
                .arg(&built.source)
                .arg("-o")
                .arg(&built.binary)
                .output()
                .unwrap();
            assert!(
                compile.status.success(),
                "{}",
                String::from_utf8_lossy(&compile.stderr)
            );
            let run = Command::new(&built.binary)
                .current_dir(&cwd)
                .env("OTHER_CWD", &other)
                .output()
                .unwrap();
            assert!(
                run.status.success(),
                "{}",
                String::from_utf8_lossy(&run.stderr)
            );
        }
    }
}

#[test]
fn integer_parsing_and_formatting_need_only_the_result_allocation() {
    let (files, tables) = checked(&["test \"empty\" {}".into()]);
    let p = lower(&files, &tables).unwrap();
    let mut text = emit_c::emit(&p, false).replace(
        "int main(int argc, char **argv)",
        "int fixture_main(int argc, char **argv)",
    );
    text.push_str(r#"
int main(void) {
    lsr_buf text = {.ptr=(uint8_t*)"18446744073709551615",.len=20};
    lsr_alloc_count=0;
    for (unsigned i=0;i<1000;i++) {
        __int128 n=0;
        if (!lsr_parse_int(&text, 0, (__int128)18446744073709551615ULL, &n) || n != (__int128)18446744073709551615ULL) return 1;
    }
    if (lsr_alloc_count) return 2;
    lsr_buf out=lsr_unsigned_text(UINT64_MAX);
    if (!eq_buf(&text,&out) || lsr_alloc_count!=1) return 3;
    drop_buf(&out); return 0;
}
"#);
    let dir = scratch("build9-int-alloc");
    let source = dir.join("alloc.c");
    let binary = dir.join("alloc");
    std::fs::write(&source, text).unwrap();
    let output = Command::new("cc")
        .args(["-std=c11", "-O2", "-w", "-DLSR_COUNT_ALLOC"])
        .arg(source)
        .arg("-lm")
        .arg("-o")
        .arg(&binary)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(Command::new(binary).status().unwrap().success());
}

#[test]
fn byte_storage_and_index_of_regressions() {
    for source in [
        include_str!("../../../../tests/native/build9_byte_storage.lsr"),
        include_str!("../../../../tests/native/build9_index_of.lsr"),
        include_str!("../../../../tests/native/build9_index_of_trap.lsr"),
        include_str!("../../../../tests/native/build9_directory_identity.lsr"),
        include_str!("../../../../tests/native/build9_enum_callbacks.lsr"),
        include_str!("../../../../tests/native/build9_sort_stability.lsr"),
        include_str!("../../../../tests/native/build9_fake_main.lsr"),
    ] {
        let (files, tables) = checked(&[source.into()]);
        for emitter in [Emitter::C, Emitter::Rust] {
            let dir = scratch(&format!("build9-storage-{}", emitter.name()));
            let built = build(&files, &tables, emitter, Mode::Tests, &dir)
                .unwrap_or_else(|_| panic!("fixture must build"));
            if emitter == Emitter::C && source.contains("inline, static") {
                // P51 normally materializes to_list. Inject the other valid buffer
                // representations at that boundary to exercise every leaf operation.
                let text = std::fs::read_to_string(&built.source).unwrap();
                let text = text
                    .lines()
                    .map(|line| {
                        if line.starts_with("lsr_buf x") && line.contains("= copy_buf(") {
                            line.replace("copy_buf(", "fixture_bytes(")
                        } else {
                            line.to_owned()
                        }
                    })
                    .collect::<Vec<_>>()
                    .join("\n");
                let text = text.replace("static void t_0(void)", r#"
static lsr_buf fixture_bytes(lsr_buf *src) {
    lsr_buf out = src->len <= 8 ? lsr_buf_lit((const char *)buf_data(src),src->len) : clone_buf(src);
    if ((src->len <= 8 && out.cap != UINT64_MAX) || (src->len > 8 && out.cap != 0)) abort();
    return out;
}
static void t_0(void)"#);
                std::fs::write(&built.source, text).unwrap();
                let output = Command::new("cc")
                    .args(["-std=c11", "-O1", "-w"])
                    .arg(&built.source)
                    .arg("-lm")
                    .arg("-o")
                    .arg(&built.binary)
                    .output()
                    .unwrap();
                assert!(
                    output.status.success(),
                    "{}",
                    String::from_utf8_lossy(&output.stderr)
                );
            }
            for (i, name) in built.tests.iter().enumerate() {
                let got = run_test(&built.binary, i);
                let expected = if source.contains("// Pilot: trap") {
                    "trap"
                } else {
                    "passed"
                };
                assert_eq!(got.status, expected, "{name}: {:?}", got.message);
                if expected == "trap" {
                    assert_eq!(got.code.as_deref(), Some("E_INDEX_OUT_OF_RANGE"));
                }
            }
            if emitter == Emitter::C {
                assert_c_sanitizers(&built, &dir);
                if source.contains("inline, static") {
                    // Keep each's argument read even when the pure callback is
                    // a no-op; optimizing it away would hide the old invalid load.
                    assert_c_sanitizers_at_opt(&built, &dir, "-O0");
                }
            }
        }
    }
}

#[test]
fn fake_main_uses_receiver_authority_and_host_receivers_trap() {
    let source = include_str!("../../../../tests/native/build9_fake_main.lsr");
    for (label, source, expected) in [
        ("fake", source.to_owned(), None),
        ("host-output", "fn main(caps: Caps) { caps.console.print(\"before\")\n let _ = caps.console.output() }".into(), Some("E_UNSUPPORTED")),
        ("host-fs", "fn main(caps: Caps) { let _ = caps.fs.write_dir(\".\") }".into(), Some("E_UNSUPPORTED")),
    ] {
        let (files, tables) = checked(&[source]);
        for emitter in [Emitter::C, Emitter::Rust] {
            let dir = scratch(&format!("build9-{label}-{}", emitter.name()));
            let built = build(&files, &tables, emitter, Mode::Main, &dir)
                .unwrap_or_else(|_| panic!("{label} must build"));
            let run = Command::new(&built.binary).output().unwrap();
            if emitter == Emitter::C { assert_main_sanitizers(&built, &dir, &run); }
            if let Some(code) = expected {
                assert!(!run.status.success());
                assert!(String::from_utf8_lossy(&run.stderr).contains(code));
                if label == "host-output" { assert_eq!(run.stdout, b"before"); }
            } else { assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr)); }
        }
    }
}

#[test]
fn callback_source_growth_is_linear_for_static_and_dynamic_targets() {
    for dynamic in [false, true] {
        for n in [10, 40] {
            let mut source = String::new();
            for i in 0..n {
                source.push_str(&format!("fn p{i}(x: i53) -> bool {{ x > {i} }}\n"));
            }
            for i in 0..n {
                let target = if dynamic {
                    format!("if xs.is_empty() {{ p0 }} else {{ p{i} }}")
                } else {
                    format!("p{i}")
                };
                source.push_str(&format!("test \"t{i}\" {{ let xs = [1, 50, 3]\n let f = {target}\n assert xs.filter({}).len() <= 3 }}\n", if dynamic { "f".into() } else { format!("p{i}") }));
            }
            let (files, tables) = checked(&[source]);
            let p = lower(&files, &tables).unwrap();
            assert_eq!(p.callback_sets.len(), usize::from(dynamic));
            for emitter in [Emitter::C, Emitter::Rust] {
                let dir = scratch(&format!("build9-growth-{dynamic}-{n}-{}", emitter.name()));
                let built = build(&files, &tables, emitter, Mode::Tests, &dir)
                    .unwrap_or_else(|_| panic!("callback fixture must build"));
                let text = std::fs::read_to_string(&built.source).unwrap();
                let loops = text
                    .matches(if emitter == Emitter::C {
                        "for (uint64_t index"
                    } else {
                        ".iter().cloned().filter("
                    })
                    .count();
                assert_eq!(loops, n, "one loop per call site");
                for i in 0..n {
                    assert_eq!(run_test(&built.binary, i).status, "passed");
                }
                eprintln!(
                    "callbacks dynamic={dynamic} n={n} {}: {} bytes, {loops} loops, {:?}",
                    emitter.name(),
                    text.len(),
                    built.phases
                );
            }
        }
    }
}

#[test]
fn sorting_has_a_time_and_scratch_allocation_budget() {
    let source = r#"
fn order(a: u64, b: u64) -> Ordering {
  if a < b { Ordering.Less } else if a > b { Ordering.Greater } else { Ordering.Equal }
}
fn data() -> List<u64> {
  let mut xs: List<u64> = []
  let mut seed: u64 = 12345
  for i in 0..200000 {
    seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407)
    xs.push(seed)
  }
  xs
}
fn ordered(xs: List<u64>) {
  for i in 1..xs.len() { assert xs[i-1] <= xs[i] }
}
test "sort 200000" { let mut xs = data()
  xs.sort()
  ordered(xs) }
test "sort_by 200000" { let mut xs = data()
  xs.sort_by(order)
  ordered(xs) }
"#;
    let (files, tables) = checked(&[source.into()]);
    for emitter in [Emitter::C, Emitter::Rust] {
        let dir = scratch(&format!("build9-sort-budget-{}", emitter.name()));
        let built = build(&files, &tables, emitter, Mode::Tests, &dir)
            .unwrap_or_else(|_| panic!("sort fixture must build"));
        for i in 0..built.tests.len() {
            let started = Instant::now();
            // Measure this child's CPU, not time waiting for concurrent system
            // compilers. wait4 also keeps the recorded PID available for cleanup.
            let run = Command::new("python3")
                .args([
                    "-c",
                    r#"
import os, signal, sys, time
pid = os.fork()
if pid == 0:
    os.execv(sys.argv[1], sys.argv[1:])
deadline = time.monotonic() + 30
while True:
    done, status, usage = os.wait4(pid, os.WNOHANG)
    if done:
        if status: sys.exit("sort child failed: " + str(status))
        print(usage.ru_utime + usage.ru_stime)
        break
    if time.monotonic() > deadline:
        os.kill(pid, signal.SIGKILL)
        os.waitpid(pid, 0)
        sys.exit("sort child exceeded 30s wall guard")
    time.sleep(0.01)
"#,
                ])
                .arg(&built.binary)
                .arg(i.to_string())
                .output()
                .unwrap();
            assert!(
                run.status.success(),
                "{}",
                String::from_utf8_lossy(&run.stderr)
            );
            let cpu: f64 = String::from_utf8(run.stdout)
                .unwrap()
                .trim()
                .parse()
                .unwrap();
            assert!(
                cpu <= 3.0,
                "{} {} exceeded 3 CPU seconds: {cpu}",
                emitter.name(),
                built.tests[i]
            );
            eprintln!(
                "{} {}: {cpu:.4}s CPU, {:?} wall",
                emitter.name(),
                built.tests[i],
                started.elapsed()
            );
        }
        if emitter == Emitter::C {
            assert_c_sanitizers(&built, &dir);
            // Both sorting entry points use the same runtime merge. Pin its
            // stable ties, comparison bound, and single scratch allocation.
            let mut text = std::fs::read_to_string(&built.source).unwrap().replace(
                "int main(int argc, char **argv)",
                "int fixture_main(int argc, char **argv)",
            );
            text.push_str(r#"
typedef struct { uint64_t key, serial; } sort_item;
int main(void) {
    const uint64_t n=200000;
    sort_item *data=malloc(n*sizeof(*data));
    for (uint64_t i=0;i<n;i++) data[i]=(sort_item){(n-i)%128,i};
    lsr_alloc_count=0; uint64_t comparisons=0;
    LSR_STABLE_SORT(sort_item, data, n, (++comparisons, lsr_cmp(left->key,right->key)));
    if (lsr_alloc_count!=1 || comparisons>n*18) return 1;
    for (uint64_t i=1;i<n;i++) if (data[i-1].key>data[i].key ||
        (data[i-1].key==data[i].key && data[i-1].serial>data[i].serial)) return 2;
    fprintf(stderr,"merge scratch=%llu comparisons=%llu\n",(unsigned long long)lsr_alloc_count,(unsigned long long)comparisons);
    free(data); return 0;
}
"#);
            std::fs::write(&built.source, text).unwrap();
            let compile = Command::new("cc")
                .args(["-std=c11", "-O2", "-w", "-DLSR_COUNT_ALLOC"])
                .arg(&built.source)
                .arg("-lm")
                .arg("-o")
                .arg(&built.binary)
                .output()
                .unwrap();
            assert!(
                compile.status.success(),
                "{}",
                String::from_utf8_lossy(&compile.stderr)
            );
            assert!(Command::new(&built.binary).status().unwrap().success());
        }
    }
}

fn assert_main_sanitizers(built: &Built, dir: &Path, expected: &std::process::Output) {
    for sanitizer in ["address", "undefined"] {
        let binary = dir.join(format!("main-{sanitizer}"));
        let compile = Command::new("cc")
            .args([
                "-std=c11",
                "-O1",
                "-w",
                "-g",
                "-fno-sanitize-recover=all",
                "-fno-omit-frame-pointer",
                &format!("-fsanitize={sanitizer}"),
            ])
            .arg(&built.source)
            .arg("-lm")
            .arg("-o")
            .arg(&binary)
            .output()
            .unwrap();
        assert!(
            compile.status.success(),
            "{}",
            String::from_utf8_lossy(&compile.stderr)
        );
        let got = Command::new(binary).output().unwrap();
        assert_eq!(
            got.status.code(),
            expected.status.code(),
            "{sanitizer}: {}",
            String::from_utf8_lossy(&got.stderr)
        );
        assert_eq!(got.stdout, expected.stdout);
        let stderr = String::from_utf8_lossy(&got.stderr);
        assert!(
            !stderr.contains("Sanitizer") && !stderr.contains("runtime error:"),
            "{stderr}"
        );
    }
}
