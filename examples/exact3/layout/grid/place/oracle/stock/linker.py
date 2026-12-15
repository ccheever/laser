"""Select a WebAssembly linker without assuming a system LLD installation."""
import os
from pathlib import Path
import shutil
import subprocess


def configure(work):
    # Some Clang packages look only for a versioned wasm-ld sibling. The
    # pinned Rust distribution ships its own driver for the wasm flavor.
    cc = os.environ.get("LASER_WASM_CC") or "clang"
    lib = Path(subprocess.check_output(["rustc", "--print", "target-libdir"], text=True).strip())
    bundled = lib.parent / "bin" / "gcc-ld" / "wasm-ld"
    if bundled.is_file() and os.access(bundled, os.X_OK):
        linker = str(bundled)
        source = "rustc --print target-libdir"
    elif shutil.which("wasm-ld"):
        linker = str(Path(shutil.which("wasm-ld")).absolute())
        source = "PATH"
    else:
        # Clang may still have its versioned sibling. The real Wasm build
        # and execution remain mandatory, including in this case.
        return {"source": "clang default"}
    wrapper = work / "wasm-cc"
    wrapper.write_text('#!/usr/bin/env bash\nexec "$GD_CLANG" "-fuse-ld=$GD_WASM_LD" "$@"\n')
    wrapper.chmod(0o700)
    os.environ.update(GD_CLANG=cc, GD_WASM_LD=linker, LASER_WASM_CC=str(wrapper))
    version = subprocess.check_output([linker, "--version"], text=True).strip()
    return {"source": source, "version": version.split(" (")[0]}
