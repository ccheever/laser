"""Build the unmodified reference beside the candidate in a scratch binary."""
import json, re, shutil
from pathlib import Path

def compare(d,rust,deps,run):
    root=d/'grammar'
    adapter=root/'adapter'
    adapter.mkdir(parents=True,exist_ok=True)
    for src in Path('oracle/adapter').glob('*.rs'):
        shutil.copyfile(src,adapter/src.name)
    for name in ['fixture.rs','generated.rs','pairs.rs']:
        src=Path('oracle')/name
        if src.exists(): shutil.copyfile(src,root/name)
    # Only a completed foreign call can advance the probe's counter.
    bindings=(d/'port.rs').read_text()
    marker='LaserError::from_status(st)?;'
    assert marker in bindings
    (adapter/'bindings.rs').write_text(bindings.replace(marker,marker+' crate::hit();'))
    if (root/'fixture.rs').exists():
        literals=sorted(set(re.findall(r'b"([^"\\]*)"',(d/'port.lsrk').read_text())))
        (adapter/'fixes.rs').write_text('pub const LITERALS: &[&str]=&'+json.dumps(literals,ensure_ascii=False)+';')
    run('rustc','--edition=2021','-O',root/'generated.rs',*deps,'-Lnative='+str(d),'-lstatic=port','-o',root/'probe',cwd=rust)
    log=run(root/'probe')
    print(log,flush=True)
    result={}
    refusals=None
    for line in log.splitlines():
        if line.startswith('table validation refusals '):
            refusals=int(line.split()[-1])
            continue
        name,count,killed=line.split()
        assert name not in result and int(killed)>0
        result[name]=dict(compared=int(count),skip_refused=int(killed))
    entries=Path('oracle/parsers').read_text().split()
    assert entries and all(result[e]['compared']>=1_000_000 for e in entries)
    assert refusals and refusals<result['table_validate']['compared']
    result['table_validate']['refusals']=refusals
    return result
