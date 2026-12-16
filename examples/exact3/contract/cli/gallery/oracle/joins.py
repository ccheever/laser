"""Seed only the local lines of the two provider joins."""
from pathlib import Path
import csv
import json
import os
import re
import shutil
import sys


def replay(name):
    if name=='events':
        p=Path('events.lsrk')
        p.write_text(Path('event-prefix.in').read_text()+p.read_text())
        # Either a handler or a declaration can expose an event edit.
        tests=['handler_test.lsrk','actions_test.lsrk']
    else:
        Path('roles.lsrk').write_text(Path('role_support.lsrk').read_text()+Path('roles.in').read_text())
        tests=['actions_test.lsrk']
    import subprocess
    for test in tests:
        result=subprocess.run([os.environ['LASER'],'test',test])
        if result.returncode:
            sys.exit(result.returncode)


def run_audits():
    sys.path.insert(0,str(Path.cwd().parent/'oracle'))
    from group_runner import run,work,repo,evidence,compiler_pin,oracle,rustc
    dest=work/'joined'
    dest.mkdir(exist_ok=True)
    for p in work.glob('*.lsrk'):
        shutil.copyfile(p,dest/p.name)
    shutil.copyfile(oracle/'alias.rs',work/'alias.rs')
    rustc('alias','alias',deps=('exact_kernel_style',))
    t=run(2,'alias',['./alias'])
    assert t==(oracle/'joins/alias.tsv').read_text()
    name,index=t.strip().split('\t')
    assert name=='xmark' and index.isdigit()
    with (dest/'actions_test.lsrk').open('a') as f:
        f.write(f'\npub fn test_cli_last_alias() -> bool:\n\treturn cli_inert_role(b"{name}")=={index}\n')
    event=(repo/'events.lsrk').read_text()
    joined=(work/'events.lsrk').read_text()
    assert joined.endswith(event)
    (dest/'event-prefix.in').write_text(joined[:-len(event)])
    shutil.copyfile(repo/'vendor/lower/roles.lsrk',dest/'roles.in')
    for name in ('events','role_support'):
        src=name+'.lsrk'
        shutil.copyfile(repo/src,dest/src)
        path=work/(name+'-audit.tsv')
        path.unlink(missing_ok=True)
        script='if [ -n "${LANE_ROOT:-}" ]; then . "$LANE_ROOT/lane-env.sh"; fi; exec python3 -B "$JOIN_DRIVER" '+name
        output=run(2,'audit_'+name,['kmutate',src,'--root','.', '--jobs','2','--max','40',
                   '--seed','1','--timeout','180','--out',path,'--run',script],
                   cwd=dest,exits=(0,1),JOIN_DRIVER=str(Path(__file__).resolve()))
        # Restore normal provider text for the next consumer.
        shutil.copyfile(work/'events.lsrk',dest/'events.lsrk')
        print(output[:900],flush=True)
        m=re.search(r'(\d+) possible faults, trying (\d+)',output)
        assert m,output[-1200:]
        with path.open() as f:
            rows=list(csv.DictReader(f,delimiter='\t'))
        assert len(rows)==min(40,int(m[1]))==int(m[2])
        with (repo/'mutation-survivors.tsv').open() as f:
            known={tuple(r[:4]) for r in csv.reader(f,delimiter='\t') if r[0]==src and r[4]}
        survivors=[r for r in rows if r['result']=='SURVIVED']
        refused=sum(r['result']=='refused' for r in rows)
        evidence['rungs']['2'][-1].update(seeded=len(rows),refused=refused,survivors=survivors)
        assert refused+len(survivors)==len(rows)
        assert {(r['file'],r['line'],r['was'],r['became']) for r in survivors}==known
    assert compiler_pin()==evidence['compiler_pin']
    if __name__=='__main__':
        (repo/'joined-evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')


if __name__=='__main__':
    if len(sys.argv)>1:
        replay(sys.argv[1])
    else:
        run_audits()
