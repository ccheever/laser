"""Record the repository gate and the independent outcomes of its four checks."""
import os
from pathlib import Path
import shlex
import subprocess

def repository(work):
    root=Path.cwd().parents[3]
    env=dict(os.environ,npm_config_cache=str(work/'npm-cache'),npm_config_offline='true',
             npm_config_update_notifier='false',PYTHONDONTWRITEBYTECODE='1')
    results={}
    with Path('oracle/check-parts.txt').open('w') as out:
        for args in [['npm','run','check'],['node','scripts/caps.mjs'],['node','scripts/caps.test.mjs'],
                     ['node','scripts/issue.mjs','check'],['python3','ref-check']]:
            label=shlex.join(args)
            print(label,flush=True)
            p=subprocess.run(args,cwd=root,env=env,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
            log=p.stdout.replace(str(root),'$CHECKOUT').replace(str(work),'$TMPDIR').replace(str(Path.home()),'$HOME')
            print(label,log.rstrip(),label+' exit '+str(p.returncode),sep='\n',file=out,flush=True)
            results[label]=p.returncode
    return dict(exits=results,output='oracle/check-parts.txt')
