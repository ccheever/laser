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
rust = Path(os.getenv("RUST_TREE") or ".").resolve()
laser = os.environ["LASER"]
mode = sys.argv[1:]
native = os.environ.copy()
if os.getenv("AT_SDKROOT"):
    native["SDKROOT"] = os.environ["AT_SDKROOT"]
elif sys.platform == "darwin" and not native.get("SDKROOT") and shutil.which("pkgutil"):
    # Find the older TAPI stubs from the installed command-line tools.
    files = subprocess.run(["pkgutil","--files","com.apple.pkg.CLTools_Executables"],
                           capture_output=True,text=True).stdout.splitlines()
    for directory in files:
        if directory.endswith("/CommandLineTools"):
            sdks=sorted((Path(Path(sys.executable).anchor, directory, "SDKs")).glob("MacOSX26*.sdk"))
            if sdks: native["SDKROOT"] = str(sdks[0])
            break


def run(args, cwd=work, env=None):
    proc = subprocess.run(args, cwd=cwd, env=env, capture_output=True, text=True)
    log = proc.stdout + proc.stderr
    if proc.returncode:
        print(log[-3000:], flush=True)
        raise SystemExit(proc.returncode)
    return log if args[0] == laser else proc.stdout


def workspace(tree=tree):
    if not (rust/"apple/tool/src/interactive.rs").is_file():
        raise ValueError("Set RUST_TREE to the pinned Exact3 source tree")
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


def publications(source):
    root = Path("../shared") if Path("../types.lsrk").exists() else Path("shared")
    names = re.findall(r'^from "shared/(\w+\.lsrk)"', source, re.M)
    modules = {}
    while names:
        name = names.pop()
        if name in modules: continue
        module = root / name
        modules[name] = module
        for dep in re.findall(r'^from "(\w+\.lsrk)"', module.read_text(), re.M):
            if (root/dep).exists(): names.append(dep)
    return modules


def join():
    # Mutation clones have their own types file and no sibling snapshot tree.
    base=Path(os.getenv("AT_BASE_SNAPSHOTS","../../../base/snapshot"))
    release=max((p for p in base.iterdir() if p.name.isdigit() and p.is_dir()),key=lambda p:int(p.name)) if Path("../types.lsrk").exists() else None
    for path in sorted(Path("vendor/base").glob("*.lsrk")):
        if release and (release/path.name).read_bytes()!=path.read_bytes():
            raise ValueError(f"vendor drift from base {release.name} in {path.name}")
        if release: print(path.name, "matches base", release.name, flush=True)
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
    source = "\n".join(head + pieces) + "\n"
    # Stage the lead's unmodified modules alongside their own flat imports.
    for name, path in publications(source).items():
        shutil.copyfile(path, work/name)
    return source.replace('from "shared/', 'from "')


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


def verify_tests(filename, count):
    args=[laser,"test",filename,"--json","--pilot-fuel","200000000","--native-timeout-ms","3600000"]
    proc=subprocess.run(args,cwd=work,env=native,capture_output=True,text=True)
    if proc.returncode:
        print(proc.stderr[-1800:],proc.stdout[:1800:],flush=True)
        raise SystemExit(proc.returncode)
    report=json.loads(proc.stdout)
    assert report["ok"] and report["passed"]==count and not report["failed"],report
    assert [(row["path"],row["status"]) for row in report["entries"]]==[(filename,"complete")]
    print(filename,report["passed"],"three-arm checks passed",flush=True)
    assert report["arms"]==["native-o3","native-asan-ubsan","pilot"]
    return " ".join(["laser",*args[1:]]),report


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
        from integration import check, parity
        workspace()
        if mode==["full"]: workspace(work/"stock")
        results=check(work,tree,rust,mode==["full"],work/"stock" if mode==["full"] else None)
        Path("integration.json").write_text(json.dumps(results,indent=2)+"\n")
        sys.exit(int(not parity(results)))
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
    (work / "tests.lsrk").write_text(source + tests)
    tested,report=verify_tests("tests.lsrk",count)
    if mode in (["replay"], ["mutant"], ["harvest"]):
        return
    portable = tests.replace("pub fn test_", "@export_abi\npub fn test_")
    (work / "portable.lsrk").write_text(source + portable)
    wasm = build(["portable.lsrk", "--release", "--lean", "--target=wasm32", "-o", "tests.wasm"])
    output=run(["node", str(root/"oracle/wasm.js"), str(count)])
    print(output,flush=True)
    wasm.update(passed=int(output.split()[0]), replay=f"node oracle/wasm.js {count}")
    from mutations import check
    mutations = check(source, portable, work, laser, native, run)
    (work / "tests.lsrk").write_text(source + tests)
    version = run([laser, "--version"]).strip()
    assert os.environ["K_PIN"] in version
    record = dict(compiler=os.environ["K_PIN"], laser=version, exact3=os.environ["EXACT3_PIN"],
                  rustc=run(["rustc","--version"]).strip(), host=platform.platform(),
                  sha256=hashlib.sha256(source.encode()).hexdigest(), rung1=lean,
                  rung2=dict(oracle=" ".join(command), vectors=len(rows), passed=report["passed"],
                             command=tested, arms=len(report["arms"]), arm_names=report["arms"],
                             wasm=wasm, refused=mutations))
    from collections import Counter
    record["rung2"].update(cases=dict(Counter(row[0] for row in rows)),state_tests=count-len(rows),
                           mutations="./check.sh differential",baseline="oracle/baseline.json")
    if not mode:
        from generate import generated
        record["rung2"]["generated"]=generated(work,tree,run)
        from audit import audit
        from integration import check as linked, parity
        record["rung2"]["survey"]=audit(reuse=True)
        overlay=work/"overlay"
        workspace(overlay)
        results=linked(work,overlay,rust,True,tree)
        record["rung3"]=dict(claimed=False,stock_parity=parity(results),passed=not any(r["status"] for r in results if r["target"]=="linked"),checks=results)
        Path("integration.json").write_text(json.dumps(results,indent=2)+"\n")
    Path("evidence.json").write_text(json.dumps(record, indent=2) + "\n")
    if not mode and not record["rung3"]["stock_parity"]:
        raise SystemExit(1)


if __name__ == "__main__":
    main()
