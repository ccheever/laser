//! @ref LLP 0043.026.000#decision-tests — exact entry identities and failure accounting.
use super::{LASER, Trial};
use std::process::Command;

fn inspect(t: &Trial, args: &[&str], status: i32, assertions: &str) {
    let out = Command::new(LASER)
        .current_dir(&t.0)
        .arg("test")
        .args(args)
        .arg("--json")
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(status), "{out:?}");
    assert!(out.stderr.is_empty(), "{out:?}");
    std::fs::write(t.0.join("report.json"), out.stdout).unwrap();
    t.write(
        "check.cjs",
        &format!(
            r#"
const a=require('node:assert/strict'), r=require('./report.json'), e=r.entries
a.equal(r.ok,{})
a.equal(r.test_report_version,2)
a.equal(r.entry_errors,e.filter(x=>x.status!=='complete').length)
for(const key of ['passed','failed'])
 a.equal(r[key],e.flatMap(x=>x.tests).filter(x=>x.status===key).length)
{assertions}"#,
            status == 0
        ),
    );
    t.run("node", &["check.cjs"], true);
}

#[test]
fn reports_include_every_file_and_error_in_order() {
    let t = Trial::new("roots");
    t.write("first.lsrk", "fn test_a()->bool:\n  return true\n");
    t.write("last.lsrk", "pub fn test_a()->i32:\n  return 0\n");
    t.write("bad.lsrk", "pub fn test_a()->bool:\n  return false\n");
    t.write("empty.lsrk", "pub fn helper()->bool:\n  return true\n");
    t.write(
        "param.lsrk",
        "fn test_misnamed(x:u32)->u32:\n  return x\npub fn test_ok()->bool:\n  return true\n",
    );
    t.write("float.lsrk", "pub fn test_wrong()->f32:\n  return 1.0\n");
    let target = format!("--target=native{}", usize::BITS);
    inspect(
        &t,
        &[
            ".",
            &target,
            "first.lsrk",
            "bad.lsrk",
            "missing\".lsrk",
            "param.lsrk",
            "empty.lsrk",
            "float.lsrk",
            "last.lsrk",
        ],
        1,
        r#"
a.deepEqual(e.map(x=>x.path),['.','first.lsrk','bad.lsrk','missing".lsrk','param.lsrk','empty.lsrk','float.lsrk','last.lsrk'])
a.equal(r.entry_errors,5)
a.equal(r.passed,2)
a.equal(r.failed,1)
a.equal(r.failures[0].path,'bad.lsrk')
a.equal(r.failures[0].test,'test_a')
a.match(e[4].error,/test_misnamed/)
a.deepEqual(e[4].tests.map(t=>t.status),['not_run','not_run'])
a.match(e[5].error,/no zero-arg/)
a.match(e[6].error,/bool or integer/)
a.equal(e[7].status,'complete')"#,
    );
    inspect(
        &t,
        &["param.lsrk", "empty.lsrk"],
        1,
        "a.equal(r.entry_errors,2);a.equal(r.failed,0)",
    );
    inspect(
        &t,
        &["first.lsrk", "last.lsrk"],
        0,
        "a.equal(r.passed,2);a.equal(e.length,2)",
    );
}

#[test]
fn imported_calls_never_substitute_for_running_a_provider() {
    let t = Trial::new("provider");
    t.write(
        "provider.lsrk",
        "pub fn test_one()->bool:\n  return false\n",
    );
    t.write("app.lsrk","from \"provider.lsrk\" import test_one\npub fn test_root()->bool:\n  if false: return test_one()\n  return true\n");
    t.write(
        "unused.lsrk",
        "from \"provider.lsrk\" import test_one\npub fn test_root()->bool:\n  return true\n",
    );
    inspect(
        &t,
        &["app.lsrk", "unused.lsrk", "provider.lsrk"],
        1,
        r#"
a.deepEqual(e[0].imported_tests,['provider::test_one'])
a.deepEqual(e[0].tests,[{name:'test_root',status:'passed'}])
a.match(e[1].error,/LSR0202/)
a.deepEqual(e[2].tests,[{name:'test_one',status:'failed'}])
a.equal(r.failed,1)"#,
    );
    t.write(
        "live.lsrk",
        "from \"provider.lsrk\" import test_one\npub fn test_root()->bool:\n  return test_one()\n",
    );
    inspect(
        &t,
        &["live.lsrk", "provider.lsrk"],
        1,
        "a.deepEqual(r.failures.map(x=>x.test),['test_root','test_one'])",
    );
}

#[test]
fn duplicate_paths_and_bad_options_are_usage_errors() {
    let t = Trial::new("options");
    t.write("file.lsrk", "pub fn test_good()->bool:\n  return true\n");
    for args in [
        vec![],
        vec!["file.lsrk", "./file.lsrk"],
        vec!["file.lsrk", "--other"],
        vec!["file.lsrk", "--native-timeout-ms=0"],
        vec!["--native-timeout-ms", "file.lsrk"],
        vec!["file.lsrk", "--pilot-fuel=1", "--pilot-fuel", "3"],
    ] {
        let out = Command::new(LASER)
            .current_dir(&t.0)
            .arg("test")
            .args(&args)
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(2), "{args:?} {out:?}");
    }
}

