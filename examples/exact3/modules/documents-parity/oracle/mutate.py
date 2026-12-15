"""Replay committed vectors in kmutate's working copy."""
from pathlib import Path
import os
import subprocess
import tempfile


def canonical(text):
    return text.expandtabs(2).strip() + '\n'


def join():
    paths = Path('oracle/order').read_text().splitlines()
    return '\n'.join(canonical(Path(p).read_text().removeprefix('from "fields.lsrk" import base_Decimal, base_Width\n')) for p in paths)


def tests():
    extra = Path('oracle/limits.lsrk')
    return Path('oracle/vectors.txt').read_text() + ('\n' + canonical(extra.read_text()) if extra.exists() else '')


if __name__ == '__main__':
    target = Path(os.environ['CARGO_TARGET_DIR']).resolve()
    target.mkdir(exist_ok=True, parents=True)
    with tempfile.TemporaryDirectory(dir=target) as tmp:
        src = Path(tmp) / 'trial.lsrk'
        wasm = src.with_suffix('.wasm')
        src.write_text(join() + '\n' + tests())
        subprocess.run([os.environ['LASER'], 'build', src, '--dev', '--lean',
                        '--target=wasm32', '-o', wasm], check=True, timeout=120, cwd=tmp)
        output = subprocess.check_output(['node', 'oracle/wasm.js', wasm], text=True, timeout=20)
        assert int(output.split()[-1]) == tests().count('pub fn test_')
