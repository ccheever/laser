"""Rebuild the joined K archive in the copy and compare committed traces."""
import os
from pathlib import Path
import subprocess
import sys
import tempfile
from integration import abi_test
from join import source

browser = sys.argv[1:] == ['--browser']
with tempfile.TemporaryDirectory() as tmp:
    path = Path(tmp)
    src = path/'webmotion.lsrk'
    body = source()
    flags = []
    if browser:
        body += Path("oracle/results.lsrk").read_text()
        body += abi_test(Path('oracle/wasm.jsonl').read_text().splitlines())
        body += Path('oracle/private.lsrk').read_text()
        flags = ['--cfg', 'browser_trace']
    src.write_text(body)
    subprocess.run([os.environ['LASER'], 'build', src, '--dev' if browser else '--release',
                    '--lean', '--emit-abi', path, '--static-lib', path/'libwm.a'], check=True)
    subprocess.run(['rustc', '--edition=2021', 'oracle/compare.rs', *flags, '-L', path,
                    '-lstatic=wm', '-o', path/'compare'], check=True,
                   env=dict(os.environ, BINDINGS=str(path/'webmotion.rs')))
    subprocess.run([path/'compare', 'oracle/trace.txt'], check=True, timeout=30)
