"""Toolchain settings local to graph's standalone programs."""
import os
from pathlib import Path
import subprocess
import sys
import tempfile

def native_linker():
    if sys.platform == "darwin":
        # clang -fuse-ld=lld finds ld64.lld on PATH. Use the SDK linker
        # for the native test arms and leave wasm-ld untouched.
        linker = subprocess.check_output(["xcrun", "--find", "ld"], text=True).strip()
        directory = Path(tempfile.mkdtemp(prefix="linker-"))
        (directory/"ld64.lld").symlink_to(linker)
        os.environ["PATH"] = str(directory) + os.pathsep + os.environ["PATH"]

def rust(*args, env=None):
    # The standalone rustc link must not hand LLVM bitcode to Apple ld.
    # Cargo test (including paid_by_use) still uses the workspace profile.
    from run import rust as build_rlib
    settings = dict(os.environ if env is None else env)
    settings["CARGO_PROFILE_RELEASE_LTO"] = "false"
    return build_rlib(*args, env=settings)
