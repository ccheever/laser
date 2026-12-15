"""Expose rustup's bundled linker if Clang needs a versioned wasm-ld."""
from pathlib import Path
import os
import shutil
import subprocess

def command(*args):
    return subprocess.check_output(args, text=True).strip()

major = command('clang','-dumpversion').split('.')[0]
host = next(line.split()[1] for line in command('rustc','-vV').splitlines()
            if line.startswith('host:'))
bundled = Path(command('rustc','--print','sysroot'))/'lib/rustlib'/host/'bin/gcc-ld/wasm-ld'
linker = os.environ.get('WASM_LD') or shutil.which('wasm-ld-'+major) or shutil.which('wasm-ld') or bundled
dest = Path(os.environ['JV_OUT'])/'bin'
dest.mkdir(exist_ok=True)
for name in ('wasm-ld','wasm-ld-'+major):
    target = dest/name
    target.unlink(missing_ok=True)
    target.symlink_to(Path(linker).resolve())
