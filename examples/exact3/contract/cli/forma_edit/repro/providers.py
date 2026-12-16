"""Probe the published dependency interfaces from an unmodified checkout."""
from pathlib import Path
import json, os, re, shutil, subprocess
here=Path(__file__).resolve().parent
cli=here.parents[1]
syntax=cli.parent/'syntax'
dest=Path(os.environ['CARGO_TARGET_DIR']).resolve()/'cli-forma-edit/providers'
dest.mkdir(exist_ok=True,parents=True)
subprocess.run(['python3','-B',syntax/'oracle/join.py',dest],check=True)
# A session request is not a compiler result. Probe the driver's actual
# compile entry and report the callback declaration separately.
groups=['driver','forma_params']
providers=[cli/'shared.lsrk']
for group in groups:
    providers+=sorted((cli/group).glob('*.lsrk'))
(dest/'cli_providers.lsrk').write_text('\n'.join(p.read_text() for p in providers))
results={'pin':os.environ['K_PIN'],'syntax':json.loads((dest/'joined.json').read_text()),
         'cli':[str(p.relative_to(cli)) for p in providers],'probes':{}}
callbacks=cli/'session/callbacks.lsrk'
results['session_request']='pub fn cli_compile_session_compile_path_all(' in callbacks.read_text()
results['shared_modules']=(here.parent/'oracle/shared.txt').read_text().splitlines()
for p in sorted(here.glob('*.lsrk')):
    shutil.copy(p,dest)
    provider,symbol=re.search(r'from "(.+)" import (\w+)',p.read_text()).groups()
    present=bool(re.search(r'^(?:pub )?fn '+symbol+r'\(', (dest/provider).read_text(),re.M))
    r=subprocess.run([os.environ['LASER'],'verify',p.name,'--lean'],cwd=dest,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    data=r.stdout.replace(str(dest),'$WORK')
    message=next((line.strip() for line in data.splitlines() if symbol in line and 'LSR0203' in line),'')
    if not present and not message: raise RuntimeError(data[-1000:])
    print(p.name,present,r.returncode,message)
    results['probes'][p.name]=dict(symbol=symbol,present=present,exit=r.returncode,diagnostic=message)
(here/'providers.json').write_text(json.dumps(results,indent=2)+'\n')
