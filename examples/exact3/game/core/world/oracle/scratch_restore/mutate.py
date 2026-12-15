"""Refuse each edit at a specific comparison in the Wasm replay."""
from pathlib import Path
import os
import subprocess

edits = {
    'setup': ('let checkpoint=a[2]', 'let checkpoint=a[2]+1', 'wire'),
    'presence': ('body[20]=1', 'body[20]=0', 'wire'),
    'type': ('pos: header, field: 0, kind: 4', 'pos: header, field: 0, kind: 3', 'wire'),
    'time': ('gc_example_frame(tick: 3', 'gc_example_frame(tick: 4', 'wire'),
    'arg': ('args_shape: b"\\x00", args: b"\\x00"', 'args_shape: b"\\x00", args: b"\\x01"', 'wire'),
    'reader': ('let body=directory[8]', 'let body=directory[5]', '9'),
    'loaded': ('loaded[2]=image.read_u64_le(body+5)', 'loaded[2]=0', '15'),
    'independent': ('edit game: b, tick:, delay: false, arg: false', 'edit game: b, tick: 0, delay: false, arg: false', '15'),
    'rewind': ('a[2]=checkpoint', 'a[2]=0', '15'),
    'suffix': ('now: start+8', 'now: start+7', '14'),
}
source = Path('driver.lsrk').read_text()
for name, (old, new, result) in edits.items():
    assert source.count(old) == 1, (name, old)
    Path('changed.lsrk').write_text(source.replace(old, new))
    with Path(f'change-{name}.log').open('w') as log:
        subprocess.run([os.environ['LASER'], 'build', 'changed.lsrk', '--release', '--lean',
                        '--target=wasm32', '-o', 'changed.wasm'], stdout=log, check=True)
        subprocess.run(['node', str(Path(__file__).with_name('wasm.mjs')), result],
                       stdout=log, check=True)
    print('rejected', name, flush=True)
