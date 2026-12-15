"""Small self-contained codec replay for kmutate copies."""
import os
from host import test_environment
import struct
import subprocess
import tempfile
from pathlib import Path


def vectors(name):
    words = Path(f'oracle/{name}.txt').read_text().split()
    data = b''.join(struct.pack('<Q', int(x, 16)) for x in words)
    literal = ''.join('\\x%02x' % byte for byte in data)
    return (f'const WM_{name.upper()}: Slice[u8]=b"{literal}"\n'
            + Path(f'oracle/{name}.lsrk').read_text())


with tempfile.TemporaryDirectory() as tmp:
    path = Path(tmp) / 'codec_test.lsrk'
    path.write_text(Path('codec.lsrk').read_text() + Path('oracle/results.lsrk').read_text() + vectors('node')
                    + vectors('codec') + Path('oracle/codec_private.lsrk').read_text())
    subprocess.run([os.environ['LASER'], 'test', path], check=True, env=test_environment(tmp))
