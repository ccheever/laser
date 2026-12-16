"""Prove every K call used by the arrival overlay has a runtime witness."""
import json
import os
from pathlib import Path
import re
import subprocess
import sys


def check(work):
    src=work/'overlay/game/render-core'
    entries=set(re.findall(r'::(rc_\w+)\(', (src/'src/arrival.rs').read_text()))
    assert entries
    log=(work/'adapter.log').read_text()
    cases={}
    for kind,filters in [('unittests src/lib.rs',['arrival::tests::']),
                         ('tests/suite.rs',['shelf_waits::','shelf_ready::','asset_geometry::'])]:
        binaries=[exe for exe in re.findall('Running '+re.escape(kind)+r' \((.*)\)',log)
                  if Path(exe).name.startswith(('exact_game_render_core-','suite-'))]
        assert len(binaries)==1
        def probe(mode,args):
            p=subprocess.run([binaries[0],*args,'--test-threads=1','--show-output'],cwd=src,
                             text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,
                             env=dict(os.environ,RC_CHECK_CALL=mode))
            (work/('call-'+mode+'-'+Path(kind).stem+'.log')).write_text(p.stdout)
            return p.returncode,p.stdout
        rc,normal=probe('trace',filters)
        assert not rc,normal[-1200:]
        for case,body in re.findall(r'^---- ([\w:]+) stdout ----\n(.*?)(?=^---- |^successes:|\Z)',normal,re.M|re.S):
            if 'test '+case+' ... ok' not in normal:
                continue
            for name in sorted(set(re.findall(r'ENTERED (rc_\w+)',body))&entries-cases.keys()):
                rc,fault=probe(name,['--exact',case])
                if rc and 'BYPASSED '+name in fault and 'test '+case+' ... FAILED' in fault:
                    cases[name]=case
    print('Early returns refused',len(cases),'of',len(entries),flush=True)
    assert entries==cases.keys(),sorted(entries-cases.keys())
    (work/'calls.json').write_text(json.dumps(cases,indent=2)+'\n')
    return cases


if __name__=='__main__':
    check(Path(sys.argv[1]))
