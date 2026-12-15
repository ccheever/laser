"""Bypass one generated session method in each negative process."""
import os
from pathlib import Path
import re
import sys
import subprocess
import json
import resource

resource.setrlimit(resource.RLIMIT_CORE,(0,0))
env=os.environ
work=Path.cwd()
here=Path(__file__).resolve().parent
bind=(work/'constructabi/construct.rs').read_text()
pattern=r'pub fn r#(blank|begin|resume|need|snapshot|publish|make_\w+)\([^\n]*?\) -> Result<(\w+), Error> \{'
names=[]
def skip(match):
    name,ty=match.groups()
    names.append(name)
    absent={'u32':'37','bool':'false','u64':'4294967295'}[ty]
    return match[0]+f'\n        if std::env::var("PLAN_SKIP").as_deref()==Ok("{name}") {{ eprintln!("omitted {name}"); return Ok({absent}); }}'
fault=re.sub(pattern,skip,bind)
assert len(names)==len(set(names))==94,names
if sys.argv[1:]==['bind']:
    (work/'negative.rs').write_text(fault)
    subprocess.run([env['PLAN_RUSTC'],'--crate-type=rlib','--crate-name=plan_builder_k',
                    '--edition=2021','-O','negative.rs','-Lnative=.','-lstatic=construct',
                    '-o','libplan_builder_k-negative.rlib'],check=True)
    sys.exit()

scenario=(here.parent/'scenario.rs').read_text()
assert scenario.count('fn main() {')==1
(work/'cases.rs').write_text(scenario.replace('fn main() {','fn main() {\n    extra();')+(here/'extra.rs').read_text())
libs=[Path(p) for line in (work/'negative-build.log').read_text().splitlines() if line.startswith('{')
      for p in json.loads(line).get('filenames',[]) if p.endswith('.rlib')]
library,=[p for p in libs if p.name=='libexact_plan.rlib']
deps=['-Ldependency='+str(p) for p in sorted({p.parent for p in libs}|{work})]
subprocess.run([env['PLAN_RUSTC'],'--edition=2021','-Cpanic=abort','-O','cases.rs',
                '--extern','exact_plan='+str(library),'--extern','plan_builder_k=libplan_builder_k-negative.rlib',
                *deps,'-o','cases'],check=True)
codes={}
for name in ['',*names]:
    p=subprocess.run(['./cases'],env=dict(env,PLAN_SKIP=name),capture_output=True,text=True)
    if name:
        assert p.returncode and f'omitted {name}\n' in p.stderr and 'panicked at' in p.stderr,(name,p.stderr)
        codes[name]=p.returncode
    else:
        assert p.returncode==0,p.stderr
        assert (work/'scenario.bin').read_bytes()==(work/'stock-scenario.bin').read_bytes()
(work/'binding_refusals.json').write_text(json.dumps(codes))
