"""Identify the compiler executable even without a Git checkout."""
import os, re

def compiler(run, laser):
    version = run(laser, "--version").strip()
    commit = re.search(r"\bgit=([0-9a-f]{40})\b", version)
    source = re.search(r"\bsource=([0-9a-f]{64})\b", version)
    assert commit and source, version
    for key in ("K_PIN", "LASER_PIN"):
        if key in os.environ:
            assert commit[1] == os.environ[key], (key, version)
    return dict(pin=commit[1], source=source[1], version=version)
