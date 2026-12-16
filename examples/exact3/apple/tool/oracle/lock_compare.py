"""Compare every projected Cargo.lock document with the pinned Rust TOML."""
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys

import compiler_guard


def digest(data):
    return hashlib.sha256(data).hexdigest()


def split(data):
    at = 0
    while at < len(data):
        if at + 4 > len(data):
            raise ValueError("truncated record length")
        size = int.from_bytes(data[at:at + 4], "little")
        at += 4
        if at + size > len(data):
            raise ValueError("truncated record payload")
        yield data[at:at + size]
        at += size


def compare(run, cargo, oracle, lock):
    # Use the exact toml library and transitive dependencies from the
    # original tool's locked build. Do not resolve another dependency graph.
    libs = list((cargo / "debug").rglob("*.rlib"))
    candidates = [p for p in libs if p.name.startswith("libtoml-")]
    if len(candidates) != 1:
        raise ValueError("provide a clean exact-apple-tool Cargo target with one toml rlib")
    reference = ["rustc", "--edition=2021", oracle / "lock_reference.rs",
                 "--extern", "toml=" + str(candidates[0]), "-o", "reference"]
    for parent in sorted({p.parent for p in libs}):
        reference += ["-L", "dependency=" + str(parent)]
    folder = run / "lock-compare"
    folder.mkdir(exist_ok=True)
    joined = run / "joined"
    env = os.environ.copy()
    if env.get("AT_SDKROOT"):
        env["SDKROOT"] = env["AT_SDKROOT"]
    def call(args, **kwargs):
        return subprocess.run(args, check=True, cwd=folder, env=env, **kwargs)
    call(reference)
    call([folder / "reference", lock, folder])
    expected = (folder / "rust.bin").read_bytes()
    records = list(split(expected))
    if not records:
        raise ValueError("missing common document")
    call(["cc", "-O2", "-I", joined / "abi", oracle / "lock_compare.c",
          joined / "libat.a", "-o", "native"])
    commands = {"native": [folder / "native", lock],
                "wasm": ["node", oracle / "lock_compare.js", joined / "joined.wasm", lock]}
    for target, command in commands.items():
        data = call(command, stdout=subprocess.PIPE).stdout
        (folder / (target + ".bin")).write_bytes(data)
        if data != expected:
            candidate = list(split(data))
            for index, (before, after) in enumerate(zip(records, candidate)):
                if before != after:
                    raise ValueError(f"{target} differs at document {index}")
            raise ValueError(f"{target} returned {len(candidate)} documents, expected {len(records)}")
    return dict(lock_sha256=digest(lock.read_bytes()), documents=len(records),
                packages=len(records)-1, bytes=len(expected), framed_sha256=digest(expected),
                native=len(records), wasm=len(records))


if __name__ == "__main__":
    if len(sys.argv) != 2:
        raise SystemExit("pass the tool reference build's Cargo target directory")
    pin = compiler_guard.identity()
    work = Path(os.environ["AT_WORK"]).resolve()
    build = json.loads((work / "joined-targets.json").read_text())
    if build["failures"] or any(build[k] != v for k, v in pin.items()):
        raise ValueError("need a passing targets check on the current compiler")
    if build["exact3_pin"] != os.environ["EXACT3_PIN"]:
        raise ValueError("different reference pin")
    graph = build["joined"]["sha256"]
    if digest((work / "joined/apple_join.lsrk").read_bytes()) != graph:
        raise ValueError("joined source changed")
    result = compare(work, Path(sys.argv[1]).resolve(), Path(__file__).resolve().parent,
                     Path(os.environ["RUST_TREE"]).resolve() / "Cargo.lock")
    compiler_guard.verify(pin)
    report = dict(**pin, exact3_pin=build["exact3_pin"], graph=graph, **result)
    (work / "lock-compare.json").write_text(json.dumps(report, indent=2) + "\n")
    print(result)
