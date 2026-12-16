"""Refuse even a bypass returning the right result for each installed binding."""
from pathlib import Path
import os,re,shutil,subprocess

def check(tmp,package,record):
    root=tmp/'controls'
    root.mkdir(exist_ok=True)
    abi=package/'ce-bindings'
    shutil.copy(abi/'archive.rs',root)
    code=(abi/'lib.rs').read_text()
    # Discover used entries in the installed code, including bare imports.
    src=package/'src'
    sites='\n'.join((src/f).read_text() for f in ('data.rs','data/subscriptions.rs','ibex_carrier.rs'))
    names=set(re.findall(r'\b(c[ed]_\w+)\s*\(',sites)) & set(re.findall(r'^pub fn (c[ed]_\w+)\(',code,re.M))
    rows=[row.split('\t') for row in Path('oracle/bindings.tsv').read_text().splitlines()]
    cases={name:(args,expected) for name,args,expected in rows}
    assert len(cases)==len(rows) and names==set(cases),names^set(cases)
    calls=[]
    for name in sorted(names):
        args,expected=cases[name]
        marker=f'    let v=archive::{name}('
        assert code.count(marker)==1,name
        # A separate executable injects the correct return BEFORE the real
        # call. Require a witness even when every scalar result is correct.
        fault=f'    if std::env::var("BYPASS").as_deref()==Ok("{name}") {{return Ok({expected});}}\n'
        code=code.replace(marker,fault+marker)
        calls.append(f'    assert_eq!({name}({args}).unwrap(),{expected},"{name}");')
    (root/'probe.rs').write_text(code+'\nfn main(){\n'+'\n'.join(calls)+'\n}\n')
    subprocess.run(['rustc','--edition=2021','probe.rs','-L',tmp,'-lstatic=data','-o','probe'],cwd=root,check=True)
    trace=root/'calls.log'
    refused=[]
    for missing in ['']+sorted(names):
        trace.unlink(missing_ok=True)
        subprocess.run(['./probe'],cwd=root,check=True,env=dict(os.environ,BYPASS=missing,CE_DATA_TRACE=str(trace)))
        actual={line.split()[-1] for line in trace.read_text().splitlines()}
        assert names-actual==({missing} if missing else set()),(missing,names-actual)
        if names!=actual: refused.append(missing)
    assert set(refused)==names
    record['binding_controls']=dict(entries=len(names),refused=len(refused),symbols=refused)
    print('binding bypasses refused',len(refused),'of',len(names),flush=True)