#[test]
fn trap_and_limited_fuel_preserve_the_next_test() {
    let t = Trial::new("fuel_roots");
    t.write("a.lsrk","fn one()->bool:\n  return true\nfn next()->bool:\n  return one()\npub fn test_limit()->bool:\n  return next()\npub fn test_one()->bool:\n  return one()\n");
    t.write("b.lsrk","fn one()->bool:\n  return true\npub fn test_one()->bool:\n  return one()\nfn inc(x:u32)->u32:\n  return x+1\npub fn test_trap()->u32:\n  return inc(x:4294967295)\n");
    inspect(
        &t,
        &["--pilot-fuel", "1", "a.lsrk", "b.lsrk"],
        1,
        r#"
a.equal(r.fuel_exhausted,1)
a.equal(r.entry_errors,0)
a.equal(r.passed,2)
a.deepEqual(r.failures.map(x=>x.test),['test_limit','test_trap'])
a.match(r.failures[1]['native-o3'],/^test_trap 2 /)"#,
    );
}

#[test]
fn deadlines_invalidate_the_batch_and_clean_up_before_continuing() {
    let t = Trial::new("deadline");
    t.write("later.lsrk", "pub fn test_later()->bool:\n  return true\n");
    let scratch = t.0.join("temp");
    std::fs::create_dir(&scratch).unwrap();
    t.write("long.lsrk", "pub fn test_first()->bool:\n  return true\npub fn test_long()->bool:\n  facets fuel\n  var toggle=false\n  while true:\n    toggle=not toggle\n  return toggle\n");
    let out = Command::new(LASER)
        .current_dir(&t.0)
        .env("TMPDIR", &scratch)
        .args([
            "test",
            "--native-timeout-ms",
            "3000",
            "--pilot-fuel=128",
            "long.lsrk",
            "missing.lsrk",
            "later.lsrk",
            "--json",
        ])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert!(out.stderr.is_empty(), "{out:?}");
    let log = String::from_utf8(out.stdout).unwrap();
    assert!(
        log.contains("native test timeout after 3000 ms") && log.contains("\"entry_errors\":2"),
        "{log}"
    );
    assert!(
        log.contains("\"passed\":1,\"failed\":0")
            && log.contains("\"name\":\"test_later\",\"status\":\"passed\"")
            && log.matches("\"status\":\"invalidated\"").count() == 3,
        "{log}"
    );
    assert!(
        log.contains("\"path\":\"missing.lsrk\",\"status\":\"rejected\""),
        "{log}"
    );
    assert!(!std::fs::read_dir(scratch).unwrap().any(|e| {
        e.unwrap()
            .file_name()
            .to_string_lossy()
            .starts_with("laser_3arm")
    }));
}

#[test]
fn independent_siblings_and_widths() {
    let t = Trial::new("same");
    for (folder, val) in [("a", "true"), ("b", "false")] {
        std::fs::create_dir(t.0.join(folder)).unwrap();
        t.write(
            &format!("{folder}/provider.lsrk"),
            &format!("pub fn choice()->bool:\n  return {val}\n"),
        );
        t.write(&format!("{folder}/entry.lsrk"),"from \"provider.lsrk\" import choice\npub fn test_choice()->bool:\n  return choice()\n");
    }
    t.write("a/wide.lsrk","from \"provider.lsrk\" import choice\npub fn test_width()->usize:\n  if choice(): return 0\n  return 1\n");
    t.write("wide.lsrk", "pub fn test_width()->usize:\n  return 0\n");
    t.write(
        "plain.lsr",
        "pub fn test_choice() -> bool { return true }\n",
    );
    let target = format!("--target=native{}", usize::BITS);
    inspect(
        &t,
        &[
            "--std-dir=.",
            "a/entry.lsrk",
            "b/entry.lsrk",
            "plain.lsr",
            "wide.lsrk",
            "a/wide.lsrk",
            &target,
        ],
        1,
        &format!(
            r#"
a.equal(r.passed,3)
a.equal(r.failed,1)
a.equal(r.failures[0].path,'b/entry.lsrk')
a.equal(e[3].pointer_width,{})
a.equal(e[4].status,'rejected')
a.match(e[4].error,/usize/)"#,
            usize::BITS
        ),
    );
    let log = t.run(
        LASER,
        &["test", "b/entry.lsrk", "absent.lsrk", "plain.lsr"],
        false,
    );
    assert!(
        log.contains("FAIL test_choice")
            && log.contains("b/entry.lsrk")
            && log.contains("absent.lsrk")
            && log.contains("plain.lsr: 1/1 passed"),
        "{log}"
    );
}

#[cfg(unix)]
#[test]
fn aliases_and_unresolved_files_have_distinct_rules() {
    use std::os::unix::{ffi::OsStrExt, fs::symlink};
    let t = Trial::new("alias");
    t.write("file.lsrk", "fn test_ok()->bool:\n  return true\n");
    symlink("file.lsrk", t.0.join("alias.lsrk")).unwrap();
    symlink("absent", t.0.join("dangling.lsrk")).unwrap();
    for arg in [
        std::ffi::OsStr::new("alias.lsrk"),
        std::ffi::OsStr::from_bytes(b"bad\xff.lsrk"),
    ] {
        let out = Command::new(LASER)
            .current_dir(&t.0)
            .args(["test", "file.lsrk"])
            .arg(arg)
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(2), "{out:?}");
    }
    inspect(
        &t,
        &[
            "missing/a.lsrk",
            "missing/./a.lsrk",
            "dangling.lsrk",
            "file.lsrk",
        ],
        1,
        "a.equal(r.entry_errors,3);a.equal(r.passed,1);a.equal(e.length,4)",
    );
}
