#!/usr/bin/env python3
"""Select the SDK compiler and linker only for native test executables."""
import os, subprocess, sys, tempfile
from contextlib import contextmanager
from pathlib import Path

@contextmanager
def native_env():
    if sys.platform != 'darwin':
        yield None
        return
    # Homebrew lld 21 cannot parse some architectures in the macOS 27
    # SDK stubs. Use Apple's matched compiler, linker and sanitizer runtime.
    cc=subprocess.check_output(['xcrun','--find','clang'],text=True).strip()
    with tempfile.TemporaryDirectory() as scratch:
        (Path(scratch)/'clang').symlink_to(Path(__file__).resolve())
        yield dict(os.environ,CD_NATIVE_CLANG=cc,PATH=scratch+os.pathsep+os.environ['PATH'])

if __name__=='__main__':
    cc=os.environ['CD_NATIVE_CLANG']
    args=[arg for arg in sys.argv[1:] if arg!='-fuse-ld=lld']
    os.execv(cc,[cc,*args])
