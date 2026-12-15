"""Compare the two installed binaries, including real process and file requests."""
import os, shutil, subprocess as sp, json, sys
from pathlib import Path

def compare(lane,work,copy):
    stock=lane/'rust'
    cargo=shutil.which('cargo')
    env=dict(os.environ,K_BINDINGS=str(work/'explore.rs'),K_MODEL_TEST=(work/'model-test-path').read_text())
    cmd=[cargo,'build','--offline','--locked','--release','-p','exact-explore','--bin','exact-explore']
    for source,dest in [(stock,'stockcli'),(copy,'kcli')]:
        sp.run(cmd,cwd=source,env=env,check=True)
        shutil.copy2(Path(os.environ['CARGO_TARGET_DIR'])/'release/exact-explore',work/dest)
    # The original binary invokes Cargo itself. Require the pinned offline build.
    shim=work/'cli-bin'
    shim.mkdir(exist_ok=True)
    wrapper=shim/'cargo'
    wrapper.write_text('#!'+sys.executable+'\nimport os,sys\nos.execv('+repr(cargo)+',["cargo",sys.argv[1],"--offline","--locked",*sys.argv[2:]])\n')
    wrapper.chmod(0o755)
    env['PATH']=str(shim)+':'+env['PATH']
    invalid=work/'invalid.schedule'
    invalid.write_text('not a schedule\n')
    cases=[[],['model','--seed','18446744073709551616'],['model','--steps'],['model','--bad'],
           ['model','--bound','1','--seed','4660','--steps','80'],['model'],
           ['replay',str(stock/'model/golden/mutation.schedule')],['replay',str(invalid)],
           ['replay',str(work/'absent.schedule')],['mutants']]
    failures=[]
    for args in cases:
        a,b=[sp.run([work/k,*args],cwd=folder,env=env,capture_output=True) for folder,k in [(stock,'stockcli'),(copy,'kcli')]]
        if (a.returncode,a.stdout)!=(b.returncode,b.stdout) or not a.stdout or (args==['mutants'] and a.returncode):
            failures.append([args,[(p.returncode,p.stdout[:500].decode(),p.stderr[-500:].decode()) for p in (a,b)]])
    return dict(command='cargo build --offline --locked --release -p exact-explore --bin exact-explore',cases=cases,
                passed=len(cases)-len(failures),failed=len(failures),failures=failures,exit=int(bool(failures)))
