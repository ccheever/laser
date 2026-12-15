"""Compile the lane's libraries and replay stock answers in scratch."""
import csv
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import shlex
import shutil
import struct
import subprocess
import sys

lane = Path(os.environ["LANE_ROOT"])
root = Path.cwd()
work = lane / "scratch/forma"
rust = lane / "rust"
laser = os.environ["LASER"]
abi = work / "abi"
oracle = root / "oracle"
arms = ["native-o3", "native-asan-ubsan", "pilot"]
report = {
    "rust_pin": "fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f",
    "compiler_pin": (Path(os.environ["KPORT"]) / "compiler-pin").read_text().strip(),
    "host": platform.platform(), "crate_rung3": False, "failures": [],
    "rung1": {}, "rung2": {}, "wasm32": {}, "rung3": {"suites": {}},
}
stage = report["rung1"]


def run(*args, cwd=root, reject=False, env=None):
    cmd = shlex.join(list(map(str, args)))
    if env:
        cmd = " ".join(f"{k}={shlex.quote(v)}" for k, v in env.items()) + " " + cmd
    if cwd != root:
        cmd = f"cd {cwd} && " + cmd
    cmd = cmd.replace(laser, "$LASER").replace(str(lane), "$LANE_ROOT")
    stage.setdefault("commands", []).append(cmd)
    p = subprocess.run(args, cwd=cwd, env=dict(os.environ, **(env or {})), text=True,
                       stdout=subprocess.PIPE, stderr=subprocess.PIPE)
    if bool(p.returncode) != reject:
        raise RuntimeError(f"{cmd} exited {p.returncode}\n{p.stdout}\n{p.stderr}")
    return p.stdout


def write(path, content):
    if not path.exists() or path.read_text() != content:
        path.parent.mkdir(exist_ok=True, parents=True)
        path.write_text(content)


def workspace(name):
    # Contract lowering needs route but does not use route's dev-only engine.
    dst = work / name
    if dst.exists():
        shutil.rmtree(dst)
    shutil.copytree(rust, dst, symlinks=True)
    manifest = (rust / "Cargo.toml").read_text()
    members = ["forma", "contract/lower"]
    projected = '[workspace]\nresolver="2"\nmembers=' + json.dumps(members) + "\n"
    for section in ["workspace.package", "profile.release", "profile.release.build-override"]:
        heading = "[" + section + "]"
        projected += heading + manifest.split(heading)[1].split("\n\n")[0] + "\n"
    write(dst / "Cargo.toml", projected)
    seen = set()
    pending = [dst / d for d in members]
    while pending:
        path = pending.pop()
        if path in seen:
            continue
        seen.add(path)
        cargo = path / "Cargo.toml"
        text = cargo.read_text()
        if path.relative_to(dst).as_posix() not in members:
            text = re.sub(r'(?ms)^\[[^\n]*dev-dependencies\].*?(?=^\[|\Z)', '', text)
            write(cargo, text)
        for dep in re.findall(r'^\w[\w-]* *= *\{[^}\n]*path *= *"([^"]+)"', text, re.M):
            pending.append((path / dep).resolve())
    pinned = (rust / "Cargo.lock").read_text()
    lock = (oracle / "Cargo.lock").read_text()
    for package in lock.split("[[package]]")[1:]:
        assert package.split("dependencies =")[0].strip() in pinned, package
    write(dst / "Cargo.lock", lock)
    return dst


def cargo(folder, action, *args, env=None):
    return run("cargo", action, "--offline", "--locked", "--release", *args, cwd=folder,
               env={"CARGO_PROFILE_RELEASE_LTO": "off", **(env or {})})


def verify(path, target):
    out = json.loads(run(laser, "verify", path, "--target="+target, "--lean", "--json"))
    assert out["ok"] and out["lean_certify_ok"] and out["verification_mode"] == "lean4"
    a, total = out["lean_approved_sites"], out["lean_total_sites"]
    stage[target] = dict(approved=a, residual=total-a, functions=out["total_fns"])


def build(body):
    src = work / "forma.lsrk"
    write(src, body)
    stage["sha256"] = hashlib.sha256(body.encode()).hexdigest()
    verify(src, "native64")
    output = json.loads(run(laser, "build", src, "--release", "--lean", "--emit-abi", abi,
                            "--static-lib", abi / "libforma.a", "--json"))
    assert output["ok"] and output["verification_mode"] == "lean4"


