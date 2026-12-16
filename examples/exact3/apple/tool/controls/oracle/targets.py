"""Keep Rust's test target selection separate from portable K replays."""
import os
from pathlib import Path
import re

import check


def rust_os():
    args = ["rustc", "--print", "cfg"]
    if os.environ.get("CARGO_BUILD_TARGET"):
        args.extend(["--target", os.environ["CARGO_BUILD_TARGET"]])
    target, = re.findall(r'^target_os="([^"]+)"$', check.run(args), re.MULTILINE)
    return target


def mac_suite(name, target):
    path = Path("apple/tool/tests") / (name + ".rs")
    with (Path(os.environ["RUST_TREE"]) / path).open() as stream:
        if stream.readline().strip() != '#![cfg(target_os = "macos")]':
            raise ValueError(f"review target selection for {path}")
    info = dict(suite=str(path), target_os=target, required_os="macos")
    if target != "macos":
        info["skipped"] = 'Rust suite requires cfg(target_os = "macos")'
        print(path, info["skipped"], "on", target, flush=True)
    return info
