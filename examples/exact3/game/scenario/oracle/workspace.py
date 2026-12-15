from pathlib import Path
import os, shutil, re

def workspace(out, reference):
    """Private workspace with copies of the scenario crate and unchanged sibling paths."""
    root=out/'workspace'
    root.mkdir(exist_ok=True,parents=True)
    for path in reference.iterdir():
        if path.name=='game': continue
        link=root/path.name
        if not link.exists() and not link.is_symlink(): link.symlink_to(path)
    game=root/'game'
    game.mkdir(exist_ok=True)
    for path in (reference/'game').iterdir():
        if path.name=='scenario': continue
        link=game/path.name
        if not link.exists(): link.symlink_to(path)
    dest=game/'scenario'
    if dest.exists(): shutil.rmtree(dest)
    shutil.copytree(reference/'game/scenario',dest)
    return dest

def harvest(s,r,run,ev):
    dest=workspace(s/'harvest',r.parents[1])
    for src in sorted((dest/'tests').glob('*.rs')):
        code=src.read_text()
        if '.run::<' not in code: continue
        code=code.replace('.run::<','.sc_record::<')
        src.write_text(code+'\n'+Path('oracle/frame.rs').read_text()+Path('oracle/harvest.rs').read_text())
    inline=(r/'src/why.rs').read_text().split('mod tests {',1)[1].rsplit('}',1)[0]
    extra=''.join(Path('oracle/'+x+'.rs').read_text() for x in ['record','look','visibility'])
    (dest/'tests/sc_why.rs').write_text(inline.replace('use super::*;',extra))
    for module in ['shrink','sweep']:
        inline=(r/('src/'+module+'.rs')).read_text().split('mod tests {',1)[1].rsplit('}',1)[0]
        if module=='sweep':
            inline=inline.replace('assert_eq!(ranked[0].param','observe_sweep(&candidates,&ranked,target,1); assert_eq!(ranked[0].param').replace('assert_eq!(parallel.len()', 'observe_sweep(&candidates,&parallel,target,threads); assert_eq!(parallel.len()')
        extra=Path('oracle/record.rs').read_text()+Path('oracle/'+module+'.rs').read_text()
        (dest/('tests/sc_'+module+'.rs')).write_text(inline.replace('use super::*;',extra))
    with (dest/'tests/acceptance.rs').open('a') as test:
        test.write(Path('oracle/record.rs').read_text()+Path('oracle/geometry.rs').read_text())
        test.write(Path('oracle/adapter/journal.rs').read_text()+Path('oracle/journal_test.rs').read_text())
    fixture=(r/'examples/scenario_drive_wasm.rs').read_text()
    extra=Path('oracle/record.rs').read_text()+Path('oracle/example.rs').read_text()
    (dest/'tests/sc_counter.rs').write_text(fixture+extra)
    result=run('cargo','test','--offline','--locked','-p','exact-game-scenario','--tests',
               '--','--nocapture','--test-threads=1',cwd=dest)
    (s/'harvest.log').write_text(result)
    rows=re.findall(r'SC_VECTOR (\w+ [0-9a-f]+)',result)
    ev['harvest']=dict(tests=sum(map(int,re.findall(r'test result: ok. (\d+) passed',result))),reports=sum(x.startswith("report ") for x in rows))
    assert rows
    return '\n'.join(rows)+'\n'
