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
