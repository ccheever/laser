"""Stage the sibling modules published to group lanes and run their K tests."""
import csv
from hashlib import sha256
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys

from test_report import OPTIONS, validate
import key_contract

ROOT = Path(__file__).resolve().parents[1]
LIB = ROOT/'shared/contracts'


def stage(folder):
    folder.mkdir(parents=True)
    assert (LIB/'types.lsrk').read_bytes()==(ROOT/'types.lsrk').read_bytes()
    for path in [*sorted((ROOT/'vendor/game/core/shared').glob('*.lsrk')),
                 *sorted(LIB.glob('*.lsrk'))]:
        dest = folder/path.name
        assert not dest.exists(), path
        shutil.copyfile(path, dest)
    for name, data in key_contract.modules().items():
        dest = folder/name
        assert not dest.exists(), name
        dest.write_bytes(data)
    return {p.name:sha256(p.read_bytes()).hexdigest() for p in sorted(folder.glob('*.lsrk'))}


def inventory():
    key_contract.verify()
    rows = list(csv.DictReader((LIB/'samples.tsv').open(), delimiter='\t'))
    sources = {p.name:p for p in LIB.glob('*.lsrk') if p.name!='types.lsrk' and not p.stem.endswith('_test')}
    assert {r['file'] for r in rows} == set(sources)
    for row in rows:
        line = sources[row['file']].read_text().splitlines()[int(row['line'])-1]
        assert row['was'] in line and row['result']=='refused', row
    return len(rows)


def test(work):
    folder = work/'contracts'
    hashes = stage(folder)
    laser = os.environ['LASER']
    files = sorted(p.name for p in LIB.glob('*_test.lsrk'))
    assert files
    result = dict(compiler=os.environ.get('K_PIN') or os.environ['LASER_PIN'],
                  sources=hashes, sampled=inventory(), tests={})
    def run(*command):
        return subprocess.check_output(command, text=True, cwd=folder)
    for entry in files:
        count = validate(run(laser,'test',entry,*OPTIONS), entry)
        log = run(laser,'build',entry,'--release','--lean','--target=wasm32','-o','tests.wasm')
        match = re.search(r'LEAN (\d+)/(\d+)',log)
        assert match, log
        wasm = int(run('node',ROOT/'oracle/schedule/wasm.js'))
        assert wasm==count
        result['tests'][entry] = dict(native=count, wasm=wasm, native_arms=3,
                                      wasm_approved=int(match[1]), wasm_total=int(match[2]))
    output = json.dumps(result,indent=2)+'\n'
    (work/'contracts.json').write_text(output)
    if '--record' in sys.argv:
        (LIB/'results.json').write_text(output)
    print('Group contracts',sum(t['wasm'] for t in result['tests'].values()),'tests per target,',
          result['sampled'],'recorded edits refused')


if __name__ == '__main__':
    test(Path(sys.argv[1]).resolve())
