"""Rebuild group B in the lead's join order, without reading root evidence."""
import hashlib
import json
import os
from pathlib import Path
import platform
import shlex
import shutil
import subprocess as sp
import sys

base = Path.cwd()
d = Path(os.environ["TMPDIR"]).resolve()
tree = Path(os.environ["RUST_TREE"]).resolve()
rust = tree / "store/web"
laser = os.environ["LASER"]
env = dict(os.environ)
proof = dict(compiler_pin=env["K_PIN"], rust_pin=env["EXACT3_PIN"], host=platform.platform(),
             rustc=sp.check_output(["rustc", "--version"], text=True).strip(),
             rung1={"commands": []}, rung2={"commands": []}, rung3={"commands": []})
providers = "vendor/api/utf8 vendor/api/bytes vendor/api/api vendor/api/batch vendor/files/utf8 vendor/files/files types A/crc A/eight A/format A/header A/manifest A/layout A/slot A/heads A/work".split()
files = [Path("..", name + ".lsrk") for name in providers] + [Path("rows.lsrk"), Path("order.lsrk")]
code = "\n".join(f.read_text() for f in files)
proof["sha256"] = hashlib.sha256(code.encode()).hexdigest()
src = d / "rows.lsrk"
src.write_text(code)


def run(rung, *args, cwd=base):
    cmd = shlex.join(list(map(str, args))).replace(laser, "$LASER").replace(str(d), "$TMPDIR").replace(str(tree), "$RUST_TREE")
    proof[rung]["commands"].append(cmd)
    p = sp.run(args, cwd=cwd, env=env, text=True, capture_output=True)
    if p.returncode:
        raise RuntimeError(cmd + "\n" + p.stderr + p.stdout)
    return p.stdout


def oracle():
    harness = d / "harness"
    shutil.copytree("oracle", harness, dirs_exist_ok=True)
    manifest = harness / "Cargo.toml"
    manifest.write_text(manifest.read_text().replace("RUST_TREE", str(tree)))
    (d / "source.rs").write_text(f'#[path="{rust}/src/rows.rs"] mod rows;\n')
    test = (rust / "tests/checks/rows.rs").read_text()
    (d / "random.rs").write_text(test[test.index("struct Random"):test.index("fn slice(")])
    env.update(ROW_SOURCE=str(d/"source.rs"), SW_ROWS=str(d/"random.rs"))
    return run("rung2", "cargo", "run", "--release", "--offline", "--locked", "--manifest-path", manifest)


def check():
    for target in ["native64", "wasm32"]:
        v = json.loads(run("rung1", laser, "verify", src, "--lean", "--target="+target, "--json"))
        assert v["ok"] and v["lean_certify_ok"]
        n = v["lean_approved_sites"]
        proof["rung1"][target] = dict(approved=n, residual=v["lean_total_sites"]-n)
        print(target, proof["rung1"][target], flush=True)
    tests = d / "replay.lsrk"
    vectors = oracle()
    (d / "vectors.lsrk").write_text(vectors)
    assert vectors == Path("oracle/vectors.lsrk").read_text()
    tests.write_text(code + "\n" + Path("oracle/replay.lsrk").read_text() + "\n" + vectors)
    report = json.loads(run("rung2", laser, "test", tests, "--json"))
    assert report["ok"] and report["passed"] == tests.read_text().count("pub fn test_sw_") > 0
    assert len(report["entries"]) == 1 and report["entries"][0]["status"] == "complete"
    proof["rung2"].update(tests=report["passed"], arms=report["arms"])
    print("Laser", report["passed"], report["arms"], flush=True)
    Path("evidence.json").write_text(json.dumps(proof, indent=2) + "\n")


if __name__ == "__main__":
    check()
