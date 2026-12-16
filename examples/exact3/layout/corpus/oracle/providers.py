"""Check the API owner's actual modules with the corpus ticket controller."""
import hashlib
import json
import os
from pathlib import Path
import shutil

from check import COMMANDS, LASER, OUT, build, run, test, wasm


def main():
    # API frames.lsrk and corpus frames.lsrk have different owners.
    # Import each graph from a separate sibling directory.
    vendor = Path('vendor/layout/api/shared')
    files = [Path('shared.lsrk'), Path('shared/jobs.lsrk'), Path('engine/engine.lsrk')]
    for name in ('frames', 'solvers', 'layout_walk', 'layout_job'):
        path = vendor / (name + '.lsrk')
        files.append(path)
    for source in files:
        shutil.copyfile(source, OUT / source.name)
    entry = Path('oracle/providers.lsrk')
    text = entry.read_text()
    proof = dict(compiler_pin=os.environ['K_PIN'], exact3_pin=os.environ['EXACT3_PIN'],
                 compiler_sha256=hashlib.sha256(Path(LASER).read_bytes()).hexdigest(),
                 sources={str(p): hashlib.sha256(p.read_bytes()).hexdigest() for p in [*files, entry]},
                 commands=COMMANDS, replay=test(text, 2))
    unit = OUT / 'providers.lsrk'
    unit.write_text(text.replace('pub fn test_lc_', '@export_abi\npub fn test_lc_'))
    proof['native'] = build(unit, '--static-lib', OUT / 'libproviders.a')
    proof['wasm32'] = wasm(unit)
    proof['wasm_tests'] = int(run('node', 'oracle/wasm.js', unit.with_suffix('.wasm')))
    assert proof['wasm_tests'] == proof['replay']['passed']
    Path('providers.json').write_text(json.dumps(proof, indent=2) + '\n')
    print('Layout API and corpus job controller', proof['replay'], 'Wasm', proof['wasm_tests'])


if __name__ == '__main__':
    main()
