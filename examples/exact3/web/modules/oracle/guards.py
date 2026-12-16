"""Trace successful native calls and refuse one binding at a time in the actual test executable."""
from pathlib import Path
import os, re, subprocess

def instrument(work):
    raw=(work/'webmodules.rs').read_text()
    def change(m):
        name=m[1]
        code=m[0].replace('{\n','{\n    if std::env::var("MODULES_SKIP").as_deref()==Ok("'+name+'") { return Err(LaserError::Fail(424242)) }\n',1)
        assert 'LaserError::from_status(st)?;' in code
        return code.replace('LaserError::from_status(st)?;', 'LaserError::from_status(st)?;\n    crate::observed("abi/'+name+'");')
    path=work/'guarded.rs'
    code,n=re.subn(r'(?ms)^pub fn (web_\w+)\([^\n]+\{\n.*?^}',change,raw)
    assert n and n==raw.count('pub fn web_')
    path.write_text(code)
    return path

def guard(work, text, env, trace):
    calls={}
    with trace.open() as entries:
        for row in entries:
            thread,_,entry=row.rstrip('\n').partition('\t')
            if entry.startswith('abi/'): calls.setdefault(entry[4:],set()).add(thread)
    assert calls
    failures={}
    rejected={}
    log=work/'skip.log'
    with log.open('w') as output:
        for block in re.split(r'(?m)(?=^ +Running )',text):
            m=re.match(r' +Running [^\n]+ \(([^\n]+)\)',block)
            if not m or not Path(m[1]).is_file(): continue
            passed=set(re.findall(r'(?m)^test (.+) \.\.\. ok$',block))
            for name,threads in sorted(calls.items()):
                if name in rejected: continue
                for thread in sorted(threads&passed):
                    cmd=[m[1],'--exact',thread]
                    clean=dict(env,MODULES_TRACE=str(work/'skip.tsv'))
                    print(name,thread,file=output,flush=True)
                    ok=subprocess.run(cmd,env=clean,cwd=work/'linked/web',stdout=output,stderr=output)
                    if ok.returncode: continue
                    probe=subprocess.run(cmd,env=dict(clean,MODULES_SKIP=name),cwd=work/'linked/web',stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
                    print(probe.stdout,file=output,flush=True)
                    if probe.returncode and '424242' in probe.stdout:
                        rejected[name]=thread
                        break
                    failures[name]=thread
                    break
    return dict(refused=rejected,survived=failures,unpaired=sorted(calls.keys()-rejected.keys()-failures.keys()))

def message_probe(run, work, libs):
    """The crate tests need not reach the message compiler. Check that adapter independently."""
    import json
    env=dict(os.environ,BINDINGS=str(instrument(work)),ADAPTER=str(Path('oracle/adapter/lib.rs').resolve()),
             SEND=str(Path('oracle/adapter/message.rs').resolve()))
    exe=work/'send-replay'
    run('rustc','--edition=2021','-O','oracle/adapter_replay.rs',*libs,'-L',work,'-lstatic=webmodules','-o',exe,env=env)
    count=int(run(exe,env=env))
    expected=sum(json.loads(line)['op']=='send' for line in Path('oracle/vectors.jsonl').read_text().splitlines())
    assert count and count==expected
    refused=[]
    for name in ['web_world_send','web_world_declarations']:
        reply=subprocess.run([exe],env=dict(env,MODULES_SKIP=name),capture_output=True,text=True)
        assert reply.returncode and '424242' in reply.stderr, (name,reply.stderr)
        refused.append(name)
    report=dict(cases=count,refused=refused)
    print('message adapter',report,flush=True)
    Path('oracle/skip-message.json').write_text(json.dumps(report,indent=2)+'\n')
