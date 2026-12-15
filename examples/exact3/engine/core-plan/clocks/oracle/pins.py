"""Identify the installed toolchain each time we collect evidence."""
from pathlib import Path
import hashlib
import os
import platform
import re
import subprocess


def pins(rust, laser):
    env = os.environ
    pinfile = Path(env["KPORT"]) / "compiler-pin" if "KPORT" in env else None
    if env.get("K_PIN") or env.get("LASER_PIN"):
        pin = env.get("K_PIN") or env["LASER_PIN"]
        if pinfile and pinfile.is_file() and pinfile.read_text().strip()!=pin:
            raise RuntimeError("The installed compiler changed. Source the environment again.")
    elif pinfile and pinfile.is_file():
        pin = pinfile.read_text().strip()
    elif "LASER_COMMIT" in env:
        pin = env["LASER_COMMIT"]
    else:
        pin = subprocess.check_output(
            ["git", "-C", Path(laser).resolve().parent, "rev-parse", "HEAD"], text=True
        ).strip()
    exact = env.get("EXACT3_PIN")
    if not exact:
        exact = subprocess.check_output(["git", "-C", rust, "rev-parse", "HEAD"], text=True).strip()
    if not all(re.fullmatch(r"[a-f0-9]{40}", p) for p in [pin, exact]):
        raise ValueError("Supply the full compiler and Exact3 commit ids")
    version = subprocess.check_output(["rustc", "--version"], cwd=rust, text=True).strip()
    if version.split()[1] != "1.100.1":
        raise RuntimeError(f"Exact3 needs rustc 1.100.1, got {version}")
    return dict(exact3=exact, compiler=pin, rustc=version, host=platform.platform(),
                compiler_sha256=hashlib.sha256(Path(laser).read_bytes()).hexdigest())
