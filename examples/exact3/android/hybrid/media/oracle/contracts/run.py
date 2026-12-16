"""Additional observations of tests that also exercise source or link contracts."""
from collections import Counter
import hashlib
import json
import os
from pathlib import Path
import re
import sys

sys.path.insert(0, str(Path.cwd() / "oracle"))
import check as c

HERE = c.ROOT / "media/oracle/contracts"
WORK = c.WORK / "contracts"
WORK.mkdir(exist_ok=True)
TRACE = WORK / "trace"
CASES = {
    "video": ["audio_and_video_controls_", "non_video_plan_"],
    "transforms_href": ["plain_plan_emits_"],
    "vectors": ["non_vector_plan_"],
    "image_placeholder": ["transparent_unloaded_image_"],
}


def observe():
    tree = c.workspace()
    tests = tree / "android/hybrid/tests"
    body = (HERE / "observe.rs").read_text()
    for name, prefixes in CASES.items():
        src = (tests / (name + ".rs")).read_text()
        for prefix in prefixes:
            start = src.index("#[test]\nfn " + prefix)
            part = src[start:src.index("\n}", start) + 2]
            part = part.replace(".find(", ".lookup(").replace(".contains(", ".has(")
            part = part.replace(".lines().count()", ".line_count()")
            part = part.replace("contract::compile(", "compiled!(")
            part = re.sub(r'(root.join\("[^"]+"\))\.is_file\(\)', r'probe_path(\1)', part)
            body += "\n" + part + "\n"
    (tests / "ah_queries.rs").write_text(body)
    TRACE.unlink(missing_ok=True)
    env = dict(os.environ, RUSTFLAGS=c.FLAGS, RUST_TEST_THREADS="1", AH_QUERIES=str(TRACE))
    out = c.run(["cargo", "test", "--offline", "--locked", "-p", "exact-android",
                 *c.FEATURES, "--test", "ah_queries"], tree, env=env)
    c.release_workspace()
    print(out)
    assert "5 passed; 0 failed" in out


def queries():
    with TRACE.open("rb") as f:
        while line := f.readline():
            case, op, n, m, want = line.decode().split()
            yield case, op, f.read(int(n)), f.read(int(m)), int(want)


def providers():
    vendor = c.ROOT / "media/vendor"
    src = (c.ROOT / "vendor/base/text.lsrk").read_text()
    # These private functions normally share a much larger core-link join.
    # Select complete definitions without altering their bodies.
    for module, names in [
        ("../base/ascii", ["base_ascii_byte", "base_ascii_eq"]),
        ("common", ["cp_display_equal", "cp_display_direct"]),
        ("promotions", ["cp_display_string"]),
        ("grid", ["cl_eq"]),
        ("paint_values", ["cl_trim", "cl_active"]),
        ("nodes", ["cl_gesture", "cl_node_flag"]),
    ]:
        body = (vendor / "core-link" / (module + ".lsrk")).read_text()
        if module == "common":
            src += "\n" + next(l for l in body.splitlines() if l.startswith("const CP_DISPLAY_NONE:")) + "\n"
        for name in names:
            match = re.search(r"^(?:pub )?fn " + name + r"\(.*\n(?:\t.*\n)+", body, re.M)
            assert match, name
            src += "\n" + match[0]
    return src + "\n" + (vendor / "core-link/predicates.lsrk").read_text()


