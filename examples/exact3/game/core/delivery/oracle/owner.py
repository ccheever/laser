"""Private K entry for the persistent native outbox, sharing Core's records."""
from pathlib import Path
import os
import subprocess
import sys

delivery = Path(__file__).resolve().parents[1]
core = delivery.parent
sys.path.insert(0, str(core / 'oracle'))
from imports import dependencies, provider


def build(out):
    out = out.resolve()
    archive = out / 'libpending.a'
    directory = out / 'pending'
    binding = directory / 'abi/pending.rs'
    names = ['GcMessage', 'GcCue']
    imports = ', '.join(dependencies(names))
    shared = [core / f for f in (core / 'base/join').read_text().split()
              if f.startswith('vendor/game/data/current/')]
    local = [delivery / f for f in ['reader.lsrk', 'vendor/game/data/codec.lsrk',
                                    'state.lsrk', 'counts.lsrk']]
    code = ''.join(p.read_text() for p in shared + local)
    rows = (delivery / 'values.lsrk').read_text()
    code += rows[rows.index('fn gc_delivery_message('):rows.index('// Only admitted rows')]
    code = code.replace('@export_abi\npub fn ', 'fn ')
    assert '@export_abi' not in code
    source = f'from "fields.lsrk" import {imports}\n' + code + (delivery / 'pending.lsrk').read_text()
    inputs = {'pending.lsrk': source, 'fields.lsrk': provider(names)}
    if binding.is_file() and archive.is_file():
        assert all((directory / name).read_text() == text for name, text in inputs.items())
    else:
        directory.mkdir(exist_ok=True)
        for name, text in inputs.items():
            (directory / name).write_text(text)
        with (out / 'pending-verify.json').open('w') as log:
            subprocess.run([os.environ['LASER'], 'verify', 'pending.lsrk', '--lean',
                            '--target=native64', '--json'], cwd=directory, stdout=log, check=True)
        subprocess.run([os.environ['LASER'], 'build', 'pending.lsrk', '--owner', 'GcPending',
                        '--release', '--lean', '--emit-abi', 'abi', '--static-lib', archive],
                       cwd=directory, check=True)
    return binding


if __name__ == '__main__':
    print(build(Path(sys.argv[1])))
