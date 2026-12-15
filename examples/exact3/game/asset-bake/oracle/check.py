"""Run in the crate directory. All transient files live below CARGO_TARGET_DIR."""
import collections
import gzip
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import shutil
import subprocess
import sys

env = os.environ
laser = env["LASER"]
d = Path(env["S"])
target = Path(env["CARGO_TARGET_DIR"])
mode = sys.argv[1]
commands = []


def run(*args, cwd=None):
    command = list(map(str, args))
    commands.append(" ".join(command).replace(str(d), "$S").replace(laser, "laser").replace(str(target), "$CARGO_TARGET_DIR"))
    print(commands[-1][:160], flush=True)
    return subprocess.check_output(command, cwd=cwd, text=True)


def literal(data):
    return 'b"' + ''.join(f'\\x{x:02x}' for x in data) + '"'


def replay(line):
    kind, *args = line.split(' ')
    if kind == 'adler':
        answer, data = args
        return f'return ab_adler32({literal(bytes.fromhex(data))})=={answer}'
    raise ValueError(kind)


def emit(rows):
    cases = {}
    for i, line in enumerate(rows):
        name = f"test_ab_{line.split()[0]}_{i}"
        cases[name] = f'@export_abi\npub fn {name}() -> bool:\n\t{replay(line)}\n'
    return cases


def rust(name):
    root = Path(env["RUST_TREE"]) / "game/asset-bake"
    profile = "release" if name == "bench" else "debug"
    flags = ["--release"] if profile == "release" else []
    run("cargo", "build", "--locked", "--offline", "-p", "exact-game-asset-bake", *flags, cwd=root)
    lib = target / profile
    shutil.copy(root / "tests/common/encode.rs", d)
    shutil.copy(f"oracle/{name}.rs", d)
    deps = []
    for folder in [lib / "deps", *lib.glob("build/*/*/out")]:
        deps += ["-L", "dependency=" + str(folder)]
    run("rustc", "--edition=2021", "-O", "-C", "overflow-checks=yes",
        d / (name + ".rs"), "--extern", f"exact_game_asset_bake={lib}/libexact_game_asset_bake.rlib",
        *deps, "-L", d, "-l", "static=bake", "-o", d / name)
    return run(d / name)


src = '\n'.join(Path(p).read_text() for p in Path('modules').read_text().split())
unit = d / "bake.lsrk"
unit.write_text(src)
if mode == "replay":
    rows = gzip.decompress(Path("oracle/vectors.gz").read_bytes()).decode().splitlines()
    unit.write_text(src + '\n' + '\n'.join(emit(rows).values()))
    print(run(laser, "test", unit))
    sys.exit()
run(laser, "build", unit, "--release", "--lean", "--emit-abi", d / "abi",
    "--static-lib", d / "libbake.a")
if mode == 'k':
    sys.exit()
if mode == 'bench':
    print(rust("bench"))
    sys.exit()
report = dict(exact3=env["EXACT3_PIN"], laser=env["K_PIN"], host=platform.platform(),
              rustc=run("rustc", "--version").strip(), source_sha256=hashlib.sha256(src.encode()).hexdigest())
lean = {}
for arch in ["native64", "wasm32"]:
    v = json.loads(run(laser, "verify", unit, "--lean", "--target="+arch, "--json"))
    assert v["ok"] and v["lean_certify_ok"]
    n = v["lean_approved_sites"]
    lean[arch] = dict(functions=v["total_fns"], approved=n, residual=v["lean_total_sites"]-n)
report["1"] = dict(commands=commands[:], **lean)
commands.clear()
vectors = rust("vectors")
fixture = Path("oracle/vectors.gz")
if mode == "harvest":
    fixture.write_bytes(gzip.compress(vectors.encode(), mtime=0))
assert gzip.decompress(fixture.read_bytes()) == vectors.encode(), "oracle drift"
cases = emit(vectors.splitlines())
suite = d / "suite.lsrk"
suite.write_text(src + '\n' + '\n'.join(cases.values()))
log = run(laser, "test", suite)
(d / "test.log").write_text(log)
print(log[-350:])
a, b = map(int, re.search(r'(\d+)/(\d+) passed', log).groups())
assert a == b == len(cases) > 0
run(laser, "build", suite, "--target=wasm32", "--lean", "--release", "-o", d / "suite.wasm")
wasm = int(run("node", "oracle/wasm.mjs", d / "suite.wasm"))
assert wasm == a
mutants = []
for group, before, after in [
        ("adler", "b+=a", "b+=1"),
]:
    bad = d / f"bad_{group}.lsrk"
    assert before in src
    probe = next(code for key, code in cases.items() if key.startswith("test_ab_"+group+"_"))
    bad.write_text(src.replace(before, after, 1) + '\n' + probe)
    try:
        run(laser, "test", bad)
    except subprocess.CalledProcessError as err:
        if "FAIL test_ab_" not in err.output:
            print(err.output)
            raise
        mutants.append(before)
    else:
        raise RuntimeError("survived " + before)
report["2"] = dict(commands=[cmd.split(" -L ")[0] for cmd in commands], parity=a, wasm=wasm,
                   vectors=collections.Counter(row.split()[0] for row in vectors.splitlines()),
                   refused=mutants, vectors_sha256=hashlib.sha256(vectors.encode()).hexdigest())
report["3"] = dict(commands=[], tests=0)
Path("evidence.json").write_text(json.dumps(report, indent=2) + '\n')
