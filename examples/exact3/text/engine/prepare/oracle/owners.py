"""Build owner bindings from the same shared modules as the engine join."""
import json
from pathlib import Path
import re
import sys

from groups import fragment
from run import here, laser, run, scratch

folder=Path(__file__).resolve().parent
owners={'schedule': ('TePrepareSchedule','checkpoints retirement'),
        'view': ('TePrepareView','flow columns levels runs breaks discretionary'),
        'index': ('TePrepareIndex','flow levels runs safety breaks item_rows discretionary shape_wait')}

def parts(name):
    owner, modules=owners[name]
    src=folder.parent/(name+'_owner.lsrk')
    deps=[here/'shared.lsrk']+[here/'shared'/(m+'.lsrk') for m in modules.split()]
    prefix='\n'.join(fragment(p) for p in deps).replace('pub fn ','fn ')+'\n'
    return owner,src,prefix

def build(name):
    owner,src,prefix=parts(name)
    unit='prep_'+name
    (scratch/(unit+'.lsrk')).write_text(prefix+fragment(src))
    info=json.loads(run(laser,'build',unit+'.lsrk','--owner',owner,'--release','--lean',
                       '--emit-abi',unit,'--static-lib','lib'+unit+'.a','--json'))
    assert info['verification_mode']=='lean4'
    lean=info['lean_ir']
    return dict(approved=lean['approved'],residual=lean['total']-lean['approved'])

if __name__=='__main__':
    print(build(sys.argv[1]))

def stage(engine):
    workspace=engine.parents[2]
    for name in owners:
        result=build(name)
        unit='prep_'+name
        (scratch/(unit+'.json')).write_text(json.dumps(result))
        dep=workspace/unit
        dep.mkdir(exist_ok=True)
        (dep/'Cargo.toml').write_text(f'[package]\nname="{unit}"\nversion="0.1.0"\nedition="2021"\n[lib]\npath="lib.rs"\n')
        s=(scratch/unit/(unit+'.rs')).read_text()
        (dep/'lib.rs').write_text(s+f'\n#[link(name="{unit}",kind="static")] extern "C" {{}}\n')
        crate=engine.parent/'Cargo.toml'
        crate.write_text(crate.read_text().replace('[dependencies]',f'[dependencies]\n{unit} = {{ path = "../../{unit}" }}'))
        lock=workspace/'Cargo.lock'
        text=lock.read_text()
        at=text.index('dependencies = [',text.index('name = "exact-text"'))
        lock.write_text(text[:at]+text[at:].replace(' "libm",',f' "libm",\n "{unit}",',1)+
                        f'\n[[package]]\nname = "{unit}"\nversion = "0.1.0"\n')

# Applied only to a second build after the unmodified suites have run.
changes={'schedule':dict(charge='u32::MAX',resume='false',front='u64::MAX',commit='false'),
         'view':dict(add='false',find='u32::MAX',level='false',changed='!v',scan='u64::MAX',
                     run='false',cluster='u64::MAX'),
         'index':dict(issue='false',settle='false',atomic='u64::MAX',cache='false',
                      keys='false',cell='false',header='v^1',safe='!v',trim='u64::MAX',
                      point='v^1',hyphen='0x4045000000000000')}

def instrument(staged,originals):
    expected=set()
    for owner,methods in changes.items():
        path=staged/('prep_'+owner)/'lib.rs'
        originals[path]=path.read_bytes()
        s=path.read_text()
        assert set(re.findall(r'pub fn r#(\w+)\(',s))==set(methods)
        for method,change in methods.items():
            name='owner_'+owner+'_'+method
            expected.add(name)
            i=s.index('{',s.index('pub fn r#'+method+'('))+1
            j=s.index('\n    }',i)
            s=s[:i]+'''
        let v=(|| -> Result<_, Error> {'''+s[i:j]+'''
        })()?;
        static FIRST: std::sync::Once = std::sync::Once::new();
        FIRST.call_once(||std::fs::write(concat!(env!("TMPDIR"),"/called/'''+name+'''"),b"").unwrap());
        static ALTER:std::sync::OnceLock<bool>=std::sync::OnceLock::new();
        Ok(if *ALTER.get_or_init(||std::env::var("TE_ALTER").as_deref()==Ok("'''+name+'''")) {'''+change+'''} else { v })'''+s[j:]
        path.write_text(s)
    return expected
