"""Refuse every silent early return at the lead adapter boundary."""
import json
import os
from pathlib import Path
import re
import resource
resource.setrlimit(resource.RLIMIT_CORE,(0,0))
import subprocess

here=Path(__file__).resolve().parent
env=os.environ
work=Path.cwd()
release=Path(env['CARGO_TARGET_DIR'])/'release'
rust=Path(env['RUST_TREE'])
bind=(work/'bridgeabi/bridge.rs').read_text()
names=['plan_entry_identifier','plan_bridge_read','plan_bridge_string','plan_bridge_step','plan_env_build']
names+=re.findall(r'(?m)^\s*fn (\w+)\(', (here/'owner.lsrk').read_text())
assert len(names)==len(set(names)) and len(names)>5
for name in names:
    pattern=r'pub fn (?:r#)?'+name+r'\([^\n]*?\) -> Result<[^\n]+?\{'
    body=f'\n        if std::env::var("PLAN_SKIP").as_deref()==Ok("{name}") {{ eprintln!("omitted {name}"); return Ok(Default::default()); }}'
    bind,n=re.subn(pattern,lambda m:m[0]+body,bind)
    assert n==1,(name,n)
(work/'skip_bind.rs').write_text(bind)
flags=[env['PLAN_RUSTC'],'--edition=2021','-O','-Cpanic=abort','-L.']
subprocess.run([*flags,'--crate-type=rlib','--crate-name=plan_k_bindings','skip_bind.rs',
                '-lstatic=bridge','-o','libskip.rlib'],check=True)
deps=['-Ldependency='+p for p in sorted({str(p.parent) for p in release.rglob("*.rlib")})]
subprocess.run([*flags,here/'skip.rs','--extern','plan_k_bindings=libskip.rlib',
                '--extern','exact_plan='+str(release/'libexact_plan.rlib'),*deps,'-o','skip'],check=True)
out=work/'skip-out'
out.mkdir(exist_ok=True)
def attempt(skip):
    result=subprocess.run([work/'skip'],cwd=rust/'plan',env=dict(env,PLAN_SKIP=skip,OUT_DIR=str(out)),
                          stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,timeout=60)
    if not skip:
        assert result.returncode==0,result.stdout
        for filename in ['collection.rs','account_collection.rs','paged_collection.rs']:
            candidates=list((release/'build/exact-plan').glob('*/out/'+filename))
            assert candidates and all((out/filename).read_bytes()==f.read_bytes() for f in candidates)
    else:
        assert result.returncode and f'omitted {skip}\n' in result.stdout and 'panicked at' in result.stdout,(skip,result.stdout)
    return result.returncode

assert attempt('')==0
result={name:attempt(name) for name in names}
(work/'skip.json').write_text(json.dumps(result,indent=2)+'\n')
print(f'{len(result)} of {len(names)} mutations rejected')
