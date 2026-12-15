"""Compare the two installed binaries, including real process and file requests."""
import os, shutil, subprocess as sp, json, sys
from pathlib import Path

def compare(stock,work,copy):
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
    schedules=['','\n','\r','exact-schedule','exact-schedule 1 0 1','exact-schedule 2 10 1','exact-schedule 2 65536 1','exact-schedule 2 0 +7','exact-schedule 2 0 7\n\n','exact-schedule 2 0 1\r\ndrain\r\n']
    commands=['call bad 3 0','call post','create 1 bad 3','drop -2','life 1 bogus','end','restore','suspend','resume','retire 9','reload','refuse-next','abort','call post 1 65536','deliver 1 0 value -9223372036854775808','deliver 1 0 value 9223372036854775808','deliver 1 0 value -0','restore-from bad','delay extra','drain']
    schedules+=['exact-schedule 2 0 7\n'+c+'\n' for c in commands]
    numbers=['','+','0001','1_0','+0','-0','3.0',' 4','١','0000000000000000000000001','1\n','00018446744073709551615','18446744073709551616','00+1']
    cases.extend([["model","--bound","0","--steps","0","--seed",arg] for arg in numbers])
    for i,contents in enumerate(schedules):
        path=work/f'edge-{i}.schedule'
        path.write_text(contents)
        cases.append(['replay',str(path)])
    failures=[]
    for args in cases:
        a,b=[sp.run([work/k,*args],cwd=folder,env=env,capture_output=True) for folder,k in [(stock,'stockcli'),(copy,'kcli')]]
        if (a.returncode,a.stdout)!=(b.returncode,b.stdout) or not a.stdout or (args==['mutants'] and a.returncode):
            failures.append([args,[(p.returncode,p.stdout[:500].decode(),p.stderr[-500:].decode()) for p in (a,b)]])
    processes,extra=process_cases(stock,copy,work,env)
    failures.extend(extra)
    return dict(process_cases=processes,command='cargo build --offline --locked --release -p exact-explore --bin exact-explore',cases=cases,
                passed=len(cases)+len(processes)-len(failures),failed=len(failures),failures=failures,exit=int(bool(failures)))

def process_cases(stock, copy, work, env):
    """Give each real CLI the same process result, including exec failure."""
    directory=work/'process-fixture'
    directory.mkdir(exist_ok=True)
    executable=directory/'cargo'
    inputs=[
        ('unavailable',None,b'',0),
        ('failed',b'',b'failed \x01\n"\t\\\r\xff',1),
        ('invalid-utf8',b'\xff',b'',0),
        ('empty',b'',b'',0),
        ('reversed',b'MUTANTS_FOUND 1\nMUTANT x',b'',0),
        ('reversed-invalid',b'MUTANTS_FOUND x\nMUTANT x',b'',0),
        ('missing-count',b'MUTANT found\n',b'',0),
        ('missing-value',b'MUTANT found\nMUTANTS_FOUND ',b'',0),
        ('non-number',b'MUTANT found\nMUTANTS_FOUND -1\n',b'',0),
        ('overflow',b'MUTANT found\nMUTANTS_FOUND 18446744073709551616',b'',0),
        ('zero',b'MUTANT hidden\nMUTANTS_FOUND 0',b'',0),
        ('max',b'MUTANT "\\\x00\t\r\nMUTANTS_FOUND 18446744073709551615\n',b'',0),
        ('crlf',b'MUTANT first\r\nMUTANTS_FOUND 1\r\n',b'',0),
    ]
    env=dict(env,PATH=str(directory),K_MODEL_TEST=str(executable))
    failures=[]
    for label,out,err,code in inputs:
        if out is None:
            executable.unlink(missing_ok=True)
        else:
            executable.write_text(f'#!{sys.executable}\nimport sys\nsys.stdout.buffer.write({out!r})\nsys.stderr.buffer.write({err!r})\nsys.exit({code})\n')
            executable.chmod(0o755)
        a,b=[sp.run([work/k,'mutants'],cwd=folder,env=env,capture_output=True)
             for folder,k in [(stock,'stockcli'),(copy,'kcli')]]
        if label=='reversed':
            def panic(p):
                return p.returncode!=0 and not p.stdout and b'panicked at' in p.stderr
            if not (panic(a) and panic(b) and a.returncode==b.returncode and
                    a.stderr.splitlines()[2:3]==b.stderr.splitlines()[2:3]):
                failures.append([label,[(p.returncode,p.stderr[:300].decode()) for p in (a,b)]])
        elif (a.returncode,a.stdout)!=(b.returncode,b.stdout) or not a.stdout:
            failures.append([label,[(p.returncode,p.stdout[:500].decode()) for p in (a,b)]])
    return [x[0] for x in inputs],failures
