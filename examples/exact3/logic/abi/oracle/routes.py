"""Measure calls at the generated FFI boundary, independent of the adapter."""
import os
from pathlib import Path
import re
import shutil
import subprocess


def instrument(work):
    codec=(work/'bindings/logic.rs').read_text()
    owner=(work/'owner/state.rs').read_text()
    for function,arg in [('simple','op'),('decode','mode'),('encode','mode'),('export','op')]:
        marker='LaserError::from_status(st)?;'
        at=codec.index(marker,codec.index('let st = unsafe { laser_labi_'+function+'('))+len(marker)
        codec=codec[:at]+f' crate::returned("{function}",{arg});'+codec[at:]
    for method in ('select','publish','copy'):
        marker='status((pair >> 32) as u32)?;'
        at=owner.index(marker,owner.index('pub fn r#'+method+'('))+len(marker)
        owner=owner[:at]+f' crate::returned("{method}",index);'+owner[at:]
    create='status(unsafe { create(self.state.as_ptr(), index) })'
    assert owner.count(create)==1
    owner=owner.replace(create,create+'?; crate::returned("create",index); Ok(())')
    for key,name,body in [('LABI_BINDINGS','codec',codec),('LABI_OWNER','owner',owner)]:
        path=work/('observed_'+name+'.rs')
        path.write_text(body)
        os.environ[key]=str(path)


def audit(oracle,abi,tree,work,run,report):
    instrument(work)
    examples=abi/'examples'
    port=examples/'port'
    shutil.copytree(oracle/'adapter',port)
    (port/'lib.rs').rename(port/'mod.rs')
    shutil.copy(oracle/'routes.rs',examples)
    grammar=examples/'grammar'
    grammar.mkdir(exist_ok=True)
    shutil.copy(oracle/'grammar.rs',grammar/'mod.rs')
    run(2,'cargo','rustc','--offline','--locked','--release','-p','exact-logic-abi',
        '--example','routes','--','-L',work,cwd=tree)
    exe=Path(os.environ['CARGO_TARGET_DIR']).resolve()/'release/examples/routes'
    log=run(2,exe)
    seen=set(re.findall(r'^reached (.+)$',log,re.M))
    entries=set()
    for path in [port/'mod.rs',port/'draw.rs']:
        entries.update(re.findall(r'^pub fn (\w+)\(',path.read_text(),re.M))
    assert entries and entries<=seen,(entries-seen)
    rejected=[]
    for name in sorted(entries-{'export_guard'}):
        test=subprocess.run([exe,name],cwd=work,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
        if not test.returncode or name+' bypassed K ' not in test.stdout:
            raise RuntimeError(f'negative control {name}: {test.stdout}')
        rejected.append(name)
    report['entry_points']=sorted(seen)
    report['rust_substitutions_refused']=rejected
    print('K entry points:',sorted(seen),'Rust substitutions rejected:',rejected,flush=True)
    stats={}
    for line in run(2,exe,'--grammar').splitlines():
        print(line,flush=True)
        kind,entry,seed,ok,err=line.split()
        assert kind=='grammar' and entry not in stats
        ok,err=int(ok),int(err)
        assert ok>0 and err>0 and ok+err>=1_000_000
        stats[entry]=dict(seed=seed,ok=ok,err=err)
    assert set(stats)=={n for n in seen if n.endswith('_reply')}|{'Session::dispatch','Session::draw'}
    report['grammar']=stats
    shutil.rmtree(grammar)
    shutil.rmtree(port)
    (examples/'routes.rs').unlink()
