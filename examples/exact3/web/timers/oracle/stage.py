import os, shutil
from pathlib import Path

def prepare(work, name):
    tree=work/name
    if not tree.exists():
        shutil.copytree(os.environ['RUST_TREE'],tree,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
    src=tree/'web/src'
    orig=Path(os.environ['RUST_TREE'])/'web/src'
    shutil.copyfile('oracle/adapter/inputs.rs',src/'timer_inputs.rs')
    lib=(orig/'lib.rs').read_text()+'\nmod timer_inputs;\n'
    if name=='reference':
        shutil.copyfile('oracle/harvest.rs',src/'timer_oracle.rs')
        lib+='#[cfg(test)] mod timer_oracle;\n'
        (src/'clock.rs').write_text((orig/'clock.rs').read_text()+'\n#[cfg(test)] pub(crate) fn oracle_interval(s:&str)->Result<String,String>{interval(s)}\n')
    (src/'lib.rs').write_text(lib)
    return tree

def oracle(work,run):
    tree=prepare(work,'reference')
    path=work/'answers.tsv'
    path.unlink(missing_ok=True)
    run('cargo','test','--offline','--locked','--manifest-path',tree/'Cargo.toml','-p','exact-static-web','--lib',
        '--','--exact','timer_oracle::harvest',env=dict(os.environ,VECTORS=str(path)))
    return path.read_text()

def generated(work,run,link=True):
    tree=prepare(work,'reference')
    src=tree/'web/src'
    shutil.copyfile('oracle/generated.rs',src/'timer_generated.rs')
    with (src/'lib.rs').open('a') as lib:
        lib.write('#[cfg(test)] extern crate timer_k;\n#[cfg(test)] mod timer_generated;\n')
        lib.write('#[cfg(test)] mod timer_common;\n#[cfg(test)] mod forwarding;\n#[cfg(test)] mod skipped;\n')
    entries=probe(src)
    bypass=work/'bypass.txt'
    bypass.unlink(missing_ok=True)
    path=work/'generated.txt'
    path.unlink(missing_ok=True)
    if link: run('rustc','--edition=2021','-O','--crate-type=rlib','--crate-name','timer_k',
        '-L','native='+str(work),'-l','static=timers',work/'timers.rs','-o',work/'libtimer_k.rlib')
    run('cargo','test','--offline','--locked','--manifest-path',tree/'Cargo.toml','-p','exact-static-web','--lib',
        '--','timer_generated::',
        env=dict(os.environ,BYPASS=str(bypass),GENERATED=str(path),RUSTC_WRAPPER=str(Path('oracle/link.py').resolve()),TIMER_LIB=str(work)))
    n,bad=map(int,path.read_text().split())
    assert n>=1000000 and bad==(n+15)//16 and int(bypass.read_text())==entries
    return dict(bypassed_entries_refused=int(bypass.read_text()),iterations=n,malformed_utf8=bad,seed='1172011')

def probe(src):
    import re
    adapter=Path('oracle/adapter')
    bypass={'enabled':'false','requirement':'None','action_clock':'false',
            'cold_origin':'String::new()','handoff':'String::new()','retire':'""','wire':'Ok(String::new())',
            'admit':'Ok(())','reads':'plan.facts.wall_fields.get_or_init(Default::default)',
            'row':'Ok(String::new())','sample':'String::new()','events':'None',
            'instrument':'Ok(String::new())','number':'Ok(String::new())','rows':'Ok(String::new())'}
    shutil.copyfile(adapter/'common.rs',src/'timer_common.rs')
    entries=[]
    for mode in ['forwarding','skipped']:
        modules=[]
        for name in ['clock','wall_time','turn_work']:
            text=(adapter/(name+'.rs')).read_text()
            if mode=='skipped':
                entries.extend(re.findall(r'pub\(crate\) fn (\w+)',text))
                for func,expr in bypass.items():
                    text=re.sub(r'(pub\(crate\) fn '+func+r'\b[^{]+\{)',lambda m:m[1]+'return '+expr+';',text)
            modules.append('mod '+name+' {\n'+text+'\n}')
        (src/(mode+'.rs')).write_text('#![allow(dead_code,unused_variables,unreachable_code)]\n'+'\n'.join(modules)+Path('oracle/bypass.rs').read_text())
    assert sorted(entries)==sorted(bypass)
    return len(entries)
