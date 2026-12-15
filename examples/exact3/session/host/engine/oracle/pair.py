"""Install both adapters together with independent native namespaces."""
import fcntl
import hashlib
import json
import os
from pathlib import Path
import re
import shlex
import shutil
import subprocess
from basecheck import check_base

target = Path(os.environ["CARGO_TARGET_DIR"]).absolute()
work = target / "session-pair"
work.mkdir(parents=True, exist_ok=True)
lock = (target / "session-port.lock").open("w")
fcntl.flock(lock, fcntl.LOCK_EX)
workspace = target / "session-reference"
os.environ["SESSION_PAIR_ABI"] = str(work)
laser = os.environ["LASER"]
os.environ["TMPDIR"] = str(target.parent)
engine = Path.cwd()
api = engine.parents[1] / "api"
pin = "K_PIN" if os.environ.get("K_PIN") else "LASER_PIN"
report = {"commands": [], "passed": {}, "sources": {},
          "rust_pin": os.environ.get("EXACT3_PIN") or os.environ["RUST_PIN"],
          "compiler_pin": subprocess.check_output(["printenv",pin],text=True).strip(),
          "rustc": subprocess.check_output(["rustc","--version"],text=True).strip(),
          "compiler_sha256": hashlib.sha256(Path(laser).read_bytes()).hexdigest()}
assert report["rustc"].startswith("rustc 1.100.1 ")


def run(cwd, *args):
    cmd = shlex.join(list(map(str, args))).replace(str(target), "$CARGO_TARGET_DIR").replace(laser, "$LASER")
    print(cmd, flush=True)
    report["commands"].append(cmd)
    p = subprocess.run(args, cwd=cwd, text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    (work / "last.log").write_text(p.stdout)
    if p.returncode:
        raise RuntimeError(p.stdout[-3000:])
    return p.stdout


def build(root, name):
    src = work / (name + ".lsrk")
    abi = work / name
    if abi.exists():
        shutil.rmtree(abi)
    raw = "".join(re.sub(r"(?m)^from .*\n", "", (root / f).read_text()) + "\n"
                  for f in (root / "order").read_text().splitlines())
    src.write_text(raw)
    report["sources"][name] = hashlib.sha256(raw.encode()).hexdigest()
    run(root, laser, "build", src, "--symbol-prefix", name + "_", "--release", "--lean",
        "--emit-abi", abi, "--static-lib", abi / ("lib" + name + ".a"))


def install(root, rel, name):
    crate = workspace / rel
    for original in (tree / rel / "src").glob("*.rs"):
        shutil.copyfile(original, crate / "src" / original.name)
    run(root, "python3", "-B", "oracle/adapter/prepare.py", crate)
    env = name.upper() + "_ABI"
    os.environ[env] = str(work / name)
    lib = crate / "src/lib.rs"
    lib.write_text(lib.read_text().replace('env!("K_ABI")',f'env!("{env}")').replace('"/port.rs"',f'"/{name}.rs"'))
    shutil.copyfile(root / "oracle/adapter/build.rs", crate / "build.rs")
    for prefix in ("bench_", "vectors_", "generated_", "probe_"):
        (crate / "examples" / (prefix + crate.name + ".rs")).unlink(missing_ok=True)


report["base_snapshot"]={root.name:check_base(root) for root in (api,engine)}
build(api, "sa")
build(engine, "she")
tree = Path(os.environ["RUST_TREE"]).absolute()
if tree.resolve() == workspace.resolve():
    raise ValueError("the reference tree must be separate from the scratch copy")
if not workspace.exists():
    shutil.copytree(tree, workspace, symlinks=True, ignore=shutil.ignore_patterns(".git","target"))
try:
    install(api, "session/api", "sa")
    install(engine, "session/host/engine", "she")
    for package in ["exact-session-api", "exact-session-host-engine", "exact-session-host-conformance"]:
        result = run(workspace, "cargo", "test", "--offline", "--locked", "-p", package)
        count = sum(map(int, re.findall(r"test result: ok\. (\d+) passed;", result)))
        assert count > 0
        report["passed"][package] = count
        print(package, count, flush=True)
finally:
    for rel in ("session/api", "session/host/engine"):
        for original in (tree / rel / "src").glob("*.rs"):
            destination = workspace / rel / "src" / original.name
            shutil.copyfile(original, destination)
            assert original.read_bytes() == destination.read_bytes()
        script = workspace / rel / "build.rs"
        if (tree / rel / "build.rs").exists():
            shutil.copyfile(tree / rel / "build.rs", script)
        else:
            script.unlink(missing_ok=True)
report["restored_reference"] = True
(work/"paired.json").write_text(json.dumps(report,indent=2)+"\n")
