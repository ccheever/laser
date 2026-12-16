"""Read the compiler identity from the executable, even in a source archive."""
from pathlib import Path
import os
import re


def identify(c):
    version = c.run(c.laser, "--version").strip()
    commit = re.search(r"(?:^|\s)git=([0-9a-f]{40})(?:\s|$)", version)
    assert commit and commit[1] == os.environ["K_PIN"], version
    c.report["compiler_pin"] = commit[1]
    if not c.standalone:
        c.report["rustc"] = c.run("rustc", "--version").strip()
        assert c.report["rustc"].split()[1] == os.environ["RUSTUP_TOOLCHAIN"]
        assert c.report["rust_pin"]


def output(name):
    folder = Path(os.environ["CARGO_TARGET_DIR"]) / "timelines-evidence"
    folder.mkdir(parents=True, exist_ok=True)
    return folder / name
