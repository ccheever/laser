"""Build the standalone group. Only scratch copies receive adapters."""
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import shutil
import subprocess
import sys

root = Path.cwd()
work = Path(os.environ["TMPDIR"]).resolve()
tree = work / ("overlay" if sys.argv[1:] in (["integration"],["full"]) else "stock")
rust = Path(os.environ["RUST_TREE"]).resolve()
laser = os.environ["LASER"]
mode = sys.argv[1:]
native = os.environ.copy()
sdks = sorted(Path("/Library/Developer/CommandLineTools/SDKs").glob("MacOSX26*.sdk"))
if os.getenv("AT_SDKROOT") or sdks:
    native["SDKROOT"] = os.getenv("AT_SDKROOT") or str(sdks[0])


def run(args, cwd=work, env=None, refusal=False):
    proc = subprocess.run(args, cwd=cwd, env=env, capture_output=True, text=True)
    log = proc.stdout + proc.stderr
    if refusal:
        if proc.returncode and "FAIL test_at_devices_" in log:
            return log.count("FAIL test_at_devices_")
        raise RuntimeError("mutation escaped or failed to compile\n" + log[-1500:])
    if proc.returncode:
        print(log[-3000:], flush=True)
        raise SystemExit(proc.returncode)
    return log if args[0] == laser else proc.stdout


def workspace(tree=tree):
    if not tree.exists():
        shutil.copytree(rust, tree, symlinks=True, ignore=shutil.ignore_patterns(".git", "target"))
    if not (tree/".git").exists():
        run(["git","init","-q"],tree)
    tool = tree / "apple/tool"
    for name in ["interactive.rs", "simulator.rs"]:
        reference=rust / "apple/tool/src" / name
        if reference.read_bytes()!=(tool/"src"/name).read_bytes():
            shutil.copyfile(reference, tool / "src" / name)
    (tool / "build.rs").unlink(missing_ok=True)
    examples = tool / "examples"
    examples.mkdir(exist_ok=True)
    reference = (rust/"apple/tool/src/interactive.rs").read_text()
    from private import include_private
    include_private(rust, examples)
    shutil.copyfile("oracle/leases.rs", examples/"lease_cases.inc")
    sample = reference[reference.index("    fn sample_inventory()"):]
    (examples / "sample.inc").write_text(sample[:sample.index("\n    #[test]")])
    shutil.copyfile("oracle/reference.rs", examples / "device_reference.rs")


def join():
    # Mutation clones have their own types file and no sibling snapshot tree.
    base=Path(os.getenv("AT_BASE_SNAPSHOTS","../../../base/snapshot"))
    release=max((p for p in base.iterdir() if p.name.isdigit() and p.is_dir()),key=lambda p:int(p.name)) if Path("../types.lsrk").exists() else None
    for path in Path("vendor/base").glob("*.lsrk"):
        if release and (release/path.name).read_bytes()!=path.read_bytes():
            raise ValueError(f"vendor drift from base {release.name} in {path.name}")
        shutil.copyfile(path, work / path.name)
    shared = Path("../types.lsrk")
    if not shared.exists(): shared=Path("types.lsrk")
    if shared.exists():
        shutil.copyfile(shared, work / shared.name)
    pieces, imports = [], {}
    for name in Path("order").read_text().rstrip("\n").split("\n"):
        for line in Path(name).read_text().rstrip("\n").split("\n"):
            if line.startswith('from "'):
                dep, names = line.split(" import ")
                imports.setdefault(dep, set()).update(names.split(", "))
            else:
                pieces.append(line)
        pieces.append("")
    head = [dep + " import " + ", ".join(sorted(names)) for dep, names in imports.items()]
    return "\n".join(head + pieces) + "\n"


def lit(s):
    return 'b"' + ''.join(f'\\x{c:02x}' for c in s.encode()) + '"'


def replay(rows):
    tests = []
    for i, (kind, *row) in enumerate(rows):
        if kind == "pid":
            s, expected = row
            body = f"return at_parse_launch_pid({lit(s)})=={expected or 0}"
        else:
            from cases import case
            body = case(kind, row, lit)
        tests.append(f"pub fn test_at_devices_{kind}_{i}() -> bool:\n\tfacets fuel\n\t" +
                     body.replace("\n", "\n\t") + "\n")
    return Path("oracle/fixtures.lsrk").read_text() + Path("oracle/observations.lsrk").read_text() + Path("oracle/url.lsrk").read_text() + "\n".join(tests) + "\n" + Path("oracle/state.lsrk").read_text() + "\n" + Path("oracle/jobs.lsrk").read_text()


