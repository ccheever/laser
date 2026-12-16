"""Replays for the five previously archived files, using local K and fixed vectors."""
import json
import os
from pathlib import Path
import re
import sys
import tempfile

sys.path[0]=str(Path('oracle').resolve())
import run
from owners import assemble
from bounded import bounded
from dependencies import VENDOR

here=Path('holds/oracle/review')


def program(name):
    if name in ('stack','bounded'):
        raw=Path('oracle/holds/vectors.csv').read_text()
        _,_,_,_,tests,src,_=assemble('holds',raw,'')
        tests+='\n'+(here/'lending.lsrk').read_text()
        if name=='bounded':
            src,tests=bounded('holds',src,tests)
        return src+'\n'+tests
    if name=='refusal':
        tests=run.generate(Path('oracle/base/vectors.csv').read_text())[0]
        return run.join([*VENDOR,'types.lsrk','holds/refusal.lsrk','oracle/holds/advice.lsrk'])+'\n'+tests['advice']
    replay=Path('holds/oracle/replay.lsrk').read_text()
    if name=='location':
        code=run.join([*VENDOR,'types.lsrk','holds/location.lsrk'])
        return code+'\n'+replay[replay.index('fn gs_check_locations'):]+'\npub fn test_gs_location() -> bool:\n\treturn gs_check_locations()\n'
    assert name=='presence'
    tests=run.generate(Path('holds/oracle/vectors.csv').read_text())[0]
    code=run.join([*VENDOR,'types.lsrk','shared/loan.lsrk','shared/slot.lsrk',
                   'holds/guard.lsrk','holds/presence.lsrk','holds/location.lsrk'])
    return code+'\n'+replay[replay.index('fn gs_probe_private'):]+'\n'+tests['presence']


def replay(name,mode):
    code=program(name)
    entries=re.findall(r'^pub fn (test_gs_\w+)\(\)',code,re.M)
    assert entries and len(set(entries))==len(entries)
    wrapper='\npub fn gs_fast() -> u32:\n'
    for entry in entries:
        wrapper+='\tif not '+entry+'(): return 0\n'
    with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as tmp:
        path=Path(tmp)/'replay.lsrk'
        path.write_text(code+wrapper+'\treturn 1\n')
        assert run.run(run.laser,'run',path,'--entry','gs_fast').strip()=='1'
        if mode=='full':
            path.write_text(code)
            result=json.loads(run.run(run.laser,'test',path,'--json'))
            assert result['ok'] and result['passed']==len(entries)
            assert result['entries'][0]['status']=='complete'
        print(name,mode,len(entries))


if __name__=='__main__':
    replay(*sys.argv[1:])