def blob(name, data):
    encoded = "".join(f"\\x{b:02x}" for b in data)
    return f'const FORMA_{name}: Slice[u8]=b"{encoded}"\n'


def vectors(stock):
    write(stock / "forma/examples/name.rs", (oracle / "name.rs").read_text())
    raw = cargo(stock, "run", "-p", "exact-forma", "--example", "name")
    assert raw and raw == (oracle / "name.txt").read_text(), "Rust name fixture drift"
    rows = [bytes.fromhex(s) for s in raw.splitlines()]
    stage["vectors"] = {"names": len(rows)}
    data = b"".join(struct.pack("<I", len(row)-1)+row for row in rows)
    return blob("NAMES", data) + (oracle / "name.lsrk").read_text()


def replay(body, tests):
    src = work / "replay.lsrk"
    write(src, body+tests)
    result = json.loads(run(laser, "test", src, "--json"))
    assert result["ok"] and result["arms"] == arms and result["passed"] > 0
    stage.update(arms=arms, passed=result["passed"], refused=[])
    for label, before, after in csv.reader(open(oracle / "mutations.tsv"), delimiter="\t"):
        assert body.count(before) == 1 and before != after, label
        mutant = work / (label + ".lsrk")
        write(mutant, body.replace(before, after) + tests)
        result = json.loads(run(laser, "test", mutant, "--json", reject=True))
        assert result["arms"] == arms and result["failed"] and not result["ok"], result
        stage["refused"].append(label)


def wasm():
    verify(work / "forma.lsrk", "wasm32")
    for name in ["forma", "replay"]:
        dest = work / (name + ".wasm")
        data = json.loads(run(laser, "build", work / (name + ".lsrk"), "--release", "--lean",
                              "--target=wasm32", "-o", dest, "--json"))
        assert data["ok"]
        stage[name+"_bytes"] = data["wasm_bytes"]
    stage["tests"] = json.loads(run("node", oracle / "wasm.mjs", work / "replay.wasm"))
    assert len(stage["tests"]) == report["rung2"]["passed"]


def benchmark(stock):
    examples = stock / "forma/examples"
    for file in ["bench.rs", "name.txt"]:
        write(examples / file, (oracle / file).read_text())
    write(examples / "bindings/forma.rs", (abi / "forma.rs").read_text())
    cargo(stock, "rustc", "-p", "exact-forma", "--example", "bench", "--",
          "-Lnative="+str(abi), "-lstatic=forma")
    binary = Path(os.environ["CARGO_TARGET_DIR"]) / "release/examples/bench"
    samples = []
    check = None
    for n in range(9):
        order = ["stock", "k", "control"]
        order = order[n % 3:] + order[:n % 3]
        if n % 2:
            order.reverse()
        sample = {}
        for key in order:
            cmd = ["/usr/bin/time", "-l", str(binary), key]
            stage["commands"].append(shlex.join(cmd).replace(str(lane), "$LANE_ROOT"))
            p = subprocess.run(cmd, capture_output=True, text=True, check=True)
            ns, count, digest = map(int, p.stdout.split())
            if check is None:
                check = count, digest
            assert check == (count, digest)
            rss = int(re.search(r"(\d+)\s+maximum resident set size", p.stderr)[1])
            sample[key] = {"ns": ns, "rss_bytes": rss}
        samples.append(sample)
        print(json.dumps(sample), flush=True)
    stage.update(workload="corpus_names", samples=samples, operations=count, checksum=digest)


def main():
    global stage
    work.mkdir(exist_ok=True)
    abi.mkdir(exist_ok=True)
    ar = work / "ar"
    if not ar.exists():
        ar.symlink_to(shutil.which("llvm-ar"))
    os.environ["PATH"] = str(work) + ":" + os.environ["PATH"]
    stock = workspace("stock")
    body = Path("core/name.lsrk").read_text()
    build(body)
    if sys.argv[1:] == ["bench"]:
        stage = report["bench"] = {}
        benchmark(stock)
        return
    assert not sys.argv[1:]
    stage = report["rung2"]
    replay(body, vectors(stock))
    stage = report["wasm32"]
    wasm()


if __name__ == "__main__":
    try:
        main()
    except Exception as e:
        report["failures"].append(str(e))
        raise
    finally:
        print(json.dumps({k: v for k, v in report["rung2"].items() if k != "commands"}))
        write(root / ("baseline.json" if sys.argv[1:] == ["bench"] else "evidence.json"), json.dumps(report, indent=2)+"\n")
