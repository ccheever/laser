#!/usr/bin/env python3
# Distro Clang requests a versioned wasm-ld. Rust supplies the unversioned driver.
import os
import subprocess
import sys
from pathlib import Path

lib = Path(subprocess.check_output(["rustc", "--print", "target-libdir"], text=True).strip())
driver = lib.parent / "bin/gcc-ld/wasm-ld"
os.execv(driver, [str(driver), *sys.argv[1:]])
