"""Exercise the proposed staging rule using the lead's record probe in scratch."""
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile

os.chdir(Path(__file__).resolve().parents[2])
sys.path.insert(0, str(Path('oracle').resolve()))
import joined


def stage(folder):
    shutil.copy('types.lsrk', folder)
    for path in Path('shared').glob('*.lsrk'):
        if not path.stem.endswith('_test'):
            shutil.copy(path, folder)
    joined.base_module(folder)
    for name in ('text.lsrk', 'number.lsrk', 'fields.lsrk'):
        shutil.copy(Path('vendor/base')/name, folder)
    groups = ['schedule', 'process', 'units', 'trace']
    hooks = {g: joined.group_source(folder, g, joined.sources(g)) for g in groups}

    # BaseJsonStep shares the declaration site of the other base records.
    proc = folder/'process.lsrk'
    proc.write_text(proc.read_text().replace('from "fields.lsrk" import BaseJsonStep',
                                            'from "base.lsrk" import BaseJsonStep'))
    # Reuse the process graph's one copy of the JSON readers.
    for name in ['json', 'pull', 'ignore', 'radix']:
        rel = Path('vendor/base', name+'.lsrk')
        assert (Path('trace')/rel).read_bytes() == (Path('process')/rel).read_bytes()
    path = folder/'trace.lsrk'
    source = path.read_text()
    imports = r'^from "(?:json|pull|ignore|radix)\.lsrk" import (.*)\n'
    names = ', '.join(re.findall(imports, source, re.M))
    if names:
        path.write_text(f'from "process.lsrk" import {names}\n' + re.sub(imports, '', source, flags=re.M))
    shutil.copy('trace/vendor/base/digest.lsrk', folder)
    return joined.probe(folder, hooks)


def check(folder):
    report = stage(folder)
    for target, args in [
        ('native', ['build','combined.lsrk','--release','--lean','--static-lib','libloop.a','--emit-abi','abi']),
        ('wasm', ['build','combined.lsrk','--release','--lean','--target=wasm32','-o','loop.wasm']),
        ('test', ['test','combined.lsrk']),
    ]:
        result = json.loads(subprocess.check_output([os.environ['LASER'], *args, '--json'], cwd=folder))
        assert result['ok']
        if target == 'test':
            assert len(result['arms']) == 3 and result['passed'] > 0 and not result['entry_errors']
            assert [e['status'] for e in result['entries']] == ['complete']
            assert all(t['status']=='passed' for t in result['entries'][0]['tests'])
            report[target] = dict(arms=result['arms'], passed=result['passed'])
        else:
            assert result['verification_mode']=='lean4'
            report[target] = dict(approved=result['lean_approved'], residual=result['lean_total']-result['lean_approved'])
    subprocess.run(['node','oracle/records.js',folder/'loop.wasm'], check=True)
    return report


if __name__ == '__main__':
    with tempfile.TemporaryDirectory(dir=os.environ['CARGO_TARGET_DIR']) as temp:
        print(json.dumps(check(Path(temp)), indent=2))
