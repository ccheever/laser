"""Probe the published dependency interfaces from an unmodified checkout."""
from pathlib import Path
import json, os, re, shutil, subprocess, sys
here=Path(__file__).resolve().parent
cli=here.parents[1]
syntax=cli.parent/'syntax'
dest=Path(os.environ['CARGO_TARGET_DIR']).resolve()/'cli-forma-edit/providers'
dest.mkdir(exist_ok=True,parents=True)
for name in ('joined.lsrk','joined.json'):
    (dest/name).unlink(missing_ok=True)
join=subprocess.run(['python3','-B',syntax/'oracle/join.py',dest],text=True,capture_output=True)
if join.returncode:
    assembly=dict(exit=join.returncode,error=join.stderr.strip().replace(str(syntax),'$SYNTAX').replace(str(dest),'$WORK'))
else:
    assembly=json.loads((dest/'joined.json').read_text())
# A session request is not a compiler result. Probe the driver's actual
# compile entry and report the callback declaration separately.
# Use the driver's own production join and its exact imported siblings.
os.environ['CARGO_TARGET_DIR']=str(dest)
sys.path.insert(0,str(cli/'driver/oracle'))
import stage
stage.stage()
providers=[cli/'shared/compile_call.lsrk',*(cli/'driver'/(k+'.lsrk') for k in (cli/'driver/order').read_text().split())]
params=sorted((cli/'forma_params').glob('*.lsrk'))
providers+=params
for module in stage.work.glob('*.lsrk'):
    shutil.copyfile(module,dest/module.name)
(dest/'cli_providers.lsrk').write_text(stage.join([(dest/'driver.lsrk').read_text(),*(p.read_text() for p in params)]))
results={'pin':os.environ['K_PIN'],'syntax':assembly,
         'cli':[str(p.relative_to(cli)) for p in providers],'probes':{}}
callbacks=cli/'session/callbacks.lsrk'
results['session_request']='pub fn cli_compile_session_compile_path_all(' in callbacks.read_text()
results['shared_modules']=(here.parent/'oracle/shared.txt').read_text().splitlines()
lower=cli/'vendor/contract/lower'
none=next(line for line in (lower/'foundation/bytes.lsrk').read_text().splitlines() if line.startswith('const CL_NONE:'))
query=(lower/'design_rows/query.lsrk').read_text()
request=re.search(r'(?m)^pub fn cl_rows_request\(.*(?:\n[ \t]+[^\n]*)*',query)[0]
(dest/'row_query.lsrk').write_text(none+'\n'+request+'\n')
for p in sorted(here.glob('*.lsrk')):
    shutil.copy(p,dest)
    provider,symbol=re.search(r'from "(.+)" import (\w+)',p.read_text()).groups()
    if provider=='joined.lsrk' and join.returncode:
        declarations=[]
        for module in sorted(syntax.glob('*/*.lsrk')):
            for line in module.read_text().splitlines():
                if re.match(r'^(?:pub )?fn '+symbol+r'\(',line):
                    declarations.append([str(module.relative_to(syntax)),line])
        results['probes'][p.name]=dict(symbol=symbol,join_failed=True,declarations=declarations)
        print(p.name,assembly['error'][:150],declarations)
        continue
    present=bool(re.search(r'^(?:pub )?fn '+symbol+r'\(', (dest/provider).read_text(),re.M))
    r=subprocess.run([os.environ['LASER'],'verify',p.name,'--lean'],cwd=dest,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    data=r.stdout.replace(str(dest),'$WORK')
    message=next((line.strip() for line in data.splitlines() if symbol in line and 'LSR0203' in line),'')
    if r.returncode and not message:
        message=next((s for s in data.splitlines() if 'Error' in s or 'LSR' in s or 'K line' in s),data[:180])[:300]
    if present:
        results.setdefault('signatures',{})[symbol]=next(s for s in (dest/provider).read_text().splitlines() if 'fn '+symbol+'(' in s)
    print(p.name,present,r.returncode,message)
    results['probes'][p.name]=dict(symbol=symbol,present=present,exit=r.returncode,diagnostic=message)
# Exercise both completions with the lowerer's actual request function.
env=dict(os.environ)
import runpy
sdks=runpy.run_path(str(here.parent/'oracle/stage.py'))['compatible_sdks']()
if sdks:env['SDKROOT']=str(sdks[0])
test=json.loads(subprocess.check_output([os.environ['LASER'],'test','rows.lsrk','--json'],env=env,cwd=dest,text=True))
assert test['ok'] and len(test['entries'])==1 and test['entries'][0]['status']=='complete'
results['probes']['rows.lsrk']['passed']=test['passed']
(here/'providers.json').write_text(json.dumps(results,indent=2)+'\n')
