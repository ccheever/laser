from record_inputs import fixtures
from replay import replay
from mutate import mutations
from integrate import integrated
from r9 import r9
import fuzz as gvfuzz
import join
import os, platform, sys, json, subprocess, pathlib
from pathlib import Path

s = Path(os.environ["WORK_DIR"]).resolve()
rust = Path(os.environ["RUST_TREE"]).resolve()
os.environ["WORK_DIR"] = str(s)
os.environ["RUST_TREE"] = str(rust)
laser = os.environ["LASER"]
here = Path.cwd().resolve()

def compiler_commit():
    repo = Path(laser).resolve()
    for parent in repo.parents:
        if (parent / ".git").exists():
            out = subprocess.run(["git", "-C", str(parent), "rev-parse", "HEAD"], capture_output=True, text=True)
            if out.returncode == 0 and out.stdout.strip():
                return out.stdout.strip()
    return os.environ.get("K_PIN") or os.environ.get("LASER_PIN") or ""

def rust_commit():
    if (rust / ".git").exists():
        out = subprocess.run(["git", "-C", str(rust), "rev-parse", "HEAD"], capture_output=True, text=True)
        if out.returncode == 0 and out.stdout.strip():
            return out.stdout.strip()
    return os.environ.get("EXACT3_PIN", "")

def clean_cmd(cmd):
    text = " ".join(cmd)
    target = os.environ.get("CARGO_TARGET_DIR", "")
    pairs = []
    if target:
        pairs.append((target, "$CARGO_TARGET_DIR"))
        pairs.append((str(Path(target).resolve()), "$CARGO_TARGET_DIR"))
    pairs.extend([(str(s), "$WORK_DIR"), (str(rust), "$RUST_TREE"), (laser, "$LASER"), (str(here), ".")])
    for old, new in pairs:
        if old:
            text = text.replace(old, new)
    return text

e = dict(
    rust=rust_commit(),
    rustc=subprocess.check_output(["rustc", "--version"], text=True).strip(),
    compiler=compiler_commit(),
    host=platform.platform(),
    commands=[],
)

