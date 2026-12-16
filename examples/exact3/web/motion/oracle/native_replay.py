"""Rebuild the joined K archive in the copy and compare committed traces."""
import os
from pathlib import Path
import subprocess
import sys
import tempfile
from integration import abi_test
from join import source, DECL

fault = sys.argv[2] if len(sys.argv)==3 else None
browser = sys.argv[1:2] == ['--browser']
with tempfile.TemporaryDirectory() as tmp:
    path = Path(tmp)
    src = path/'webmotion.lsrk'
    body = source()
    if fault:
        (name, before, after), = [r[1:] for line in Path('oracle/audit.tsv').read_text().splitlines()
                                 if (r := line.split('\t'))[0] == fault]
        start = body.index('fn '+name+'(')
        end = DECL.search(body, start+1).start()
        fn = body[start:end]
        assert fn.count(before)==1 and before!=after
        body = body[:start]+fn.replace(before,after)+body[end:]
    flags = []
    if browser:
        body += Path("oracle/results.lsrk").read_text()
        body += abi_test(Path('oracle/wasm.jsonl').read_text().splitlines())
        body += Path('oracle/private.lsrk').read_text()
        body += Path('oracle/math.lsrk').read_text()
        flags = ['--cfg', 'browser_trace']
    src.write_text(body)
    subprocess.run([os.environ['LASER'], 'build', src, '--dev' if browser else '--release',
                    '--lean', '--emit-abi', path, '--static-lib', path/'libwm.a'], check=True)
    subprocess.run(['rustc', '--edition=2021', 'oracle/compare.rs', *flags, '-L', path,
                    '-lstatic=wm', '-o', path/'compare'], check=True,
                   env=dict(os.environ, BINDINGS=str(path/'webmotion.rs')))
    result = subprocess.run([path/'compare', 'oracle/trace.txt'], text=True, capture_output=True, timeout=300 if fault else 30)
    if fault:
        assert result.returncode == 101 and ('row ' in result.stderr or
                'assertion `left == right` failed' in result.stderr), (fault, result.stderr)
        print(fault, 'refused', result.stderr.strip().splitlines()[1])
    else:
        assert not result.returncode, result.stderr