def program():
    corpus = bytearray()
    inputs = []
    tests = {}
    counts = Counter()

    def span(data):
        at = corpus.find(data)
        if at < 0:
            at = len(corpus)
            corpus.extend(data)
        return at, len(data)

    for case, op, data, arg, want in queries():
        counts[op] += 1
        a, n = span(data)
        b, m = span(arg)
        inputs.append([case, op, a, n, b, m, want])
        text = f"AH_INPUT.tail({a}).take({n})"
        needle = f"AH_INPUT.tail({b}).take({m})"
        if op == "plan":
            refused = f"ah_query_plan(data:{text},pool:{needle})!={want}"
        elif op == "lines":
            refused = f"ah_query_lines({text})!={want}"
        else:
            expr = f"base_find(s:{text},needle:{needle},start:0)"
            if op == "find":
                refused = f"{expr}!={want}"
            else:
                assert op == "contains"
                refused = f"{expr}<0" if want else f"{expr}>=0"
        tests.setdefault(case, []).append("\tif " + refused + ": return false")
    assert len(tests) == 5 and counts["plan"] >= 9
    src = providers() + "\n" + (HERE / "queries.lsrk").read_text() + "\n"
    src += c.literal("INPUT", corpus)
    for case, checks in tests.items():
        src += f"\n@export_abi\npub fn test_ah_{case}() -> bool:\n\tfacets fuel\n"
        src += "\n".join(checks) + "\n\treturn true\n"
    summary = dict(sha256=hashlib.sha256(corpus).hexdigest(), bytes=len(corpus), counts=counts)
    rows = json.dumps(summary, sort_keys=True) + "\n"
    rows += "".join(json.dumps(r) + "\n" for r in inputs)
    (WORK / "observations.jsonl").write_text(rows)
    (WORK / "queries.lsrk").write_text(src)
    return summary, tests


def wasm(tests):
    # Compile each edited function beside the original. Give it its own
    # export with the same observations and require a clean false result.
    faults = [
        ("audio_", "ah_query_plan", "result|16", "result|0"),
        ("audio_", "ah_query_plan", "code[1]!=0", "code[1]==0"),
        ("plain_", "ah_query_plan", "and not gesture", "and gesture"),
        ("plain_", "ah_query_plan", "href[0]!=47", "href[0]==47"),
        ("non_video_", "ah_query_lines", "count: i64=0", "count: i64=1"),
        ("transparent_", "base_find", "if same: return as_i64(i)", "if same: return -1"),
    ]
    src = (WORK / "queries.lsrk").read_text()
    for i, (prefix, name, old, new) in enumerate(faults):
        body = re.search(r"^fn " + name + r"\(.*\n(?:\t.*\n)+", src, re.M)
        if not body:
            body = re.search(r"^pub fn " + name + r"\(.*\n(?:\t.*\n)+", src, re.M)
        assert body and body[0].count(old) == 1
        impl = body[0].replace(old, new).replace(name, f"ah_edit_{i}")
        case, = [k for k in tests if k.startswith(prefix)]
        test = "\n".join(tests[case]).replace(name, f"ah_edit_{i}")
        src += f"\n{impl}\n@export_abi\npub fn test_ah_fault_{i}() -> bool:\n\tfacets fuel\n{test}\n\treturn true\n"
    (WORK / "edited.lsrk").write_text(src)
    out = c.run([c.LASER, "build", "edited.lsrk", "--target=wasm32", "--release",
                 "--lean", "--wasm-ld-arg=-zstack-size=1048576", "-o", "queries.wasm"], WORK)
    approved, total = map(int, re.search(r"LEAN (\d+)/(\d+)", out).groups())
    c.run(["node", str(HERE / "check.js"), str(len(tests)), str(len(faults))], WORK)
    return dict(approved=approved, residual=total-approved, passed=len(tests), refused=faults)


def replay():
    summary, tests = program()
    cmd = [c.LASER, "test", "queries.lsrk", "--pilot-fuel", "500000000"]
    out = c.run(cmd, WORK, stderr=-2)
    print(out)
    assert "5/5 passed" in out and "Native -O3 == ASan/UBSan == Pilot" in out
    assert (HERE / "observations.jsonl").read_bytes() == (WORK / "observations.jsonl").read_bytes()
    summary.update(wasm=wasm(tests), cases={k: len(v) for k,v in tests.items()}, arms=3, commands=c.LOG)
    (WORK / "result.json").write_text(json.dumps(summary, indent=2) + "\n")


if __name__ == "__main__":
    if "--replay" not in sys.argv:
        observe()
    replay()
