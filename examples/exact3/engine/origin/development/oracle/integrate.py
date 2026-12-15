"""Link only in the private workspace. The unmodified tests must actually reach K."""
import hashlib
import json
import os
import re
import shutil
from pathlib import Path


def requests(work, source):
    constants = re.findall(r"^const (EOD_\w+): u32=(\d+)$", source, re.M)
    assert len(constants) == len(set(value for _, value in constants))
    (work / "requests.rs").write_text("".join(
        f"const {name}: u32 = {value};\n" for name, value in constants))


def install(work, crate, oracle, source):
    requests(work, source)
    # Mark each successful generated binding once per process, after native return.
    bindings = work / "development.rs"
    def mark(m):
        return m[0] + '''
    static HIT: std::sync::Once = std::sync::Once::new();
    HIT.call_once(|| {
        if let Some(path) = std::env::var_os("EOD_CALLS") {
            std::fs::write(std::path::PathBuf::from(path).join("FUNCTION"), []).unwrap();
        }
    });'''.replace("FUNCTION", m[1])
    code, count = re.subn(r'^pub fn (eod_\w+|eo_for_admitted_plan)\([^\n]*\n(?:    [^\n]*\n)*?    LaserError::from_status\(st\)\?;',
                          mark, bindings.read_text(), flags=re.M)
    assert count > 0
    bindings.write_text(code)
    adapter = oracle / "adapter"
    shutil.copyfile(adapter / "lib.rs", crate / "src/lib.rs")
    shutil.copyfile(adapter / "compare.rs", crate / "src/compare.rs")
    shutil.copyfile(adapter / "build.rs", crate / "build.rs")


def integrate(work, tree, crate, oracle, source, cargo, data, run):
    results = {}
    ref = Path(os.environ["RUST_TREE"])
    for label, package in (("stock", "exact-session"),
                           ("crate", "exact-engine-origin-development"),
                           ("dependent", "exact-session"), ("oracle", None)):
        if label == "crate":
            install(work, crate, oracle, source)
        directory = work / ("calls_" + label)
        if directory.exists():
            shutil.rmtree(directory)
        directory.mkdir()
        os.environ["EOD_CALLS"] = str(directory)
        prepare = []
        if package == "exact-session":
            # Exact3's session unit snapshots this executable in the tests.
            args = ["cargo", "build", "--offline", "--locked", "-p", "exact-cli", "--bins"]
            run(*args, cwd=tree)
            prepare.append(" ".join(args))
            os.environ["EXACT_SESSION_TEST_PREBUILT"] = "1"
            os.environ["RUST_TEST_THREADS"] = "2"
            # Keep room for the Unix socket suffix even under a deep build tree.
            short = work.parent / "tmp"
            short.mkdir(exist_ok=True)
            os.environ["TMPDIR"] = str(short)
            if not (tree / "node_modules/playwright-core").exists():
                browser = shutil.which("google-chrome") or shutil.which("chromium")
                if browser:
                    os.environ.setdefault("CHROME", browser)
        if package:
            args = ["cargo", "test", "--offline", "--locked", "-p", package,
                    "--no-run", "--message-format=json"]
            records = run(*args, cwd=tree)
            prepare.append(" ".join(args))
            links = linked_archives(records, work, label)
            tests = crate / "tests" if label == "crate" else tree / "session/tests"
            for path in tests.rglob("*.rs"):
                assert path.read_bytes() == (ref / path.relative_to(tree)).read_bytes()
            args = ["cargo", "test", "--offline", "--locked", "--no-fail-fast", "-p", package]
            status, log = run(*args, cwd=tree, capture_status=True)
            (work / (label + ".log")).write_text(log)
            result = summarize(log, status)
            result.update(prepare=prepare, linked_archives=links)
            if label == "crate":
                cases = re.findall(r"^#\[test\]\s+fn (\w+)", (tests / "compiled.rs").read_text(), re.M)
                assert cases and all(f"test {case} ... " in log for case in cases)
        else:
            args = cargo
            log = run(*args, cwd=tree)
            assert log == data, "linked answers differ from the Rust reference"
            result = dict(matched_rows=len(log.splitlines()))
            (work / (label + ".log")).write_text(log)
        calls = sorted(p.name for p in directory.iterdir())
        del os.environ["EOD_CALLS"]
        results[label] = dict(command=" ".join(args), completed_native_calls=calls, **result)
        if package == "exact-session":
            results[label].update(EXACT_SESSION_TEST_PREBUILT=1, RUST_TEST_THREADS=2,
                                  browser=Path(os.environ.get("CHROME", "playwright")).name)
        print(label, result, calls, flush=True)
        if label == "stock":
            assert not calls
            continue
        assert "eod_open_next" in calls and "eod_inner" in calls, (label, calls)
        if label != "dependent":
            assert "eod_compare" in calls and "eod_trace_next" in calls
        if label == "oracle":
            expected = set(re.findall(r'@export_abi\npub fn (eod_\w+)', source))
            expected.add("eo_for_admitted_plan")
            assert set(calls) == expected, (calls, expected)
    results["same_session_failures"] = results["stock"]["failures"] == results["dependent"]["failures"]
    return results


def linked_archives(records, work, label):
    # Cargo caches build script output independently of the generated Rust bindings.
    scripts = [obj for obj in map(json.loads, records.splitlines())
               if obj["reason"] == "build-script-executed" and "static=eod" in obj["linked_libs"]]
    if label == "stock":
        assert not scripts, scripts
        return []
    assert scripts and all(obj["linked_paths"] == ["native=" + str(work)] for obj in scripts), scripts
    digest = hashlib.sha256((work / "libeod.a").read_bytes()).hexdigest()
    return [dict(path="$WORK/libeod.a", sha256=digest)]


def summarize(log, status):
    # Filtered child invocations print their own summaries in some session tests.
    rows = re.findall(r'^test result: (?:ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored; '
                      r'0 measured; 0 filtered out;', log, re.M)
    names = sorted(set(re.findall(r'^test (\S+) \.\.\. FAILED$', log, re.M)))
    binaries = re.findall(r'^ +(?:Running (?:unittests|tests/)|Doc-tests )', log, re.M)
    assert rows and len(rows) == len(binaries), (rows, binaries)
    passed, failed, ignored = (sum(map(int, field)) for field in zip(*rows))
    assert passed and failed == len(names) and bool(status) == bool(failed)
    return dict(status=status, binaries=len(binaries), passed=passed, failed=failed, ignored=ignored, failures=names)
