"""Check one or more groups of GROUPS.tsv. Run from the crate root.

For each group: the vector suites that reach a K function defined in the
group's directory, on three builds and on Wasm; every seeded mutation of the
group's K; the group's coverage rows; and the integrated results of the root
check for exactly this K, which must already be current."""
import csv, hashlib, json, os, platform, re, shlex, sys
import subprocess as sp
from pathlib import Path
sys.path.insert(0, "oracle")
wanted = sys.argv[1:]
sys.argv = sys.argv[:1]
code = Path("oracle/run.py").read_text().replace(
    'd = lane / "scratch" / ("web-"+os.environ["K_PIN"][:8])',
    'd = lane / "scratch" / ("groups-"+os.environ["K_PIN"][:8])')
exec(code.split("if bench:\n")[0])
from coverage_rows import groups, coverage_rows
table = groups()
assert wanted and all(g in table for g in wanted), wanted
root = json.loads(Path("evidence.json").read_text())
current = hashlib.sha256(raw.encode()).hexdigest()
assert root["compiler_pin"] == os.environ["K_PIN"], "root evidence names another compiler: run ./check.sh first"
assert root["sha256"] == current, "root evidence is for other K sources: run ./check.sh first"
inventory()
rustc = run("rung2", "rustc", "--version").strip()
vectors = make_vectors()
helpers, _, tail = vectors.partition("@export_abi")
cases = ["@export_abi" + c for c in tail.split("@export_abi")]
defined = {}
for s in sources:
    for name in re.findall(r"(?m)^(?:@export_abi\n)?(?:pub )?fn (\w+)", Path(s + ".lsrk").read_text()):
        defined[name] = s
by_suite = {}
for c in cases:
    by_suite.setdefault(re.search(r"pub fn test_sw_(\w+)_\d+\(", c)[1], []).append(c)
program = raw + "\n" + helpers
reach = {}
for suite, cs in by_suite.items():
    sliced = slice_for_mutation(program, "".join(cs))
    reach[suite] = {defined[n] for n in re.findall(r"(?m)^(?:pub )?fn (\w+)", sliced) if n in defined}
seeds = list(csv.reader(Path("oracle/mutations.tsv").read_text().splitlines(), delimiter="\t"))
verify("native64", "rung1")
verify("wasm32", "wasm32")
lean = {"native64": {k: proof["rung1"][k] for k in ("approved", "residual")},
        "wasm32": {k: proof["wasm32"][k] for k in ("approved", "residual")}}
for g in wanted:
    mine = [s for s in sources if s.startswith(g + "/")]
    suites = sorted(s for s, files in reach.items() if files & set(mine))
    picked = "".join(c for s in suites for c in by_suite[s])
    test = d / f"group-{g}.lsrk"
    test.write_text(k_program(raw + "\n" + helpers + picked))
    count = picked.count("pub fn test_sw_")
    commands = []
    def go(*args):
        commands.append(shlex.join(map(str, args)).replace(laser, "$LASER").replace(str(lane), "$LANE_ROOT"))
        return sp.run(args, text=True, capture_output=True, env=env)
    p = go(laser, "test", test, "--json")
    result = json.loads(p.stdout)
    assert p.returncode == 0 and result["ok"] and result["passed"] == count > 0, (g, p.stdout[-2000:])
    wasm = d / f"group-{g}.wasm"
    p = go(laser, "build", test, "--target=wasm32", "--release", "--lean", "--wasm-ld-arg", "-zstack-size=1048576", "-o", wasm)
    assert p.returncode == 0, p.stderr[-2000:]
    p = go("node", "oracle/wasm.js", wasm)
    assert p.returncode == 0 and int(p.stdout) == count, (p.stdout, p.stderr[-1000:])
    texts = "".join(Path(s + ".lsrk").read_text() for s in mine)
    rejected = []
    for suite, name, old, new in seeds:
        if old not in texts:
            continue
        cs = by_suite[suite]
        subset = slice_for_mutation(program, "".join(cs))
        assert old in subset, (name, old)
        mutant = d / f"{g}-{name}.lsrk"
        mutant.write_text(k_program(subset.replace(old, new, 1)))
        p = go(laser, "test", mutant, "--json")
        m = json.loads(p.stdout) if p.stdout.startswith("{") else {}
        assert p.returncode != 0 and m.get("failed", 0) > 0, f"mutation {name} survived"
        rejected.append({"name": name, "suite": suite, "failed": m["failed"]})
    rows = [r for r in coverage_rows(only=[g])]
    replayed = {r["rust_path"]: root["rung3"]["replayed_files"].get(r["rust_path"]) for r in rows if r["status"] == "replayed"}
    evidence = {
        "group": g, "needs": table[g]["needs"], "rust_pin": "fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f",
        "compiler_pin": os.environ["K_PIN"], "host": platform.platform(), "rustc": rustc,
        "k_files": [s + ".lsrk" for s in mine], "join_sha256": current,
        "rows": [{"rust_path": r["rust_path"], "status": r["status"], "rung": int(r["rung"])} for r in rows],
        "rung1": {"lean_join": lean, "note": "Lean verifies the joined crate; the group's files build only inside that join."},
        "rung2": {"suites": {s: len(by_suite[s]) for s in suites}, "tests": count, "arms": result["arms"],
                  "wasm32_passed": count, "rejected": rejected, "commands": commands},
        "rung3": {"source": "root evidence.json of the same join", "root_sha256": root["sha256"],
                  "targets": root["rung3"]["targets"], "negative_control": root["rung3"]["negative_control"],
                  "replayed_files": replayed},
    }
    out = Path(g, "evidence.json")
    tmp = out.with_suffix(".json.tmp")
    tmp.write_text(json.dumps(evidence, indent=2) + "\n")
    tmp.replace(out)
    print(g, "suites", len(suites), "tests", count, "wasm", count, "rejected", len(rejected), flush=True)
