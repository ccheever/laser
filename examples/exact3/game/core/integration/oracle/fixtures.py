import os
from pathlib import Path
import re
import shutil
import subprocess
from replay import literal


def capture(game,work,flags):
    tests=game/'core/tests'
    shutil.copytree(tests/'games',work/'games', dirs_exist_ok=True)
    shutil.copyfile('oracle/games.rs',work/'games.rs')
    subprocess.run([*flags,'games.rs','-o','harvest'],cwd=work,check=True,env=dict(os.environ,CARGO_PKG_NAME="exact-game-core"))
    src=(tests/'slice.rs').read_text()
    bell=src[src.index('fn leaves_once'):src.index('fn chance_is_an_address')]
    scripts={'','308/1,308/0','305/0,308/1,308/0','309/0,307/1,309/0','308/2'}
    for group in re.findall(r'\[((?:\(\d+, \d+\)(?:, )?)+)\]',bell):
        scripts.add(','.join(a+'/'+p for a,p in re.findall(r'\((\d+), (\d+)\)',group)))
    result=subprocess.check_output(['./harvest',*sorted(scripts)],cwd=work,text=True)
    (work/'games.tsv').write_text(result)
    return result


def generate(vectors):
    yield Path('oracle/games.lsrk').read_text()
    for n,line in enumerate(vectors.splitlines()):
        kind,*args=line.split()
        labels={'bell':'events mode digest messages cues order again',
                'double':'cost budget child parent restored loaded',
                'roll':'seed ai ag bi bg first second third fourth fifth sixth next_tick'}[kind].split()
        assert len(labels)==len(args)
        def show(x):
            return literal(bytes.fromhex(x[1:])) if x.startswith('x') else x
        fields=', '.join(f'{k}: {show(v)}' for k,v in zip(labels,args))
        yield f'pub fn test_gc_integration_{kind}_{n}() -> bool:\n\treturn gc_integration_{kind}({fields})\n'


def join(prelude,core):
    import sys
    sys.path.insert(0,str(core/'oracle'))
    from shared import internal
    files=[core/'shared/capability.lsrk', core/'shared/capwire.lsrk']
    declared=set((core/'base/data.join').read_text().splitlines())
    files.extend(core/'delivery'/p for p in (core/'delivery/join').read_text().splitlines()
                 if 'delivery/'+p not in declared)
    return prelude+'\n'.join(internal(p) for p in files)+'\n'+Path('numbers.lsrk').read_text()


def lists(game,work,flags,prelude,laser):
    src=(game/'core/tests/measure_lists.rs').read_text()
    sizes=re.search(r'for mebibytes in \[([\d, ]+)\]',src)[1].split(', ')
    (work/'lists.rs').write_text(src+'\n'+Path('oracle/lists.rs').read_text())
    (work/'lists.lsrk').write_text(prelude+Path('oracle/lists.lsrk').read_text())
    subprocess.run([laser,'build','lists.lsrk','--lean','--target=native64','--release','--static-lib','liblists.a',
                    '--emit-abi','listabi'],cwd=work,check=True,stdout=subprocess.DEVNULL)
    subprocess.run([*flags,'-Adead_code','-Lnative=.','-lstatic=lists','lists.rs'],cwd=work,check=True,
                   env=dict(os.environ,CARGO_PKG_NAME='exact-game-core',GC_LISTS_ABI=str(work/'listabi/lists.rs')))
    rows=subprocess.check_output(['./lists',*sizes],cwd=work,text=True)
    (work/'lists.tsv').write_text(rows)
    return rows


def prefix(vectors):
    yield Path('oracle/lists.lsrk').read_text()
    for i,line in enumerate(vectors.splitlines()):
        if line.startswith('prefix'):
            _,records,n,blob=line.split()
            yield f'pub fn test_gc_integration_lists_{i}() -> bool:\n\treturn gc_integration_lists(src: {literal(bytes.fromhex(blob))}, records: {records}, size: {n})==0\n'


def catalog(work,core,flags,prelude):
    shutil.copyfile('oracle/catalog.rs',work/'catalog.rs')
    import sys
    import struct
    sys.path.insert(0,str(core/'oracle'))
    from shared import internal
    subprocess.run([*flags,'--crate-name','suite','catalog.rs',
                    '-o','catalog'],cwd=work,check=True,env=dict(os.environ,CARGO_PKG_NAME='exact-game-core'))
    data=subprocess.check_output(['./catalog'],cwd=work,text=True)
    assert data==Path('oracle/catalog.tsv').read_text()
    lines=iter(data.splitlines())
    yield prelude+internal(core/'shared/registration.lsrk')+Path('oracle/catalog.lsrk').read_text()
    for row in lines:
        tag,key,hz,count=row.split()
        assert tag=='game'
        raw=b''
        for i in range(int(count)):
            _,*values=next(lines).split()
            raw+=struct.pack('<QBBBB',*map(int,values))
        yield f'pub fn test_gc_integration_catalog_{key}() -> bool:\n\treturn gc_integration_catalog(game: {key}, hz: {hz}, expected: {literal(raw)})\n'
