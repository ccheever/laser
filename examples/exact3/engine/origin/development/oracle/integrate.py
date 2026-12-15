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


# The ordered return trace observes each successful FFI call. Large byte
# windows contribute their lengths and result, never process addresses.
arguments = {
    "eo_for_admitted_plan": "facts",
    "eo_select": "(facts, links)",
    "eod_compiled_with_application": "authored",
    "eod_open_next": "(request, ok, accounts)",
    "eod_inner": "request",
    "eod_compare": "(running.len(), again.len())",
    "eod_compare_next": "(running, again, equal)",
    "eod_text": "(request, &dst[..out_ret as usize])",
    "eod_viewport": "words",
    "eod_trace_next": "(request, ok)",
}


def mark(m):
    name = m[1]
    return m[0] + '''
    static HIT: std::sync::Once = std::sync::Once::new();
    HIT.call_once(|| {
        if let Some(path) = std::env::var_os("EOD_CALLS") {
            std::fs::write(std::path::PathBuf::from(path).join("FUNCTION"), []).unwrap();
        }
    });
    if let Some(path) = std::env::var_os("EOD_TRACE") {
        use std::io::Write;
        let mut file = std::fs::OpenOptions::new().create(true).append(true).open(path).unwrap();
        writeln!(file, "FUNCTION\\t{:?}\\t{:?}", ARGUMENTS, out_ret).unwrap();
    }'''.replace("FUNCTION", name).replace("ARGUMENTS", arguments.get(name, "()"))


def instrument(bindings):
    code, count = re.subn(r'^pub fn (eod_\w+|eo_for_admitted_plan|eo_select)\([^\n]*\n(?:    [^\n]*\n)*?    LaserError::from_status\(st\)\?;',
                          mark, bindings, flags=re.M)
    expected = re.findall(r'^pub fn (eod_\w+|eo_for_admitted_plan|eo_select)\(', bindings, re.M)
    assert count and count == len(expected), (count, expected)
    return code


def install(work, crate, oracle, source):
    requests(work, source)
    bindings = work / "development.rs"
    bindings.write_text(instrument(bindings.read_text()))
    adapter = oracle / "adapter"
    # Observe the actual argument to origin. The core's viewport_sample is
    # independent of the private viewport stored by Collecting.
    lib = (adapter / "lib.rs").read_text()
    viewport = re.search(r'Collecting::opened_selected\(\s+selection.unwrap\(\),\s+session,\s+(Viewport \{[^}]+\})', lib)[1]
    lib = lib.replace(viewport, "observe(" + viewport + ")")
    lib += '''
fn observe(v: Viewport) -> Viewport {
    if let Some(bits) = std::env::var_os("EOD_VIEWPORT") {
        let supplied = format!("{} {} {}", v.width.to_bits(), v.height.to_bits(), v.font.to_bits());
        assert_eq!(supplied, bits.to_str().unwrap(), "viewport handed to origin");
    }
    v
}
'''
    (crate / "src/lib.rs").write_text(lib)
    shutil.copyfile(adapter / "compare.rs", crate / "src/compare.rs")
    shutil.copyfile(adapter / "build.rs", crate / "build.rs")


def browser_path():
    for name in ("google-chrome", "chromium", "chromium-browser"):
        if shutil.which(name):
            return shutil.which(name)
    home = Path.home()
    mac = Path(home.anchor) / "Applications/Google Chrome.app/Contents/MacOS/Google Chrome"
    if mac.is_file():
        return str(mac)
    for cache in (home / ".cache", home / "Library/Caches"):
        for shell in ("chrome-headless-shell", "headless_shell"):
            paths = sorted((cache / "ms-playwright").glob("chromium_headless_shell-*/*/" + shell))
            if paths:
                return str(paths[-1])


def session_results(log):
    return sorted(re.findall(r"^test (\S+) \.\.\. (ok|FAILED|ignored).*?$", log, re.M))


def integrate(work, tree, crate, oracle, source, cargo, data, run):
    results = {}
    viewport, = [row.split("\t")[1:] for row in data.splitlines() if row.startswith("viewport\t")]
    os.environ["EOD_VIEWPORT"] = " ".join(viewport)
    trace = work / "calls.tsv"
    trace.unlink(missing_ok=True)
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
            short = Path(os.environ.get("EOD_SESSION_TMP", work.parent / "tmp"))
            short.mkdir(exist_ok=True)
            os.environ["TMPDIR"] = str(short)
            if not (tree / "node_modules/playwright-core").exists():
                browser = browser_path()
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
            os.environ["EOD_TRACE"] = str(trace)
            log = run(*args, cwd=tree)
            del os.environ["EOD_TRACE"]
            assert trace.read_bytes() == (oracle / "calls.tsv").read_bytes(), "ordered native calls differ"
            assert log == data, "linked answers differ from the Rust reference"
            result = dict(matched_rows=len(log.splitlines()), native_returns=len(trace.read_text().splitlines()),
                          calls_sha256=hashlib.sha256(trace.read_bytes()).hexdigest(), viewport_bits=viewport)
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
            expected.update(("eo_for_admitted_plan", "eo_select"))
            assert set(calls) == expected, (calls, expected)
    results["same_session_failures"] = results["stock"]["failures"] == results["dependent"]["failures"]
    a, b = [session_results((work / (label + ".log")).read_text()) for label in ("stock", "dependent")]
    results["same_session_results"] = bool(a) and a == b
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
