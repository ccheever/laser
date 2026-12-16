"""Trace pinned Rust source assertions, then compare their observations in K."""
from pathlib import Path
import hashlib
import json
import os
import re
import subprocess
import sys

here = Path(__file__).resolve().parent
root = Path(os.environ["RUST_TREE"]).resolve() / "android/hybrid"
work = Path(os.environ["TMPDIR"]).resolve() / "contracts"
work.mkdir(parents=True, exist_ok=True)
cases = {
    "http_transport": "android_http_settlement_redaction_and_handle_registration_contracts_hold",
    "deadlines": "android_deadline_wake_source_contracts_p9_selection_and_line_caps_hold",
}


def run(args, **kw):
    return subprocess.check_output(args, cwd=work, text=True, **kw)


def literal(b):
    return 'b"' + ''.join(f'\\x{i:02x}' for i in b) + '"'


def digest(b):
    return hashlib.sha256(b).hexdigest()


def capture(suite, case, refresh):
    test = (root / "tests" / (suite + ".rs")).read_text()
    start = test.index("fn " + case + "()")
    body = test[start:test.index("\n}", start)+2]
    # Keep loops, literal needles, ordering and assertions in Rust.
    body = body.replace("std::fs::read_to_string(", "read_source(")
    body = body.replace(".lines().count()", ".line_count()")
    body = body.replace("jvm_test.is_file()", "regular(&jvm_test)")
    body = body.replace("hybrid_root()", 'PathBuf::from(env!("CARGO_MANIFEST_DIR"))')
    rust = (here / "trace.rs").read_text() + "\n" + body + "\nfn main() {" + case + "();}\n"
    (work / "record.rs").write_text(rust)
    run(["rustc", "--edition=2021", "-Awarnings", "record.rs", "-o", "record"],
        env=dict(os.environ, CARGO_MANIFEST_DIR=str(root)))
    trace = run(["./record"])
    path = here / (suite + ".tsv")
    if refresh:
        path.write_text(trace)
    assert path.read_text() == trace, "changed observations in " + suite
    return trace, digest(test.encode())


def generate(refresh=False):
    files = {}
    code = []
    summary = {}
    for suite, case in cases.items():
        trace, reference = capture(suite, case, refresh)
        seen = {}
        checks = ["@export_abi", f"pub fn test_ah_source_{suite}() -> bool:", "\tfacets fuel"]
        for row in trace.splitlines():
            kind, path, result, needle = row.split("\t")
            if kind == "file":
                mode = (root / path).stat().st_mode & 0xf000
                assert result == "1"
                checks.append(f"\tif not ah_source_regular(mode: {mode}): return false")
                seen[path] = dict(file_type=mode)
                continue
            data = (root / path).read_bytes()
            seen[path] = digest(data)
            if path not in files:
                files[path] = "AH_SOURCE_" + str(len(files))
                code.append(f"const {files[path]}: Slice[u8]={literal(data)}")
            text = files[path]
            if kind == "lines":
                call = f"ah_source_lines(text: {text})"
            else:
                assert kind == "find"
                call = f"ah_source_find(text: {text},query: {literal(needle.encode())})"
            checks.append(f"\tif {call}!={result}: return false")
        assert len(checks)>3
        checks.append("\treturn true")
        code.extend(checks)
        summary[suite] = dict(case=case, rust=reference, files=seen,
                              observations=len(trace.splitlines()), queries=len(checks)-4)
    code.append((here/"boundaries.lsrk").read_text())
    (work / "tests.inc").write_text("\n".join(code)+"\n")
    return summary


if __name__ == "__main__":
    print(json.dumps(generate("--record" in sys.argv), indent=2))
