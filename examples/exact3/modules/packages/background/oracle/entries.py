"""Compare the unmodified Rust result, direct K use, and a scoped skip per method."""
from pathlib import Path
import re
import shutil
import subprocess

def controls(pkg,tmp,run):
    modules=['lib','native']
    source='\n'.join(Path(f'oracle/adapter/{m}.rs').read_text() for m in modules)
    entries=re.findall(r'(?m)^\s*(?:pub fn (\w+)|fn (default|step|initial_state))\(',source)
    names=[a or b for a,b in entries]
    # Extract the type names from the actual macro invocations and enum impl.
    dst=pkg/'examples/bridge'
    types=re.findall(r'record!\(\d+, (\w+),',(dst/'fields.rs').read_text())
    types+=re.findall(r'impl Serialize for (\w+)',(dst/'codec.rs').read_text())
    names.extend(prefix+t for t in types for prefix in ('read_', 'write_'))
    assert len(names)==len(set(names)) and names and len(types)==5
    path=dst/'background.rs'
    def mark(m):
        return m[0]+'''
    if crate::MEASURE.load(std::sync::atomic::Ordering::Relaxed) {
        eprintln!("BOUND '''+m[1]+'''");
        if crate::SKIP.load(std::sync::atomic::Ordering::Relaxed) { return Ok(0); }
    }'''
    path.write_text(re.sub(r'(?m)^pub fn (bg_\w+)\([^\n]*\) -> Result[^\n]* \{',mark,path.read_text()))
    shutil.copyfile('oracle/entries.rs',pkg/'examples/bg_entries.rs')
    run('entry-build',['cargo','rustc','--offline','--locked','--release','--example','bg_entries',
        '--','-Lnative='+str(tmp),'-lstatic=bg'],cwd=pkg)
    rejected=[]
    with (tmp/'entries.log').open('w') as log:
        for name in names:
            def probe(mode):
                p=subprocess.run(['../release/examples/bg_entries',name,mode],cwd=tmp,
                    text=True,capture_output=True,timeout=60)
                print(name,mode,p.returncode,p.stdout,p.stderr,file=log,flush=True)
                return p
            stock=probe('stock')
            adapter=probe('adapter')
            assert stock.returncode==adapter.returncode==0 and stock.stdout==adapter.stdout,(name,stock,adapter)
            def accepts(x):
                return x.returncode==0 and x.stdout==stock.stdout and 'BOUND bg_' in x.stderr
            assert accepts(adapter) and not accepts(stock),name
            skip=probe('skip')
            assert 'BOUND bg_' in skip.stderr and not accepts(skip),name
            rejected.append(name)
    (pkg/'examples/bg_entries.rs').unlink()
    print('independent Rust answers and K skips refused',len(rejected),flush=True)
    return dict(public_entries=len(names),
                entry_probe=dict(command='../release/examples/bg_entries <entry> <mode>',
                                 modes=['stock','adapter','skip'],runs=3*len(names)),
                stock_substitutions_refused=rejected,scoped_skips_refused=rejected)
