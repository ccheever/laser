"""Run device-only replays without changing the shared driver pinned by keys."""
from pathlib import Path
import contextlib
import io
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile

import group
from providers import index_data

def source(directory):
    root = directory.parent
    units = [(root/'types.lsrk').read_text(),index_data(),
             (root/'storage/index.lsrk').read_text(),
             (root/'shared/contracts/attachments.lsrk').read_text()]
    gpu = root/'shared/vendor/gpu/device/shared'
    units.extend((gpu/name).read_text() for name in ('handle.lsrk','shader_key.lsrk','command.lsrk'))
    units.extend(p.read_text() for p in group.sources(directory))
    return re.sub(r'^from .*','', '\n'.join(units), flags=re.M)

def multiline(oracle, cases, work):
    # The generic TSV reader edits a single line. Preserve exact newlines for
    # the two edits that would also match a different production expression.
    unit = (work/'unit.lsrk').read_text()
    tests = (work/'tests.lsrk').read_text()
    assert tests.startswith(unit)
    report = json.loads((oracle.parent/'evidence.json').read_text())
    for name, old, new in cases:
        assert unit.count(old)==1, name
        (work/'boundary.lsrk').write_text(unit.replace(old,new)+tests[len(unit):])
        subprocess.run([os.environ['LASER'],'build','boundary.lsrk','--release','--lean',
                        '--target=wasm32','-o','tests.wasm'],cwd=work,check=True)
        result=subprocess.run(['node',oracle.parents[1]/'oracle/schedule/wasm.js'],
                              cwd=work,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
        assert result.returncode and 'failed with status' in result.stdout,(name,result.stdout)
        report['rungs']['2']['refused'].append(name)
    (oracle.parent/'evidence.json').write_text(json.dumps(report,indent=2)+'\n')
    print(len(report['rungs']['2']['refused']),'device faults refused')

def main(mode):
    device=Path.cwd()
    target=Path(os.environ['CARGO_TARGET_DIR']).resolve()
    target.mkdir(parents=True,exist_ok=True)
    stage=Path(tempfile.mkdtemp(prefix='device-run.',dir=target))
    root=stage/'render-core'
    shutil.copytree(device.parent,root)
    oracle=root/'device/oracle'
    with (oracle/'replay.lsrk').open('a') as replay:
        for file in sorted(oracle.glob('*_test.lsrk')):
            replay.write('\n'+re.sub(r'^from .*','',file.read_text(),flags=re.M))
    lines,extra=[],[]
    for row in (oracle/'seeds.tsv').read_text().splitlines():
        if r'\n' in row:
            extra.append([part.replace(r'\n','\n') for part in row.split('\t')])
        else:
            lines.append(row)
    (oracle/'seeds.tsv').write_text('\n'.join(lines)+'\n')
    os.chdir(oracle.parent)
    group.source=source
    output=io.StringIO()
    try:
        with contextlib.redirect_stdout(output):
            group.main(mode)
    finally:
        print(output.getvalue(),end='',flush=True)
    if mode=='check':
        [work]=[Path(line.removeprefix('Logs in ')) for line in output.getvalue().splitlines()
                if line.startswith('Logs in ')]
        assert work.resolve().is_relative_to(target)
        multiline(oracle,extra,work)
        shutil.copyfile(oracle.parent/'evidence.json',device/'evidence.json')
    if mode=='record':
        shutil.copyfile(oracle/'vectors.txt',device/'oracle/vectors.txt')

if __name__=='__main__':
    main(sys.argv[1])
