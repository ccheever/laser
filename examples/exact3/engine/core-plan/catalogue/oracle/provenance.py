"""Attest the tools actually selected and check all published base copies."""
from pathlib import Path
import hashlib, os, shutil, subprocess, sys


def compiler(laser):
    path = Path(shutil.which(laser) or laser).resolve(strict=True)
    pin = os.environ.get("K_PIN") or os.environ["LASER_PIN"]
    # A checkout built in target/release can identify its revision directly.
    # An installed executable has only the supplied pin and its content hash.
    source = next((p for p in path.parents if (p/".git").exists()), None)
    if source and (source/"crates").is_dir():
        rev = subprocess.check_output(["git","rev-parse","HEAD"], cwd=source, text=True).strip()
        if rev != pin:
            raise RuntimeError(f"compiler checkout {rev} differs from environment {pin}")
        method = "checkout and environment"
    else:
        method = "environment, installed executable"
    return dict(compiler=pin, compiler_origin=method,
                compiler_sha256=hashlib.sha256(path.read_bytes()).hexdigest())


def snapshots():
    snapshots = sorted(Path("../../../base/snapshot").glob("[0-9][0-9][0-9]"))
    latest = snapshots[-1]
    matches = {}
    for copy in sorted(Path("vendor/base").rglob("*.lsrk")):
        name = Path(*copy.parts[3:])
        data = copy.read_bytes()
        same = [d.name for d in snapshots if (d/name).is_file() and (d/name).read_bytes()==data]
        print(copy, "matches", ",".join(same) or "none", file=sys.stderr)
        if latest.name not in same:
            raise RuntimeError(f"{copy} differs from {latest.name}/{name}")
        matches[str(copy)] = same
    assert matches
    return matches


def linker():
    if not shutil.which("wasm-ld"):
        sysroot = Path(subprocess.check_output(["rustc","--print","sysroot"],text=True).strip())
        host = subprocess.check_output(["rustc","-vV"],text=True).split("host: ")[1].splitlines()[0]
        directory = sysroot/"lib"/"rustlib"/host/"bin"/"gcc-ld"
        if (directory/"wasm-ld").is_file():
            os.environ["PATH"] = str(directory) + os.pathsep + os.environ["PATH"]
    if not shutil.which("wasm-ld"):
        raise RuntimeError("wasm-ld unavailable in PATH and rustc sysroot")
