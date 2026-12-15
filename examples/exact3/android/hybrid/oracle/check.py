"""Reproduce the hybrid lead differential outside either source tree."""
import json
import os
from pathlib import Path
import platform
import re
import shutil
import subprocess
import sys

ROOT = Path.cwd()
WORK = Path(os.environ["TMPDIR"])
LASER = os.environ["LASER"]
LOG = []


def run(cmd, cwd=WORK, **kw):
    show = " ".join(map(str, cmd)).replace(str(WORK), "$WORK").replace(LASER, "$LASER").replace(str(ROOT), "$ROOT")
    print("+", show, flush=True)
    LOG.append(show)
    p = subprocess.run(cmd, cwd=cwd, text=True, stdout=subprocess.PIPE, **kw)
    if p.returncode:
        print(p.stdout, file=sys.stderr)
        raise SystemExit(p.returncode)
    return p.stdout


def workspace():
    # Keep paths seen by env! and include_str! identical relative to the workspace.
    source = Path(os.environ["RUST_TREE"]).resolve()
    tree = WORK / "stock"
    if tree.exists():
        shutil.rmtree(tree)
    tree.mkdir()
    for parent in (Path("."), Path("android")):
        for path in (source / parent).iterdir():
            if path.name in (".git", "target", "android", "hybrid"):
                continue
            (tree / parent / path.name).symlink_to(path)
        if parent == Path("."):
            (tree / "android").mkdir()
    pkg = tree / "android/hybrid"
    shutil.copytree(source / "android/hybrid", pkg)
    (pkg / "examples").mkdir(exist_ok=True)
    shutil.copyfile(ROOT / "oracle/harvest.rs", pkg / "examples/harvest.rs")
    return tree


def harvest():
    tree = workspace()
    flags = dict(os.environ, RUSTFLAGS="--cfg exact_native")
    out = run(["cargo", "run", "--profile", "test", "--offline", "--locked", "-p",
               "exact-android", "--example", "harvest"], tree, env=flags)
    (WORK / "actual.txt").write_text(out)
    return out


def compare(tree, mode):
    example = "android/hybrid/examples/compare.rs"
    shutil.copyfile(ROOT / "oracle/compare.rs", tree / example)
    env = dict(os.environ, RUSTFLAGS="--cfg exact_native", AH_ABI=str(WORK / "abi"),
               CARGO_PROFILE_DEV_DEBUG="0")
    output = run(["cargo", "rustc", "--offline", "--locked", "--message-format=json",
                  "--config", "profile.dev.package.exact-android.opt-level=3",
                  "-p", "exact-android", "--example", "compare", "--",
                  "-L", str(WORK), "-l", "static=fields"], tree, env=env)
    binary, = [r["executable"] for r in map(json.loads, output.splitlines())
               if r.get("executable") and r["target"]["name"] == "compare"]
    return run([binary, mode])


def modules():
    base = ROOT / "vendor/base/text.lsrk"
    latest = sorted((ROOT / "../../base/snapshot").glob("[0-9][0-9][0-9]"))
    if latest:
        same = [d.name for d in latest if (d / base.name).read_bytes() == base.read_bytes()]
        print("base/text.lsrk matches", same)
        assert latest[-1].name in same
    elif "KMUTATE_ROOT" not in os.environ:
        raise SystemExit("missing published base snapshot")
    for path in [base, ROOT / "types.lsrk", *sorted((ROOT / "lead").glob("*.lsrk"))]:
        shutil.copyfile(path, WORK / path.name)
    imports = []
    code = []
    for path in sorted((ROOT / "lead").glob("*.lsrk")):
        for line in path.read_text().splitlines():
            if line.startswith("from "):
                if not any(f'"{p.name}"' in line for p in (ROOT / "lead").glob("*.lsrk")):
                    imports.append(line)
            else:
                code.append(line)
    (WORK / "hybrid.lsrk").write_text("\n".join(imports + code) + "\n")
    (WORK / "abi").mkdir(exist_ok=True)


def build():
    results = {}
    for target, extra in [
        ("native", ["--static-lib", "libfields.a", "--emit-abi", "abi"]),
        ("wasm32", ["--target=wasm32", "-o", "fields.wasm"]),
    ]:
        out = run([LASER, "build", "hybrid.lsrk", "--release", "--lean", *extra])
        print(out)
        approved, total = map(int, re.search(r"LEAN (\d+)/(\d+)", out).groups())
        results[target] = dict(approved=approved, residual=total - approved)
    return results


def literal(name, buf):
    raw = "".join(f"\\x{b:02x}" for b in buf)
    return f'const AH_{name}: Slice[u8]=b"{raw}"\n'


def unhex(s):
    return b"" if s in ("!", "-") else bytes.fromhex(s)


def replay(vectors):
    import struct
    tables = {"T":bytearray(), "U":bytearray()}
    for line in vectors.splitlines():
        tag, *items = line.split()
        buf = tables[tag]
        if tag == "T":
            buf.extend(struct.pack("<17I", *map(int, items)))
        if tag == "U":
            units, want = map(unhex, items)
            n = 0xffffffff if items[1]=="!" else len(want)
            buf.extend(struct.pack("<II", len(units), n) + units + want)
    headers = []
    code = []
    for path in sorted((ROOT / "oracle").glob("*_test.lsrk")):
        for line in path.read_text().splitlines():
            (headers if line.startswith("from ") else code).append(line)
    constants = [literal(name, buf) for name, buf in tables.items()]
    (WORK / "replay.lsrk").write_text("\n".join(headers + constants + code) + "\n")
    out = run([LASER, "test", "replay.lsrk"])
    print(out)
    passed, total = map(int, re.search(r"(\d+)/(\d+) passed", out).groups())
    assert total == passed > 0
    return dict(vectors=len(vectors.splitlines()), tests=passed, arms=3)


def main():
    mode = sys.argv[1] if len(sys.argv) > 1 else "check"
    modules()
    if mode == "bench":
        build()
        print(compare(workspace(), mode))
        return
    if mode == "build":
        build()
        return
    path = ROOT / "oracle/vectors.txt"
    if mode == "replay":
        replay(path.read_text())
        return
    assert mode == "check"
    if harvest() != path.read_text():
        raise SystemExit("Rust vectors changed. Inspect $WORK/actual.txt")
    evidence = dict(compiler=os.environ["K_PIN"], exact3=os.environ["EXACT3_PIN"],
                    rustc=run(["rustc", "--version"]).strip(), host=platform.platform())
    evidence["rung1"] = build()
    evidence["differential"] = replay(path.read_text())
    evidence["wasm_vectors"] = int(run(["node", str(ROOT / "oracle/wasm.js"), str(path)]))
    assert evidence["wasm_vectors"] == evidence["differential"]["vectors"]
    evidence["commands"] = LOG
    (ROOT / "evidence.json").write_text(json.dumps(evidence, indent=2) + "\n")


if __name__ == "__main__":
    main()
