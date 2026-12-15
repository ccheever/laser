"""Build K without Rust, refresh private Rust observations, then compare both."""
import json
import os
import platform
from pathlib import Path
import re
import shutil
import subprocess
import sys

S = Path(os.environ["GM_WORK"])
laser = os.environ["LASER"]
mode = sys.argv[1] if len(sys.argv) > 1 else "check"
if mode not in ("check", "record", "replay", "bench", "build"):
    sys.exit("expected check, record, replay, bench or build")
commands = []
mac = platform.system() == "Darwin"


def run(args, log, *, expected_failure=False, **kwargs):
    p = subprocess.run(args, text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, **kwargs)
    (S / log).write_text(p.stdout)
    cmd = " ".join(map(str, args)).replace(str(S), "$GM_WORK").replace(laser, "$LASER")
    commands.append(dict(command=cmd, exit=p.returncode))
    if bool(p.returncode) != expected_failure:
        print(p.stdout[-4000:], file=sys.stderr)
        sys.exit(f"{cmd} returned {p.returncode}")
    return p.stdout


def workspace(name):
    tree = S / name
    src = Path(os.environ["RUST_TREE"]).resolve() / "gpu"
    if tree.exists():
        shutil.rmtree(tree)
    shutil.copytree(src, tree, ignore=shutil.ignore_patterns("target", ".git"))
    return tree


def add_module(tree, name, path):
    src = tree / "metal/src"
    with (src / "lib.rs").open("a") as lib:
        lib.write(f"\n#[cfg(test)] mod {name};\n")
    shutil.copyfile(path, src / (name + ".rs"))


def cargo(tree, *args):
    return ["cargo", "test", "--offline", "--locked", "--manifest-path", tree / "Cargo.toml",
            "-p", "exact-gpu-metal", *args]


def harvest():
    tree = workspace("oracle")
    add_module(tree, "gm_oracle", "oracle/harvest.rs")
    # Add the workspace's existing libm resolution to the test dependencies only.
    manifest = tree / "metal/Cargo.toml"
    manifest.write_text(manifest.read_text().replace("[dev-dependencies]", '[dev-dependencies]\nlibm = "=0.2.16"'))
    lock = tree / "Cargo.lock"
    prefix, suffix = lock.read_text().split('name = "exact-gpu-metal"')
    lock.write_text(prefix + 'name = "exact-gpu-metal"' + suffix.replace(' "objc2",', ' "libm",\n "objc2",', 1))
    result = run(cargo(tree, "--lib", "gm_oracle::", "--", "--nocapture"), "harvest.log")
    assert "test gm_oracle::ticks ... ok" in result
    for name in ["ticks.tsv"]:
        if mode == "record":
            shutil.copyfile(S / name, Path("oracle", name))
        assert (S / name).read_bytes() == Path("oracle", name).read_bytes(), name
    return dict(tests=int(re.search(r"test result: ok. (\d+) passed", result)[1]),
                platform_round_differences=int(re.search(r"platform round differences (\d+)",result)[1]))


def stage():
    files = Path("reports/join.txt").read_text().splitlines()
    for path in [Path("shared.lsrk"), Path("vendor/base/005/libm/integral.lsrk"),
                 *(Path("reports", file) for file in files)]:
        shutil.copyfile(path, S / path.name)
    return files


def build(files):
    text = run([laser, "build", S / files[-1], "--release", "--lean", "--emit-abi", S / "abi",
                "--static-lib", S / "libgm.a"], "lean.log")
    print(text.splitlines()[0], file=sys.stderr)
    approved, total = map(int, re.search(r"LEAN (\d+)/(\d+)", text).groups())
    return dict(approved=approved, residual=total-approved)


def replay_source():
    rows = Path("oracle/ticks.tsv").read_text().splitlines()
    body = ['from "ticks.lsrk" import gm_convert_ticks']
    for i in range(0, len(rows), 16):
        body += [f"pub fn test_gm_ticks_{i}() -> bool:"]
        for row in rows[i:i+16]:
            a,b,c,d,e,f,ans = map(int, row.split())
            body += [f"\tif gm_convert_ticks(start: {a}, end: {b}, cpu0: {c}, gpu0: {d}, cpu1: {e}, gpu1: {f})!={ans}: return false"]
        body += ["\treturn true"]
    (S / "replay.lsrk").write_text("\n".join(body) + "\n")
    return dict(ticks=len(rows))


def test(fault=False):
    output = run([laser, "test", S / "replay.lsrk", "--json"], "fault.log" if fault else "test.log",
                 expected_failure=fault)
    report = json.loads(output)
    if fault:
        assert report["failed"] > 0
        return report["failed"]
    assert report["ok"] and report["passed"] > 0 and len(report["arms"]) == 3
    print(report, file=sys.stderr)
    return dict(tests=report["passed"], arms=report["arms"])


def mutations():
    results = {}
    for file, old, new in [
        ("ticks", "now.cpu<=base.cpu", "now.cpu<base.cpu"),
        ("ticks", "end-start", "end-%start+%1"),
        ("ticks", "nanos>=18446744073709551616.0", "nanos>=9223372036854775808.0"),
    ]:
        path = S / (file + ".lsrk")
        text = path.read_text()
        assert text.count(old) == 1
        try:
            path.write_text(text.replace(old, new))
            results[f"{file}: {old} -> {new}"] = test(True)
        finally:
            path.write_text(text)
    return results


files = stage()
if mode == "replay":
    replay_source()
    test()
    sys.exit()
lean = build(files)
if mode == "bench":
    if mac:
        from bench import benchmark
        benchmark(S, workspace("bench"), cargo, run, add_module)
    else:
        print("not run (Apple-only Metal)")
    sys.exit()
if mode == "build":
    sys.exit()
oracle = harvest() if mac else "not run (Apple-only Metal)"
counts = replay_source()
replay = test()
refused = mutations()
evidence = dict(compiler=os.environ["K_PIN"], exact3=os.environ["EXACT3_PIN"],
                rustc=run(["rustc", "--version"], "rustc.log").strip(),
                host=[platform.system(),platform.machine()], commands=commands, rung1=lean,
                rung2=dict(oracle=oracle, vectors=counts, **replay, refused=refused), rung3="pending")
Path("evidence.json").write_text(json.dumps(evidence,indent=2) + "\n")
