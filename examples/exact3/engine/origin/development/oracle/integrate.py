"""Link only in the private workspace. The unmodified tests must actually reach K."""
import os
import re
import shutil
from pathlib import Path


def install(work, crate, oracle, source):
    constants = re.findall(r"^const (EOD_\w+): u32=(\d+)$", source, re.M)
    assert len(constants) == len(set(value for _, value in constants))
    (work / "requests.rs").write_text("".join(
        f"const {name}: u32 = {value};\n" for name, value in constants))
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
    code, count = re.subn(r'^pub fn (eod_\w+)\([^\n]*\n(?:    [^\n]*\n)*?    LaserError::from_status\(st\)\?;',
                          mark, bindings.read_text(), flags=re.M)
    assert count > 0
    bindings.write_text(code)
    adapter = oracle / "adapter"
    shutil.copyfile(adapter / "lib.rs", crate / "src/lib.rs")
    shutil.copyfile(adapter / "build.rs", crate / "build.rs")


def integrate(work, tree, crate, oracle, source, cargo, data, run):
    install(work, crate, oracle, source)
    results = {}
    ref = Path(os.environ["RUST_TREE"])
    for label, package in (("crate", "exact-engine-origin-development"),
                           ("dependent", "exact-session"), ("oracle", None)):
        directory = work / ("calls_" + label)
        if directory.exists():
            shutil.rmtree(directory)
        directory.mkdir()
        os.environ["EOD_CALLS"] = str(directory)
        prepare = []
        if label == "dependent":
            # Exact3's session unit snapshots this executable in the tests.
            for args in (["cargo", "build", "--offline", "--locked", "-p", "exact-cli", "--bins"],
                         ["cargo", "test", "--offline", "--locked", "-p", package, "--no-run"]):
                run(*args, cwd=tree)
                prepare.append(" ".join(args))
            os.environ["EXACT_SESSION_TEST_PREBUILT"] = "1"
            os.environ["RUST_TEST_THREADS"] = "2"
        if package:
            tests = crate / "tests" if label == "crate" else tree / "session/tests"
            for path in tests.rglob("*.rs"):
                assert path.read_bytes() == (ref / path.relative_to(tree)).read_bytes()
            args = ["cargo", "test", "--offline", "--locked", "--no-fail-fast", "-p", package]
            log = run(*args, cwd=tree)
            rows = re.findall(r'test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored', log)
            assert rows and all(int(r[1]) == 0 for r in rows)
            result = dict(passed=sum(int(r[0]) for r in rows), ignored=sum(int(r[2]) for r in rows))
            assert result["passed"] >= 5
        else:
            args = cargo
            log = run(*args, cwd=tree)
            assert log == data, "linked answers differ from the Rust reference"
            result = dict(matched_rows=len(log.splitlines()))
        (work / (label + ".log")).write_text(log)
        calls = sorted(p.name for p in directory.iterdir())
        assert "eod_open_next" in calls and "eod_inner" in calls, (label, calls)
        if label != "dependent":
            assert "eod_compare" in calls and "eod_trace_next" in calls
        if label == "oracle":
            expected = set(re.findall(r'@export_abi\npub fn (eod_\w+)', source))
            assert set(calls) == expected, (calls, expected)
        results[label] = dict(command=" ".join(args), completed_native_calls=calls, **result)
        if prepare:
            results[label].update(prepare=prepare, EXACT_SESSION_TEST_PREBUILT=1, RUST_TEST_THREADS=2)
        print(label, result, calls, flush=True)
        del os.environ["EOD_CALLS"]
    return results