def run(*args, cwd=None, reject=False):
    cmd = list(map(str, args))
    p = subprocess.run(cmd, cwd=cwd, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
    e["commands"].append(dict(cmd=clean_cmd(cmd), exit=p.returncode))
    if bool(p.returncode) != reject:
        print(p.stdout[-2000:], p.stderr[-2000:])
        raise RuntimeError(cmd)
    return p.stdout

def lit(x):
    return 'b"' + ''.join(chr(c) if 32 <= c < 127 and c not in (34, 92) else f'\\x{c:02x}' for c in x) + '"'

LIBS = {}

def harvest(bench):
    (s / "record_inputs.rs").write_text(fixtures(rust))
    discovery = (rust / "cli/governs/src/discover.rs").read_text().split("let dir = scratch(")[1].split(");\n        let targets")[0]
    (s / "discovery_inputs.rs").write_text(discovery)
    raw = run("cargo", "build", "--release", "--offline", "--locked", "--message-format=json", "-p", "exact-governs", cwd=rust)
    libs = LIBS
    for row in map(json.loads, raw.splitlines()):
        if row['reason'] == 'compiler-artifact' and row['filenames'][0].endswith(('.rlib', '.so', '.dylib')):
            libs[row['target']['name']] = row['filenames'][0]
    flags = ["--edition=2021", "-O", "-Cpanic=abort"]
    for path in sorted(set(Path(x).parent for x in libs.values())):
        flags.extend(["-L", path])
    for name in ['serde', 'serde_json', 'toml', 'exact_governs', 'exact_op']:
        flags.extend(['--extern', name + '=' + libs[name]])
    if bench:
        flags.extend(["--cfg", "bench", "-L", s, "-lstatic=gv"])
    build = s / "harvest"
    build.mkdir(exist_ok=True)
    for name in ("harvest.rs", "fixtures.rs"):
        (build / name).write_bytes(Path("oracle", name).read_bytes())
    gvfuzz.private(rust, build)
    run("rustc", build / "harvest.rs", *flags, "-o", s / "oracle", cwd=rust)
    if bench:
        return
    # Records that share an index give the same op 100 vectors; each is kept
    # once, in first-seen order (lines split at \n only: U+2028 is text).
    data = "\n".join(dict.fromkeys(run(s / "oracle").split("\n")[:-1])) + "\n"
    committed = Path("oracle/vectors.jsonl").read_text()
    e["vectors_equal_committed"] = data == committed
    if data != committed:
        if not os.environ.get("GV_BLESS"):
            sys.exit("oracle/vectors.jsonl differs from what the pinned Rust records; rerun with GV_BLESS=1 and review the diff")
        Path("oracle/vectors.jsonl").write_text(data)
    return list(map(json.loads, data.split("\n")[:-1]))

def peak(*cmd):
    """Run one arm: its reported nanoseconds and its own peak RSS in KiB,
    from wait4 (portable; GNU `time -f` is not on macOS)."""
    child = subprocess.Popen(list(map(str, cmd)), stdout=subprocess.PIPE)
    out = child.stdout.read()
    _, status, usage = os.wait4(child.pid, 0)
    child.returncode = os.waitstatus_to_exitcode(status)
    e["commands"].append(dict(cmd=clean_cmd(list(map(str, cmd))), exit=child.returncode))
    assert child.returncode == 0, cmd
    rss = usage.ru_maxrss // 1024 if sys.platform == "darwin" else usage.ru_maxrss
    return [int(out), rss]

def tests(rows):
    test = """
fn gv_compare(s, expected: Slice[u8]) -> bool:
	facets no_gc, fuel
	var dst: FixedArray[u32,256]=fixed_new()
	let n=gv_scan(s:, edit dst: dst.as_mut_slice())
	if n!=expected.len: return false
	for i in 0..<n:
		if dst[i]!=as_u32(expected[i]): return false
	return true

pub fn test_gv_cite() -> bool:
	facets no_gc, fuel
"""
    for op, x, y in rows:
        if op != "scan":
            continue
        test += f'\tif not gv_compare(s: {lit(x.encode())}, expected: {lit(y)}): return false\n'
    return test + '\treturn true\n'

def vendored():
    """R13: every vendored file equals a published file byte for byte."""
    published = Path("../..").resolve()
    report, stale = {}, []
    for f in sorted(Path("vendor").rglob("*.lsrk")):
        rel = f.relative_to("vendor")
        group, inner = rel.parts[0], Path(*rel.parts[1:])
        candidates = []
        if group == "base":
            candidates += sorted((published / "base/snapshot").glob(f"*/{inner}"))
            candidates.append(published / "base" / inner)
        else:
            candidates.append(published / group / inner)
        equal = [str(c.relative_to(published)) for c in candidates if c.is_file() and c.read_bytes() == f.read_bytes()]
        report[str(rel)] = equal
        if not equal:
            stale.append(str(rel))
    e["vendored"] = report
    print("vendored", json.dumps(report), flush=True)
    if stale:
        sys.exit(f"vendored files equal no published file: {stale}")

def main():
    vendored()
    source = '\n'.join(Path(x).read_text() for x in ["vendor/base/text.lsrk", "vendor/diag/text.lsrk", "cite.lsrk"])
    k = s / "gv.lsrk"
    k.write_text(source)
    v = json.loads(run(laser, "verify", k, "--lean", "--json"))
    assert v["ok"] and v["lean_certify_ok"]
    e["rung1"] = dict(approved=v["lean_approved_sites"], residual=v["lean_total_sites"] - v["lean_approved_sites"])
    run(laser, "build", k, "--release", "--lean", "--emit-abi", s / "abi", "--static-lib", s / "libgv.a")
    if sys.argv[1:] == ["bench"]:
        harvest(True)
        samples = []
        for i in range(6):
            pair = {}
            for arm in (["Rust", "K"] if i % 2 == 0 else ["K", "Rust"]):
                pair[arm] = peak(s / "oracle", arm)
            print(pair)
            samples.append(pair)
        Path("oracle/bench.json").write_text(json.dumps({"scan_1000_ns_rss_kib": samples}, indent=2) + "\n")
        return
    rows = harvest(False)
    test = s / "replay.lsrk"
    test.write_text(source + tests(rows))
    answer = run(laser, "test", test, "--json")
    print(answer[:500])
    e["rung2"] = dict(vectors=len(rows), result=json.loads(answer), mutations=[])
    for old, new in [("j-i!=4", "j-i!=3"), ("k-i>2", "k-i>1"), ("i+5", "i+4"), ("s[at-1]==95", "s[at-1]==96"), ('v: b" or "', 'v: b" xx "'), ("dst[n]=start", "dst[n]=end")]:
        assert old in source
        test.write_text(source.replace(old, new, 1) + tests(rows))
        result = run(laser, "test", test, "--json", reject=True)
        assert json.loads(result)["failed"] == 1, result
        e["rung2"]["mutations"].append([old, new])
    joined = join.joined()
    k = s / "all.lsrk"
    k.write_text(joined)
    run(laser, "build", k, "--release", "--lean", "--emit-abi", s / "abi", "--static-lib", s / "liball.a")
    ucheck = s / "unicode_check.rs"
    ucheck.write_text(
        '#[link(name = "all", kind = "static")] unsafe extern "C" {}\n'
        'include!(concat!(env!("WORK_DIR"), "/abi/all.rs"));\n'
        'fn main() {\n'
        '    let mut n = 0u32;\n'
        '    for cp in 0u32..=0x10FFFF {\n'
        '        if let Some(c) = char::from_u32(cp) {\n'
        '            let bits = gv_unicode_class(cp).unwrap();\n'
        '            assert_eq!((bits & 1) != 0, c.is_alphabetic(), "alpha U+{cp:04X}");\n'
        '            assert_eq!((bits & 2) != 0, c.is_alphanumeric(), "alnum U+{cp:04X}");\n'
        '            n += 1;\n'
        '        }\n'
        '    }\n'
        '    println!("{n}");\n'
        '}\n'
    )
    run("rustc", "--edition=2021", "-O", ucheck, "-L", s, "-o", s / "unicode_check")
    e["rung2"]["unicode_scalars"] = int(run(s / "unicode_check").strip())
    build = json.loads(run(laser, "build", k, "--release", "--lean", "--target=wasm32", "-o", s / "all.wasm", "--json"))
    e["wasm"] = json.loads(run("node", "oracle/wasm.mjs"))
    e["wasm"]["bytes"] = build["wasm_bytes"]
    print(e["wasm"], flush=True)
    program, skipped = replay(rows)
    e["replay_skipped"] = skipped
    test.write_text(joined + program)
    v = json.loads(run(laser, "verify", k, "--lean", "--json"))
    assert v["ok"] and v["lean_certify_ok"]
    e["rung1"]["joined"] = dict(approved=v["lean_approved_sites"], residual=v["lean_total_sites"] - v["lean_approved_sites"])
    e["rung2"]["joined"] = json.loads(run(laser, "test", test, "--json"))
    passed = integrated(s, rust, e)
    r9_ok = r9(s, e)
    count = int(os.environ.get("GV_FUZZ_COUNT", "1000000"))
    program = gvfuzz.build(s, rust, LIBS, e["commands"])
    e["fuzz"] = gvfuzz.fuzz(program, s, count, 4, e["commands"])
    # R11 asks for at least 1,000,000 inputs per entry point; a smaller
    # GV_FUZZ_COUNT runs, but the check then fails.
    fuzz_ok = count >= 1000000 and all(v.get("compared") == count for v in e["fuzz"].values())
    edits = mutations(s, joined, laser)
    e["rung2"]["mutations"].extend(edits)
    e["commands"].append(dict(cmd="$LASER build mutant{i}.lsrk --release --lean --target=wasm32 -o mutant{i}.wasm --json && node oracle/wasm.mjs mutant{i}.wasm", count=len(edits), expected=[0, 1], refused=sum(m[-1] is not None for m in edits)))
    Path("evidence.json").write_text(json.dumps(e, indent=2) + "\n")
    if any(m[-1] is None for m in edits):
        sys.exit("mutation survived")
    if not e["rung3"]["same_repository_output"] or not e["rung3"]["same_failure_output"]:
        sys.exit("adapter diverged from stock")
    if not r9_ok:
        sys.exit("R9: a K entry can be skipped without a failing test")
    if not fuzz_ok:
        sys.exit("R11: K differs from Rust on a generated input, see evidence.json fuzz")
    if not passed:
        sys.exit("integration failed, see oracle/failures")

if __name__ == "__main__":
    main()
