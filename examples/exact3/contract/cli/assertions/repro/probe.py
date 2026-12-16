"""Look for real providers before testing the unlinked call sites."""
from pathlib import Path
import os, re, shutil, subprocess, sys

here=Path(__file__).resolve().parent
contract=here.parents[2]
modules=[p for p in contract.rglob('*.lsrk') if not {'vendor','repro','oracle'} & set(p.parts)]
bodies={p:p.read_text() for p in modules}
for probe in sorted(here.glob('*.lsrk')):
    name=re.search(r'(?:return |let count=)(\w+)\(',probe.read_text())[1]
    declared=re.compile(r'^\s*(?:pub\s+)?fn\s+'+name+r'\s*\(',re.M)
    providers=[str(p.relative_to(contract)) for p,s in bodies.items() if declared.search(s)]
    print(name,providers,flush=True)
    if name=='cl_compile_route_pages_plan':
        if 'lower/expressions/asserts.lsrk' not in providers:
            raise SystemExit('Recheck the selector provider')
        sys.path.insert(0,str(here.parent/'oracle'))
        from join import join,lower
        stage=Path(os.environ['CARGO_TARGET_DIR'])/'assertions'/'lower-probe'
        stage.mkdir(parents=True,exist_ok=True)
        shutil.copyfile(here.parent/'vendor/base/text.lsrk',stage/'text.lsrk')
        imports='from "text.lsrk" import base_validate\nfrom "text.lsrk" import base_compare\n'
        (stage/'probe.lsrk').write_text(imports+join(here.parent,lower)+probe.read_text())
        subprocess.run([os.environ['LASER'],'test','probe.lsrk'],cwd=stage,check=True)
        continue
    if providers:
        raise SystemExit('Provider found. Recheck the join and the signature.')
    check=subprocess.run([os.environ['LASER'],'check',Path('repro')/probe.name],
                         cwd=here.parent,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    print(check.stdout,end='')
    if check.returncode!=1 or 'LSR0102' not in check.stdout or name not in check.stdout:
        raise SystemExit('Unexpected diagnostic')

# These providers use the lead's pinned dependency tree. Verify the
# cursor, admission and value interfaces without inventing a
# successful lowering reply.
provider=here.parent.parent/'vendor'
stage=Path(os.environ['CARGO_TARGET_DIR'])/'assertions'/'provider-probe'
stage.mkdir(parents=True,exist_ok=True)
for path in ('contract/lower/types.lsrk','contract/lower/shared/cli_plan.lsrk',
             'contract/lower/shared/cli_app.lsrk','contract/lower/consumer/lower_ops.lsrk',
             'base/fields.lsrk','plan/shared/records.lsrk','plan/shared/values.lsrk'):
    shutil.copyfile(provider/path,stage/Path(path).name)
shutil.copyfile(here/'shared/providers.lsrk',stage/'providers.lsrk')
shutil.copyfile(here/'shared/value_test.lsrk',stage/'value_test.lsrk')
(stage/'combined.lsrk').write_text('\n'.join((stage/'value_test.lsrk').read_text().splitlines()[:2])+'\n'
    +(stage/'providers.lsrk').read_text()+'\n'+'\n'.join((stage/'value_test.lsrk').read_text().splitlines()[2:])+'\n')
result=subprocess.run([os.environ['LASER'],'check','combined.lsrk'],cwd=stage,text=True,
                      stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
print(result.stdout,flush=True)
if result.returncode and not re.search(r'shared type `Plan(?:Label|Arg|Asm)` conflicts',result.stdout):
    raise SystemExit('Recheck the shared plan interface')
for source in ['providers.lsrk','value_test.lsrk']:
    subprocess.run([os.environ['LASER'],'test',source],cwd=stage,check=True)
