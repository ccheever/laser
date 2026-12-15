"""Run from check.sh. Only the scratch workspace receives Rust overlays."""
import csv
import json
import os
import platform
import re
from pathlib import Path
import shutil
import subprocess
import sys

import faults
import identity
import integration
import measure
import pack
import portable
import verify

env = os.environ
work = Path(env['TMPDIR']).resolve()
tree = work / 'workspace'
laser = env['LASER']
commands = []
env['EW_LIB'] = str(work)
env['RUST_TEST_THREADS'] = '1'
env.setdefault('LASER_WASM_CC',shutil.which('clang') or 'clang')


def run(*args, cwd=None, fault=False):
    cmd = list(map(str,args))
    shown = ' '.join(cmd).replace(laser,'$LASER').replace(str(work),'$BUILD')
    shown = shown.replace(env['CARGO_TARGET_DIR'],'$CARGO_TARGET_DIR')
    commands.append(shown)
    print(shown,flush=True)
    p = subprocess.run(cmd, cwd=cwd, stdout=subprocess.PIPE,
                       stderr=subprocess.PIPE, text=True, timeout=10800 if cmd[0]=='kmutate' else 900)
    if p.returncode and not fault:
        print(p.stderr)
    if fault=='mutation':
        if p.returncode and 'FAIL test_' in p.stdout+p.stderr:
            return p.stdout+p.stderr
        raise AssertionError((shown,p.returncode,p.stdout[-400:],p.stderr[-400:]))
    if fault:
        if p.returncode and 'test result: FAILED' in p.stdout:
            return p.stdout
        print(p.stdout[-2000:])
        raise AssertionError('adapter bypass was not rejected by a running test')
    if p.returncode:
        print(p.stdout)
        p.check_returncode()
    return p.stdout + (p.stderr if cmd[0]=='kmutate' else '')


def mutations():
    result={}
    all_rows=[]
    # kmutate puts conditions before arithmetic and constants. These
    # budgets cover all conditions in this revision with a single shuffle.
    for stem,limit in [('capacity',40),('state',175),('mailbox',221)]:
        dst=work/(stem+'-1.tsv')
        report=run('kmutate',stem+'.lsrk','--root','.','--run','./check.sh replay',
                   '--jobs','2','--max',limit,'--seed',1,'--out',dst)
        print(report,flush=True)
        possible=int(re.search(r'(\d+) possible faults',report)[1])
        with dst.open() as f:
            rows=list(csv.DictReader(f,delimiter='\t'))
        assert len(rows)==min(possible,limit)
        all_rows.extend(dict(seed=1,**r) for r in rows)
        result[stem+'-1']=dict(possible=possible,seeded=len(rows),
            conditions=sum(r['class']=='1' for r in rows),
            invalid_ranges=sum('..<' in r['source'] and r['was']=='<' and r['became']=='<=' for r in rows),
            refused=sum(r['result']=='refused' for r in rows))
    with (work/'mutations.tsv').open('w',newline='') as f:
        writer=csv.DictWriter(f,fieldnames=all_rows[0],delimiter='\t',lineterminator='\n')
        writer.writeheader()
        writer.writerows(all_rows)
    assert all(row['result']=='refused' for row in all_rows)
    return result


def main():
    base=identity.base()
    proof=verify.verify(work,laser,run)
    if not {'bench','harvest'}.intersection(sys.argv):
        linker=identity.wasm_linker(work)
    if 'k' in sys.argv:
        portable.replay(work,laser,run)
        portable.replay(work,laser,run,full=True)
        return
    rust=Path(env['RUST_TREE']).resolve()
    tests=integration.prepare(tree,rust)
    if 'harvest' in sys.argv:
        integration.capacity(tree,tests,run)
        verify.native(work,laser,run)
        print(integration.observe(tree,work,rust,run,refresh=True))
        return
    if 'bench' in sys.argv:
        measure.bench(tree,work,rust,run)
        return
    tool=json.loads(run('python3','oracle/identity.py'))
    evidence=dict(exact3=env['EXACT3_PIN'],**tool,base=base,wasm_linker=linker,
                  rust_test_threads=int(env['RUST_TEST_THREADS']),
                  rustc=run('rustc','--version').strip(),host=platform.platform(),
                  rung1=proof)
    evidence['rung1']['residual']=proof['lean_total_sites']-proof['lean_approved_sites']
    diff=evidence['rung2']={}
    diff['scalars']=verify.scalars(work,run)
    diff['capacity_vectors']=integration.capacity(tree,tests,run)
    diff['native_steps']=verify.native(work,laser,run)
    diff['observed']=integration.observe(tree,work,rust,run)
    diff['portable']=portable.replay(work,laser,run)
    diff['long']=portable.replay(work,laser,run,full=True)
    data=pack.load()
    diff['portable_overlap']=sum(min(len(seq),180) for seq in data.values() if len(seq)>180)
    assert diff['long']['steps']+diff['portable']['steps']-diff['portable_overlap']==diff['native_steps']
    integration_start=len(commands)
    stock=integration.suites(tree,run)
    result=integration.integrated(tree,work,rust,run)
    assert all(result[k]==v for k,v in stock.items())
    evidence['rung3']=dict(stock=stock,adapter=result,dependent='exact-apple-inputs')
    mutation_start=len(commands)
    diff['review_faults'],diff['guard_faults']=faults.audit(work,laser,run)
    diff['mutation_oracle']='short three-arm tests followed by every saved native trace on success'
    diff['mutations']=mutations()
    evidence['identity_commands']=commands[2:4]
    evidence['commands_by_rung']={
        '1':commands[:2],
        '2':commands[4:integration_start]+commands[mutation_start:],
        '3':commands[integration_start:mutation_start],
    }
    (work/'evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
    print('worker evidence written to',work/'evidence.json',flush=True)


if __name__=='__main__':
    main()
