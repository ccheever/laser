"""Rebuild the stock oracle, record its answers, then test and verify K."""
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import subprocess
import sys
from assemble import assemble, here, scratch, integrated
from workspace import prepare, dependency_paths
from integrate import integrate
import line_cases
import parts
import scan
import retire
import groups
import schema
from test_report import checked

laser = os.environ["LASER"]
rust_pin = "fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f"
assert os.environ.get("EXACT3_PIN", rust_pin) == rust_pin


def compiler_pin():
    pin = os.environ.get("K_PIN") or os.environ["LASER_PIN"]
    if "KPORT" in os.environ:
        assert pin == (Path(os.environ["KPORT"]) / "compiler-pin").read_text().strip()
    return pin


pin = compiler_pin()
release = Path(os.environ["CARGO_TARGET_DIR"]) / "release"
oracle = here / "oracle"
evidence = here / "evidence.json"
commands = []


def run(*args, cwd=scratch, failure=False, env=None, probe=False):
    cmd = list(map(str, args))
    shown = " ".join(cmd).replace(str(here), "$ENGINE").replace(str(scratch), "$TMPDIR")
    shown = shown.replace(laser, "$LASER")
    shown = shown.replace(os.environ["CARGO_TARGET_DIR"], "$CARGO_TARGET_DIR")
    if cwd != scratch:
        shown = f"(cd $TMPDIR/{cwd.relative_to(scratch)} && {shown})"
    if env is not None and "engine_k=" in env.get("RUSTFLAGS", ""):
        flags = env["RUSTFLAGS"].replace(str(scratch), "$TMPDIR")
        shown = shown.replace("&& cargo", f'&& RUSTFLAGS="{flags}" RUSTDOCFLAGS="{flags}" cargo')
    commands.append(shown)
    print(shown, flush=True)
    proc = subprocess.run(cmd, cwd=cwd, env=env, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    if probe:
        return proc
    if bool(proc.returncode) != failure:
        print(proc.stdout[-5000:], file=sys.stderr)
        raise RuntimeError(f"unexpected exit {proc.returncode} from {shown}")
    return proc.stdout


def record():
    stock = prepare("stock")
    deps = dependency_paths(run, stock)
    run("rustc", "--edition=2021", "-O", "-C", "panic=abort", "-C", "lto=thin", "-C", "codegen-units=1", *deps,
        "--extern", f"exact_text={release}/libexact_text.rlib",  "--extern", f"exact_text_tables={release}/libexact_text_tables.rlib", oracle / "record.rs", "-o", "record")
    lb = (stock / "text/engine/src/linebreak.rs").read_text()
    private = lb[:lb.index("#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]")]
    (scratch / "token_probe.rs").write_text(private + (oracle / "tokens.rs").read_text())
    (scratch / "collections.rs").write_bytes((oracle / "collections.rs").read_bytes())
    (scratch / "schedule.rs").write_bytes((oracle / "schedule.rs").read_bytes())
    run("rustc", "--edition=2021", "-O", "-C", "panic=abort", "-C", "lto=thin", "-C", "codegen-units=1",
        *deps, "--extern", f"exact_text={release}/libexact_text.rlib",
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


prior = None


def test(source, name, failure=False):
    import refusals
    global prior
    if prior is None:
        prior = refusals.load(pin, rust_pin)
    path = name + ".lsrk"
    (scratch / path).write_text(source)
    if failure:
        row = prior.previous(path, source.encode())
        if row:
            count, key = row
            commands.append(f"{refusals.reused}{path} {key}")
            print(name, count, "failures verified by input hash", flush=True)
            return count
    result = checked(run, laser, path, failure=failure)
    if not failure:
        prior.control(path, source.encode())
    print(name, result["passed"], "passed", result["failed"], "failed", flush=True)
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
    for name in ("replay", "lines", "tables_replay", "release_cases", "windows"):
        run(laser, "build", name+".lsrk", "--lean", "--target=wasm32", "--release", "-o", "replay.wasm")
        lean["wasm_tests"][name] = int(run("node", oracle / "wasm.mjs"))
    return lean


def budget_probe():
    # Preserve the compiler discrepancy separately from the guarded production code.
    (scratch / "tiny.lsrk").write_bytes((oracle / "budget_probe.lsrk").read_bytes())
    result = checked(run, laser, "tiny.lsrk")
    return dict(ok=result["ok"], entries=result["entries"])


def main():
    evidence.write_text('{"ok":false,"reason":"check not completed"}\n')
    rustc = run("rustc", "--version").strip()
    assert rustc.startswith("rustc 1.100.1 "), rustc
    import vendor
    snapshot = vendor.check()
    combined = groups.check(run)
    combined["base"] = snapshot
    combined["schema"] = schema.check(run)
    combined["commands"] = commands.copy()
    commands.clear()
    counts = record()
    windows = assemble() + "\n" + (oracle / "windows.lsrk").read_text()
    source = assemble(windows=False)
    tests = replay(source, counts)
    passed = test(tests, "replay")
    passed += test(windows, "windows")
    corpus = (scratch / "corpus.bin").read_bytes()
    corpus_suite = source + "\n" + (oracle / "grapheme.lsrk").read_text()
    corpus_suite += ('\n@export_abi\nfn test_te_corpus() -> bool:\n\tfacets no_gc, fuel\n'
                     f'\treturn te_replay_graphemes(data: {literal(corpus)}, count: {counts["corpus"]})\n')
    passed += test(corpus_suite, "corpus")
    lines = line_cases.cases(source, counts, literal)
    passed += test(lines, "lines")
    line_corpus = line_cases.cases(source, counts, literal, True)
    passed += test(line_corpus, "line_corpus")
    owners = scan.source(source) + "\n" + (oracle / "scan.lsrk").read_text()
    passed += test(owners, "scan_edges")
    for name, suite in (("g", tests), ("corpus", corpus_suite), ("l", lines), ("lines", line_corpus)):
        passed += test(scan.cases(source, suite), "owned_"+name)
    passed += test(scan.traces(source, counts, literal), "owned_traces")
    releases = retire.replay(literal, counts["retirements"])
    passed += test(releases, "release_cases")
    mutants = {}
    for key, old, new in [
        ("window_crlf", "job.previous_cr==0", "job.previous_cr==1"),
        ("window_scalar", "bytes.len-i<4", "bytes.len-i<3"),
        ("window_resume", "job.pending=2", "job.pending=1"),
        ("window_width", "dst[job.written]=job.tail_at", "dst[job.written]=as_u64(as_u32(job.tail_at))"),
        ("window_forced", "as_u64(te_flag(te_mandatory(initial.last_cls)))", "as_u64(te_flag(te_mandatory(state.last_cls)))"),
        ("window_terminal", "if end: dst[p]=job.total", "if end: dst[p]=0"),
        ("window_history", "te_window_history(state:, edit dst:, at: p+5)", "te_window_history(state: initial, edit dst:, at: p+5)"),
        ("window_short", "dst.len<job.stride", "dst.len<=job.stride"),
        ("window_final", "job.phase>=3", "job.phase>3"),
    ]:
        assert old in windows, key
        mutants[key] = test(windows.replace(old, new), key, True)
    for key, old, new in retire.mutations():
        assert releases.count(old)==1, (key, old)
        mutants[key] = test(releases.replace(old, new), key, True)
    for key, old, new in scan.mutations():
        assert owners.count(old)==1, (key, old)
        mutants[key] = test(owners.replace(old, new), key, True)
    for name, suite, mutations in parts.suites(source, counts, literal):
        passed += test(suite, name)
        for key, old, new in mutations:
            assert suite.count(old)==1, (key, old)
            mutants[key] = test(suite.replace(old, new), key, True)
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
    replay_commands = commands.copy()
    commands.clear()
    integrated()
    lean = build()
    lean["paragraph_owner"] = groups.paragraph(run)
    lean["retirement"] = retire.build(run)
    lean["owner"] = parts.owner(run)
    lean["sibling"] = parts.sibling(run)
    lean["scan_owner"] = scan.build(run, source)
    lean["commands"] = commands.copy()
    commands.clear()
    scans = scan.binding(run)
    assert scans["cancellations"] == 8
    for name in ("grapheme", "corpus", "line", "line_corpus", "schedule", "tokens"):
        assert scans[name] == counts[name]
    owner = parts.binding(run)
    assert owner == dict(cases=counts["parts"], cancellations=10)
    replay_commands.extend(commands)
    commands.clear()
    integration = integrate(run)
    import runtime_calls
    combined["bidi_owners"] = json.loads((scratch/"bidi_owners.json").read_text())
    combined["extra_calls"] = runtime_calls.extra(run, scratch/"stock", scratch/"integrated", False)
    combined['native'] = runtime_calls.audit(['core','flow',*groups.sections()])
    integrated_commands = commands.copy()
    commands.clear()
    probe = budget_probe()
    assert pin == compiler_pin()
    results = dict(
        ok=True, scope="core, group checks and joined build", combined=combined, rustc=rustc, crate="exact-text",
        compiler_pin=pin, rust_pin=rust_pin, host=platform.platform(),
        compiler_probes=dict(commands=commands, tiny_arena=probe),
        rungs={
            "1": lean,
            "2": dict(commands=replay_commands, passed_per_arm=passed, vectors=counts,
                      mutations_refused=mutants, paged_native=owner, native_scans=scans,
                      sha256={name: hashlib.sha256((scratch/(name+".bin")).read_bytes()).hexdigest()
                              for name in counts}),
            "3": dict(commands=integrated_commands, tests=integration,
                      bypassed=["Unicode allocation and publication", "grapheme", "linebreak (excluding css)", "Work::due", "Work::due_chunk",
                                "Items::push_text, inline stack, borrowed edge queries, item predicates, virtual scalars, UTF-16 map and cell predicates",
                                "paragraph direction, isolate sequences, visual order and CSS projection",
                                "plain and projected cells, side-table selection, shape indices and style queries",
                                "byte index construction and lookup",
                                "whitespace collapse, mode policies, phase_one, phase_two and collapse_normal",
                                "page accounting and addressing", "table chunk sizes and charges",
                                "inline or queued page retirement"]),
        })
    print("core", sum(counts.values()), "vectors,", passed, "tests per arm,",
          len(mutants), "mutations refused", flush=True)
    evidence.write_text(json.dumps(results, indent=2)+"\n")


if __name__ == "__main__":
    if sys.argv[1:] == ["bench"]:
        from bench import bench
        bench(run, release)
    elif len(sys.argv) == 1:
        main()
    else:
        raise SystemExit("usage: ./check.sh [bench]")
