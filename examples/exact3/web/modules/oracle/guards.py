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
    for row in trace.read_text().splitlines():
        thread,_,entry=row.partition('\t')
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
