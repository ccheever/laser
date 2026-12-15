"""Reproduce the 24 individually named audit edits and their combined library."""
from pathlib import Path
import hashlib
import json
import os
import re
import shutil
import subprocess
from join import join
from vectors import suite

# In the order of the independent audit. Every replacement has one site.
EDITS = [
    ('h<33554432.0', 'h<=33554432.0'),
    ('(height&63)', '(height&31)'),
    ('ty!=30 and ', ''),
    ('at!=id and ', ''),
    ('dst[8]=order+1', 'dst[8]=order'),
    ('sizes[i]>keys.len-start', 'sizes[i]>=keys.len-start'),
    ('w>5: continue', 'w>4: continue'),
    ('if id>=p[0]: return 1', 'if id>p[0]: return 1'),
    ('width>code.len-i: return true', 'width>=code.len-i: return true'),
    (' or id==p[24]', ''),
    ('p[2*i]>(p.len-at)/as_u32(strides[i])','p[2*i]*as_u32(strides[i])>p.len-at'),
    ('regional and (p[v+4]!=0 or ', 'regional and ('),
    ('hidden or p[b+3]!=1', 'p[b+3]!=1'),
    ('if any and (p[v]', 'if (p[v]'),
    ('key==220:', 'key==221:'),
    ('h>dst[parent]', 'h>=dst[parent]'),
    ('i==0 and p[r+2]!=0', 'i==0 and p[r+2]>1'),
    ('tag==21: return 21', 'tag==21: return 22'),
    ('if k==14: return false', 'if k==15: return false'),
    ('if ty==8 or ty==5 or ty==1:', 'if ty==8 or ty==5:'),
    ('w>=14 and w<=21', 'w>=14 and w<21'),
    ('rows&131072', 'rows&65536'),
    ('(flags&16)==0: return 12', '(flags&16)==0: return 4'),
    ('return (b-p[3])/15', 'return (b-p[3])/15+1'),
    # The new diagnostic branches changed the random sample in query.
    # Retain the three survivors from the original sample explicitly.
    ('if dst.len==0: return 2', 'if false: return 2'),
    ('if op==30:', 'if false:'),
    ('cp_sites_frame_height(p:,n:,port:a==1)', 'cp_sites_frame_height(p:,n:,port:a!=1)'),
]


def mutate(source, *ids):
    for index in ids:
        before, after = EDITS[index-1]
        assert source.count(before) == 1, (index, before)
        source = source.replace(before, after)
    return source


def combined(work, laser):
    for path in ['../types.lsrk', 'oracle/committed.rs', 'oracle/sample.hex']:
        shutil.copy(path, work)
    (work/'check.rs').write_text('mod sites_abi { pub mod k { include!("abi/query.rs"); } } mod committed;')
    for ids in [(), (2,14,20,21)]:
        (work/'query.lsrk').write_text(mutate(join(native=True), *ids))
        subprocess.run([laser, 'build','query.lsrk','--release','--lean','--emit-abi','abi',
                        '--static-lib','abi/libcpsites.a'], cwd=work, check=True)
        subprocess.run(['rustc','--edition=2021','--test','check.rs','-L','abi','-lstatic=cpsites'],
                       cwd=work, check=True)
        check=subprocess.run(['./check'],cwd=work,capture_output=True,text=True)
        if not ids:
            check.check_returncode()
        else:
            assert check.returncode and 'differing operations {24, 28, 30, 32}' in check.stdout, check.stdout
            print('combined\trefused\t24,28,30,32',flush=True)


def main():
    laser=os.environ['LASER']
    work=Path(os.environ['CARGO_TARGET_DIR']).resolve()/'sites'/'seeded'
    work.mkdir(parents=True,exist_ok=True)
    os.environ['TMPDIR']=str(work)
    source=join()
    tests=suite()
    report=dict(command='python3 -B oracle/seeded.py',
                compiler_sha256=hashlib.sha256(Path(laser).read_bytes()).hexdigest(),
                test_sha256=hashlib.sha256((source+tests).encode()).hexdigest(),
                individual={})
    combined(work,laser)
    report['combined']=dict(mutants=[2,14,20,21],control_passed=True,
                            refused=True,differing_operations=[24,28,30,32])
    for i in range(len(EDITS)+1):
        (work/'fault.lsrk').write_text((mutate(source,i) if i else source)+tests)
        result=subprocess.run([laser,'test','fault.lsrk'],cwd=work,stdout=subprocess.PIPE,
                              stderr=subprocess.STDOUT,text=True)
        counts = re.search(r'(\d+)/(\d+) passed',result.stdout)
        assert counts, (i,result.stdout[-1200:])
        passed,total=map(int,counts.groups())
        if not i:
            assert result.returncode==0 and passed==total>0, result.stdout[-1200:]
            expected=total
            report["control_passed"]=passed
            print(f'control\tpassed\t{passed}/{total}',flush=True)
            continue
        assert result.returncode and passed<total==expected, (i,result.stdout[-1200:])
        key=f'm{i:02}' if i<=24 else f'q{i-24:02}'
        report['individual'][key]=dict(exit=result.returncode,failed=total-passed)
        print(f'{key}\trefused\t{passed}/{total}',flush=True)
    Path('oracle/seeded.json').write_text(json.dumps(report,indent=2)+'\n')


if __name__=='__main__':
    main()
