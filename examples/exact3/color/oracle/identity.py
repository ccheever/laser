"""Bind the reference and binaries actually used to their recorded identities."""
import hashlib
import json
import os
from pathlib import Path
import subprocess
import re


def digest(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


def rust_files(tree):
    files = [tree/name for name in ("Cargo.lock", "Cargo.toml", "rust-toolchain.toml")]
    for crate in ["color", "num", "motion"]:
        files.extend(p for p in (tree/crate).rglob("*") if p.is_file() and
                     "target" not in p.relative_to(tree).parts)
    return {str(p.relative_to(tree)): digest(p) for p in sorted(files)}


def identify(tree):
    known = json.loads(Path("oracle/pins.json").read_text())
    actual = rust_files(tree)
    for path, sha in known["files"].items():
        if actual.get(path) != sha:
            raise ValueError(f"Rust pin mismatch in {path}")
    if set(actual) != set(known["files"]):
        raise ValueError("unexpected Rust inputs " + str(set(actual)-set(known["files"])))
    if (tree/".git").exists():
        head = subprocess.check_output(["git","-C",tree,"rev-parse","HEAD"],text=True).strip()
        if head != known["rust"]:
            raise ValueError("Rust HEAD mismatch " + head)
    channel = re.search(r'^channel\s*=\s*"([^"]+)"', (tree/"rust-toolchain.toml").read_text(), re.M)[1]
    for tool in ("rustc", "cargo"):
        version = subprocess.check_output([tool,"--version"], text=True).strip()
        if version.split()[1] != channel:
            raise ValueError(f"{version} differs from pinned toolchain {channel}")
    return dict(rust_pin=known["rust"], source_sha256=actual, **tools())


def tools():
    known = json.loads(Path("oracle/pins.json").read_text())
    hashes = {name: digest(os.environ[name]) for name in ("LASER","LASER_LEAN_CHECK")}
    for key,value in hashes.items():
        wanted = os.getenv(key+"_SHA256")
        if wanted and wanted != value:
            raise ValueError("tool hash mismatch for " + key)
    declared = os.getenv("K_PIN") or os.environ["LASER_PIN"]
    if os.getenv("LASER_PIN", declared) != declared:
        raise ValueError("conflicting compiler pins")
    if os.getenv("KPORT"):
        path = Path(os.environ["KPORT"])/"compiler-pin"
        if path.exists():
            local = path.read_text().strip()
            if declared and declared != local:
                raise ValueError("conflicting compiler pins")
            declared = local
    if declared and declared != known["compiler"]:
        raise ValueError("unexpected compiler pin " + declared)
    same = hashes == known["tools"]
    if not same and any(hashes[k] == known["tools"][k] for k in hashes):
        raise ValueError("mismatched compiler and checker pair")
    # A second host can use a separately built compiler. Do not claim that
    # its source revision was verified from an unrelated checkout's HEAD.
    return dict(compiler_pin=declared,
                compiler_identity="matched binary pair" if same else "different build, SHA256 only",
                tool_sha256=hashes)
