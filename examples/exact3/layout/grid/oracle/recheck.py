"""Replay committed vectors in the working copy, including a kmutate copy."""
import json
import os
import re
import runpy
import sys
from pathlib import Path

import check
import groups

def replay_source(group):
    if group=='names':
        rows=Path('oracle/vectors.tsv').read_text().splitlines()
        return check.source()+Path('oracle/private.lsrk').read_text()+'\n'.join(check.replay(rows))
    if group=='geometry':
        suite=runpy.run_path('geometry/oracle/suite.py')
        src=groups.production([Path(group)],groups.schema.read_text(),distribution=False)
        oracle=Path('geometry/oracle')
        _,tests=suite['replay']((oracle/'vectors.tsv').read_text().splitlines())
        return '\n'.join([src,(oracle/'boundary.lsrk').read_text(),(oracle/'replay.lsrk').read_text(),*tests.values()])
    if group=='place':
        os.chdir('place')
        suite=runpy.run_path('oracle/check.py')
        rows=Path('oracle/vectors.txt').read_text().splitlines()
        return '\n'.join([suite['source'](),Path('cells.lsrk').read_text(),Path('oracle/cell_replay.lsrk').read_text(),Path('oracle/edges.lsrk').read_text(),
                          Path('oracle/replay.lsrk').read_text(),*suite['replay'](rows)])
    raise ValueError(group)

def main(group):
    src=check.work/'recheck.lsrk'
    if group=='owner':
        abi=check.build()
        check.native_checks(abi,check.harness())
        group='names'
    source=replay_source(group)
    if group=='names':
        # A full Pilot walk of the 4,000-area stress case takes minutes.
        # The default suite runs all three arms. Keep every case in
        # the native mutation loop, including the large area.
        names=re.findall(r'pub fn (test_gd_\w+)\(',source)
        assert len(names)==40+Path("oracle/private.lsrk").read_text().count("pub fn test_gd_")
        source=source.replace('pub fn test_gd_', 'fn test_gd_')
        source+='\npub fn gd_check_vectors() -> u32:\n\tfacets fuel\n'
        for i,name in enumerate(names):
            source+=f'\tif not {name}(): return {i}\n'
        src.write_text(source+f'\treturn {len(names)}\n')
        n=int(check.run(check.laser,'run',src,'--entry','gd_check_vectors','--release'))
        assert n==len(names),names[n]
        return
    src.write_text(source)
    result=json.loads(check.run(check.laser,'test',src,'--json'))
    assert result['ok'] and result['passed']==src.read_text().count('pub fn test_gd_')
    print(result)

if __name__=='__main__':
    main(sys.argv[1])
