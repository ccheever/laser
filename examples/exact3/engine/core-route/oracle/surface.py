from pathlib import Path
import json,re,shutil

def compare(d,rust,deps,run):
    work=d/'surface'
    adapter=work/'adapter'
    adapter.mkdir(parents=True,exist_ok=True)
    for f in Path('oracle/adapter').glob('*.rs'):
        shutil.copyfile(f,adapter/f.name)
    for name in ['surface.rs','fixture.rs']:
        shutil.copyfile(Path('oracle')/name,work/name)
    shutil.copyfile(d/'port.rs',adapter/'bindings.rs')
    literals=sorted(set(re.findall(r'b"([^"\\]*)"',(d/'port.lsrk').read_text())))
    (adapter/'fixes.rs').write_text('pub const LITERALS: &[&str]=&'+json.dumps(literals,ensure_ascii=False)+';')
    run('rustc','--edition=2021','-O',work/'surface.rs',*deps,'-Lnative='+str(d),'-lstatic=port','-o',work/'probe',cwd=rust)
    return int(run(work/'probe'))