def build(args):
    log = run([laser, "build", *args], env=native)
    print(log[:180], flush=True)
    approved, total = map(int, re.search(r"LEAN (\d+)/(\d+)", log).groups())
    return dict(command="laser build " + " ".join(args), approved=approved, residual=total-approved)


def test(source, tests, refusal=False):
    (work / "tests.lsrk").write_text(source + tests)
    return run([laser, "test", "tests.lsrk", "--pilot-fuel", "200000000"], env=native, refusal=refusal)


def main():
    if mode and mode[0] not in ("generated","build","harvest","integration","full","differential","bench","replay","mutant"):
        raise SystemExit("unrecognized mode")
    source = join()
    (work / "devices.lsrk").write_text(source)
    if mode not in (["replay"], ["mutant"]):
        lean = build(["devices.lsrk", "--lean", "--release", "--static-lib", "libdevices.a", "--emit-abi", "abi"])
    if mode==["generated"]:
        from generate import generated
        workspace()
        generated(work,tree,run)
        return
    if mode == ["bench"]:
        from bench import measure
        print(json.dumps(measure(work, rust, run)))
        return
    if mode in (["integration"], ["full"]):
        from integration import check
        workspace()
        results=check(work,tree,rust,mode==["full"])
        Path("integration.json").write_text(json.dumps(results,indent=2)+"\n")
        sys.exit(int(any(r["status"] for r in results)))
    if mode == ["build"]:
        return
    vectors = Path("oracle/vectors.jsonl")
    command = ["cargo", "run", "--offline", "--locked", "-p", "exact-apple-tool", "--example", "device_reference"]
    if mode not in (["replay"], ["mutant"]):
        workspace()
        raw = run(command, tree)
        if mode == ["harvest"]:
            vectors.write_text(raw)
        if raw != vectors.read_text():
            raise ValueError("Rust oracle changed")
    rows = list(map(json.loads, vectors.read_text().rstrip("\n").split("\n")))
    tests = replay(rows)
    count = tests.count("pub fn test_")
    log = test(source, tests)
    print(log[-270:], flush=True)
    assert f"{count}/{count} passed" in log and "3-arm parity" in log
    if mode in (["replay"], ["mutant"], ["harvest"]):
        return
    portable = tests.replace("pub fn test_", "@export_abi\npub fn test_")
    (work / "portable.lsrk").write_text(source + portable)
    wasm = build(["portable.lsrk", "--release", "--lean", "--target=wasm32", "-o", "tests.wasm"])
    print(run(["node", str(root/"oracle/wasm.js"), str(count)]))
    wasm.update(passed=count, replay=f"node oracle/wasm.js {count}")
    from mutations import check
    mutations = check(source, portable, work, laser, native, run)
    (work / "tests.lsrk").write_text(source + tests)
    version = run([laser, "--version"]).strip()
    assert os.environ["K_PIN"] in version
    record = dict(compiler=os.environ["K_PIN"], laser=version, exact3=os.environ["EXACT3_PIN"],
                  rustc=run(["rustc","--version"]).strip(), host=platform.platform(),
                  sha256=hashlib.sha256(source.encode()).hexdigest(), rung1=lean,
                  rung2=dict(oracle=" ".join(command), vectors=len(rows), passed=count,
                             command="laser test tests.lsrk --pilot-fuel 200000000", arms=3,
                             wasm=wasm, refused=mutations))
    from collections import Counter
    record["rung2"].update(cases=dict(Counter(row[0] for row in rows)),state_tests=count-len(rows),
                           mutations="./check.sh differential",baseline="oracle/baseline.json")
    if not mode:
        from generate import generated
        record["rung2"]["generated"]=generated(work,tree,run)
        from audit import audit
        from integration import check as linked
        record["rung2"]["survey"]=audit(reuse=True)
        overlay=work/"overlay"
        workspace(overlay)
        results=linked(work,overlay,rust,True,tree)
        record["rung3"]=dict(claimed=False,passed=not any(r["status"] for r in results if r["target"]=="linked"),checks=results)
        Path("integration.json").write_text(json.dumps(results,indent=2)+"\n")
    Path("evidence.json").write_text(json.dumps(record, indent=2) + "\n")
    if not mode and not record["rung3"]["passed"]:
        raise SystemExit(1)


if __name__ == "__main__":
    main()
