"""Rebuild the stock oracle, record its answers, then test and verify K."""
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import subprocess
import sys
from assemble import assemble, here, scratch
from workspace import prepare
from integrate import integrate
import line_cases

laser = os.environ["LASER"]
pin_file = Path(os.environ["KPORT"]) / "compiler-pin"
pin = pin_file.read_text().strip()
release = Path(os.environ["CARGO_TARGET_DIR"]) / "release"
oracle = here / "oracle"
evidence = here / "evidence.json"
commands = []


def run(*args, cwd=scratch, failure=False, env=None):
    cmd = list(map(str, args))
    shown = " ".join(cmd).replace(str(here), "$ENGINE").replace(str(scratch), "$TMPDIR")
    shown = shown.replace(laser, "$LASER")
    commands.append(shown)
    print(shown, flush=True)
    proc = subprocess.run(cmd, cwd=cwd, env=env, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    if bool(proc.returncode) != failure:
        print(proc.stdout[-5000:], file=sys.stderr)
        raise RuntimeError(f"unexpected exit {proc.returncode} from {shown}")
    return proc.stdout


def record():
    stock = prepare("stock")
    run("cargo", "build", "--release", "--offline", "--locked", "-p", "exact-text",
        "-p", "exact-text-tables", "-p", "exact-layout", cwd=stock)
    run("rustc", "--edition=2021", "-O", "-C", "panic=abort", "-C", "lto=thin", "-C", "codegen-units=1", "-L", f"dependency={release}/deps",
        "--extern", f"exact_text={release}/libexact_text.rlib",  "--extern", f"exact_text_tables={release}/libexact_text_tables.rlib", oracle / "record.rs", "-o", "record")
    lb = (stock / "text/engine/src/linebreak.rs").read_text()
    private = lb[:lb.index("#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]")]
    (scratch / "token_probe.rs").write_text(private + (oracle / "tokens.rs").read_text())
    (scratch / "schedule.rs").write_bytes((oracle / "schedule.rs").read_bytes())
    run("rustc", "--edition=2021", "-O", "-C", "panic=abort", "-C", "lto=thin", "-C", "codegen-units=1",
        "-L", f"dependency={release}/deps", "--extern", f"exact_text={release}/libexact_text.rlib",
        "--extern", f"exact_text_tables={release}/libexact_text_tables.rlib",
        "--extern", f"exact_layout={release}/libexact_layout.rlib", "schedule.rs", "-o", "schedule")
    lines = run("./record").splitlines() + run("./schedule").splitlines()
    return {name: int(n) for name, n in (line.split() for line in lines)}


def literal(data):
    return 'b"' + ''.join(f'\\x{x:02x}' for x in data) + '"'


def replay(source, counts):
    data = (scratch / "grapheme.bin").read_bytes()
    tests = source + "\n" + (oracle / "grapheme.lsrk").read_text()
    tests += ('\n@export_abi\nfn test_te_grapheme_vectors() -> bool:\n\tfacets no_gc, fuel\n'
              f'\treturn te_replay_graphemes(data: {literal(data)}, count: {counts["grapheme"]})\n')
    data = (scratch / "schedule.bin").read_bytes()
    tests += ('\n@export_abi\nfn test_te_schedule_vectors() -> bool:\n\tfacets no_gc, fuel\n'
              f'\treturn te_replay_schedule(data: {literal(data)}, count: {counts["schedule"]})\n')
    return tests


def test(source, name, failure=False):
    path = name + ".lsrk"
    (scratch / path).write_text(source)
    result = json.loads(run(laser, "test", path, "--target=native64", "--json", failure=failure))
    print(result, flush=True)
    if failure:
        assert not result["ok"] and result["failed"] > 0
    else:
        assert result["ok"] and result["passed"] and not result["failed"]
        assert set(result["arms"]) == {"native-o3", "native-asan-ubsan", "pilot"}
    return result["failed" if failure else "passed"]


def build():
    lean = {}
    for target in ("native64", "wasm32"):
        v = json.loads(run(laser, "verify", "engine.lsrk", "--target="+target, "--lean", "--json"))
        assert v["ok"] and v["lean_certify_ok"] and v["verification_mode"] == "lean4"
        assert v["counterexamples"] == 0
        n = v["lean_approved_sites"]
        lean[target] = dict(approved=n, residual=v["lean_total_sites"]-n)
        flags = ["--emit-abi", "native"] if target == "native64" else ["-o", "engine.wasm"]
        run(laser, "build", "engine.lsrk", "--lean", "--target="+target, "--release", *flags)
    lean["wasm_tests"] = {}
    for name in ("replay", "lines"):
        run(laser, "build", name+".lsrk", "--lean", "--target=wasm32", "--release", "-o", "replay.wasm")
        lean["wasm_tests"][name] = int(run("node", oracle / "wasm.mjs"))
    return lean


def main():
    evidence.write_text('{"ok":false,"reason":"check not completed"}\n')
    counts = record()
    source = assemble()
    tests = replay(source, counts)
    passed = test(tests, "replay")
    corpus = (scratch / "corpus.bin").read_bytes()
    corpus_suite = source + "\n" + (oracle / "grapheme.lsrk").read_text()
    corpus_suite += ('\n@export_abi\nfn test_te_corpus() -> bool:\n\tfacets no_gc, fuel\n'
                     f'\treturn te_replay_graphemes(data: {literal(corpus)}, count: {counts["corpus"]})\n')
    passed += test(corpus_suite, "corpus")
    lines = line_cases.cases(source, counts, literal)
    passed += test(lines, "lines")
    passed += test(line_cases.cases(source, counts, literal, True), "line_corpus")
    mutants = {}
    for name, old, new in line_cases.mutations():
        assert lines.count(old)==1, old
        mutants[name] = test(lines.replace(old, new), name, True)

    for name, old, new in [
        ("charge", "return total>=256", "return total>256"),
        ("resume", "if cursor.pending==0:", "if cursor.pending!=0:"),
        ("ascii_crlf", "text[i-1]==13", "text[i-1]==12"),
        ("regional", "return state.ri_odd==0", "return state.ri_odd!=0"),
        ("linker", "indic==TT_INCB_Linker", "indic==TT_INCB_None"),
        ("hangul", "prev==TT_GCB_L and", "prev==TT_GCB_T and"),
        ("zwj", "state.pictographic_zwj!=0 and pict", "state.pictographic_zwj==0 and pict"),
        ("invalid", "cursor.ascii==0 and base_validate(text)!=", "cursor.ascii==0 and base_validate(text)=="),
        ("capacity", "if count>=dst.len: return -2", "if count>=dst.len: return -1"),
    ]:
        assert tests.count(old)==1
        mutants[name] = test(tests.replace(old, new), name, True)
    lean = build()
    integration = integrate(run)
    assert pin == pin_file.read_text().strip()
    results = dict(ok=True, crate="exact-text", compiler_pin=pin, rust_pin=os.environ["EXACT3_PIN"],
                   host=platform.platform(), commands=commands,
                   rungs={"1":lean, "3":{"bypassed":["grapheme", "linebreak (excluding css)", "Work::due", "Work::due_chunk"],"tests":integration},"2":dict(passed_per_arm=passed, vectors=counts,
                         mutations_refused=mutants,
                         sha256={name:hashlib.sha256((scratch/(name+".bin")).read_bytes()).hexdigest() for name in counts})})
    evidence.write_text(json.dumps(results, indent=2)+"\n")


if __name__ == "__main__":
    if sys.argv[1:] == ["bench"]:
        from bench import bench
        bench(run, release)
    elif len(sys.argv) == 1:
        main()
    else:
        raise SystemExit("usage: ./check.sh [bench]")
