"""Reproduce the two missing cross-group inputs against the built source."""
from pathlib import Path
import json
import os
import subprocess


def check(work):
    src = work/'missing_inputs.lsrk'
    cases = sorted(Path('repro').glob('*.lsrk'))
    src.write_text((work/'webcensus.lsrk').read_text()+'\n'+'\n'.join(p.read_text() for p in cases))
    p = subprocess.run([os.environ['LASER'],'test',src,'--native-timeout-ms','3600000','--json'],text=True,capture_output=True,check=True)
    result = json.loads(p.stdout)
    print(p.stdout,flush=True)
    assert result['ok'] and result['passed']==len(cases) and cases
    assert [(e['path'],e['status']) for e in result['entries']]==[(str(src),'complete')]
    for entry in result['entries']:
        entry['path']=Path(entry['path']).name
    return result


if __name__=='__main__':
    check(Path(os.environ.get('WEB_CENSUS_WORK',Path(os.environ['CARGO_TARGET_DIR'])/'census')))
