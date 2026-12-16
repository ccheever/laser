"""Replay the staffed groups' committed vectors and generated owner sessions."""
import json
import os
import runpy
import shutil
import sys
from pathlib import Path

import check
import groups

def casts(run, work):
    exe=work/'rounding'
    run('rustc','--edition=2021','-O',check.root/'oracle/wide_rounding.rs','-o',exe)
    cases=[]
    for i,line in enumerate(run(exe).splitlines()):
        hi,lo,bits=line.split()
        cases.append(f'pub fn test_gd_wide_{i}() -> bool:\n\treturn f32_to_bits(gd_track_float(GdWide(lo: {lo}, hi: {hi})))=={bits}\n')
    assert len(cases)==12
    return '\n'.join(cases)

def main(group, owner):
    assert group in ('sizing','tracks')
    stage=groups.group_directory(Path(group),check.work)
    os.chdir(stage)
    driver=runpy.run_path('oracle/check.py')
    run=driver['run']
    src=driver['work']/'cases.lsrk'
    if group=='tracks':
        data=Path('oracle/vectors.tsv').read_text().splitlines()
        source=driver['source']()
        if owner:
            abi=driver['build'](source)
            os.environ['TRACK_CASES']=str(Path('oracle/vectors.tsv').resolve())
            probe=check.root/'oracle/track_session.rs'
            name='session'
            expected=sum(row.startswith('spread ') for row in data)
        else:
            tests=list(driver['suite'](data))
            src.write_text(source+Path('oracle/replay.lsrk').read_text()+'\n'.join(t for _,t in tests))
            expected=len(tests)+Path('oracle/replay.lsrk').read_text().count('pub fn test_gd_')
    elif owner:
        abi=driver['build']()
        name='gd'
        probe=Path('oracle/owner.rs')
        expected=96
    else:
        read=lambda name: Path('oracle',name).read_text()
        tests=[*driver['replay'](read('fractional.tsv')),*driver['trace_suite'](read('traces.tsv'))]
        text=driver['source']()+read('fixture.lsrk')+read('replay.lsrk')+'\n'.join(tests)+read('private.lsrk')
        src.write_text(text)
        expected=text.count('pub fn test_gd_sz_')
    if owner:
        exe=driver['work']/'owner'
        shutil.copyfile(probe,abi/'owner.rs')
        link=['-Lnative='+str(abi),'-lstatic='+name]
        if group=='tracks':
            link.append('-lstatic=tracks')
        else:
            shutil.copyfile(check.root/'oracle/sizing_contract.rs',abi/'contract.rs')
            run('rustc','--edition=2021','-O',abi/'contract.rs',*link,'-o',exe)
            run(exe)
        run('rustc','--edition=2021','-O',abi/'owner.rs',*link,'-o',exe)
        count=int(run(exe).strip())
    else:
        extra=(check.root/'oracle'/('provider-'+group+'.lsrk')).read_text()
        if group=='sizing': extra+='\n'+casts(run,driver['work'])
        src.write_text(src.read_text()+'\n'+extra)
        expected+=extra.count('pub fn test_gd_')
        from test_entries import grid_json_test
        report=json.loads(grid_json_test(run,check.laser,src))
        assert report['ok'] and set(report['arms'])=={'native-o3','native-asan-ubsan','pilot'}
        count=report['passed']
    assert count==expected and expected>0,(count,expected)
    print(group,'owner' if owner else 'replay',count,flush=True)

if __name__=='__main__':
    if len(sys.argv)!=3 or sys.argv[2] not in ('owner','replay'):
        raise SystemExit('Usage: python3 oracle/provider_check.py tracks|sizing replay|owner')
    main(sys.argv[1],sys.argv[2]=='owner')
