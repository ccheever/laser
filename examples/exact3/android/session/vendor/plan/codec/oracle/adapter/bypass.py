"""Refuse each early return in a separate binding, outside the Cargo run."""
import json
import os
from pathlib import Path
import re
import resource
import shutil
import subprocess

resource.setrlimit(resource.RLIMIT_CORE,(0,0))
env=os.environ
here=Path(__file__).resolve().parent
release=Path(env['CARGO_TARGET_DIR'])/'release'
work=Path.cwd()
src=work/'overlay/plan/src'
bind=(work/'imageabi/image.rs').read_text()
names=['plan_adapter_catalog','plan_table_name','plan_codec_table_digest',
       'plan_adapter_masks','plan_adapter_image','plan_adapter_decode','plan_adapter_validate']
for name in names:
    pattern='pub fn '+name+r'\([^\n]*?\) -> Result<[^\n]+?\{'
    absent=37 if name in ('plan_adapter_decode','plan_adapter_validate') else 0
    body=f'\n    if std::env::var("PLAN_SKIP").as_deref()==Ok("{name}") {{ eprintln!("omitted {name}"); return Ok({absent}); }}'
    bind,n=re.subn(pattern,lambda m:m[0]+body,bind)
    assert n==1,(name,n)
(work/'fault_bind.rs').write_text(bind)
flags=[env['PLAN_RUSTC'],'--edition=2021','-O','-Cpanic=abort','-L.']
subprocess.run([*flags,'--crate-type=rlib','--crate-name=plan_codec_k','fault_bind.rs',
                '-lstatic=image','-o','libfaults.rlib'],check=True)
deps=['-Ldependency='+p for p in sorted({str(p.parent) for p in release.rglob("*.rlib")})]
for name in ['codec_k.rs','projection.rs','errors.rs']:
    shutil.copyfile(src/name,work/name)
shutil.copyfile(here/'compare.rs',work/'compare.rs')
subprocess.run([*flags,'compare.rs','--extern','plan_codec_k=libfaults.rlib',
                '--extern','exact_plan='+str(release/'libexact_plan.rlib'),*deps,'-o','compare'],check=True)
codes={}
for skip in ['',*names]:
    p=subprocess.run(['./compare'],env=dict(env,PLAN_SKIP=skip),capture_output=True,text=True)
    if skip:
        assert p.returncode and f'omitted {skip}\n' in p.stderr and 'panicked at' in p.stderr,(skip,p.stderr)
        codes[skip]=p.returncode
    else:
        assert p.returncode==0,p.stderr
# Compare both sides of the actual Format-7 directory bound. Isolate
# the aborting cases and compare the payload after the panic location.
shutil.copyfile(here/'limit.rs',work/'limit.rs')
subprocess.run([*flags,'limit.rs','--extern','plan_codec_k=libplan_codec_k.rlib',
                '--extern','exact_plan='+str(release/'libexact_plan.rlib'),*deps,'-o','limit'],check=True)
results={}
for mode in ['fit','rust','k','structure']:
    p=subprocess.run(['./limit',mode],capture_output=True,text=True)
    if mode in ('rust','k'):
        message='table `list_maxima` exceeds Format-7 24-bit row limit'
        assert p.returncode and message in p.stderr.splitlines(),(mode,p.stderr)
        results[mode]=message
    else:
        assert not p.returncode and 'bytes matched' in p.stdout,(mode,p.stderr)
        results[mode]=p.stdout.strip()
(work/'limits.json').write_text(json.dumps(results))
(work/"binding_refusals.json").write_text(json.dumps(codes))
