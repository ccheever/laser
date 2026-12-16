"""Use the lead's production join and overlay without publishing sibling ledgers."""
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

group=Path.cwd()
root=group.parent
sys.path.insert(0,str(root/'oracle'))
sys.path.insert(0,str(root/'oracle/adapter'))
import join, overlay, report, witness, lifecycle
from imports import verify_base

target=Path(os.environ['CARGO_TARGET_DIR']).resolve()
rust=Path(os.environ['RUST_TREE']).resolve()
laser=os.environ['LASER']
work=Path(tempfile.mkdtemp(dir=target,prefix='shelves.'))
print('Integration logs in',work,flush=True)
os.environ['TMPDIR']=str(work)
commands=[]
def run(*args,cwd=work,label=None,suite=False):
    cmd=list(map(str,args))
    log=work/(label or 'log'+str(len(commands)))
    short=' '.join(cmd).replace(str(work),'$work').replace(str(target),'$target').replace(laser,'$LASER')
    with log.open('w') as out:
        p=subprocess.run(cmd,cwd=cwd,stdout=out,stderr=subprocess.STDOUT)
    output=log.read_text()
    commands.append(dict(command=short,exit=p.returncode))
    if suite:
        assert bool(p.returncode)==(' ... FAILED' in output),output[-1600:]
    if p.returncode and not suite:
        raise SystemExit(short+'\n'+output[-3000:])
    return output

cargo=['cargo','test','--offline','--locked']
suites=['--no-fail-fast','-p','exact-game-render-core','-p','exact-game-2d','--','--test-threads=2']
focused=sys.argv[1:]==['focused']
if not focused:
    run(*cargo,*suites,cwd=rust/'game',label='stock.log',suite=True)
verify_base(root)
join.work=work
result=join.join([line.split()[0] for line in (root/"GROUPS.tsv").read_text().splitlines()[1:]])
import arithmetic
arithmetic.compare(run,work,rust,focused)
tree,digest=overlay.prepare(run,work,rust,target,laser,trace=False)
witness.instrument(work,tree)
os.environ['CARGO_TARGET_DIR']=str(work/'adapter-target')
print('Testing adapter',flush=True)
if focused:
    run(*cargo,'-p','exact-game-render-core','--lib','--test','suite','--','arrival::tests::',
        'shelf_waits::','shelf_ready::','asset_geometry::','--test-threads=2',cwd=tree/'game',label='adapter.log')
    witness.check(work)
    sys.exit()
run(*cargo,*suites,cwd=tree/'game',label='adapter.log',suite=True)
report.compare(work)
witness.check(work)
lifecycle.check(work,rust,tree,target,Path(os.environ['CARGO_TARGET_DIR']))
print('Testing exhaustive shelf laws',flush=True)
slow=run(*cargo,'-p','exact-game-render-core','--test','suite','shelf_ready::','--','--ignored',
         '--nocapture','--test-threads=1',cwd=tree/'game',label='shelf-laws.log')
print(slow[-1300:])

(work/'commands.json').write_text(json.dumps(commands))
report.publish(work)
