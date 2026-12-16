"""Trace successful native calls and refuse one binding at a time in the actual test executable."""
from pathlib import Path
import os, re, subprocess, json
from answers import double, HELPER

def instrument(work):
    raw=(work/'webmodules.rs').read_text()
    def change(m):
        name=m[1]
        code=m[0].replace('{\n','{\n    if std::env::var("MODULES_SKIP").as_deref()==Ok("'+name+'") { return Err(LaserError::Fail(424242)) }\n',1)
        assert 'LaserError::from_status(st)?;' in code
        return double(name,code).replace('LaserError::from_status(st)?;', 'LaserError::from_status(st)?;\n    crate::observed("abi/'+name+'");')
    path=work/'guarded.rs'
    code,n=re.subn(r'(?ms)^pub fn (web_\w+)\([^\n]+\{\n.*?^}',change,raw)
    assert n and n==raw.count('pub fn web_')
    path.write_text(code+HELPER)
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
    bypassed={}
    sources=[*Path('oracle/adapter').glob('*.rs'),Path('oracle/integration.py')]
    expected=set(re.findall(r'\bk::(web_\w+)', '\n'.join(p.read_text() for p in sources)))
    assert expected==set(Path('oracle/adapter-entries.txt').read_text().splitlines())
    generated=set(json.loads((work/'generated-guards.json').read_text()))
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
                    events=work/'skip.tsv'
                    events.write_text('')
                    clean=dict(env,MODULES_TRACE=str(events),MODULES_ANSWER=name,MODULES_BYTES=str(work/'answers.bin'))
                    print(name,thread,file=output,flush=True)
                    ok=subprocess.run(cmd,env=clean,cwd=work/'linked/web',stdout=output,stderr=output)
                    if ok.returncode or '\tabi/'+name+'\n' not in events.read_text(): continue
                    # Reuse the exact successful return and edited buffers with
                    # no K call. The trace gate must fail even for a correct answer.
                    events.write_text('')
                    same=subprocess.run(cmd,env=dict(clean,MODULES_REPLAY='1'),cwd=work/'linked/web',stdout=output,stderr=output)
                    logtext=events.read_text()
                    if '\tanswer/'+name+'\n' not in logtext or '\tabi/'+name+'\n' in logtext: continue
                    bypassed[name]=dict(test=thread,fixture_exit=same.returncode)
                    clean.pop('MODULES_ANSWER')
                    probe=subprocess.run(cmd,env=dict(clean,MODULES_SKIP=name),cwd=work/'linked/web',stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
                    print(probe.stdout,file=output,flush=True)
                    if probe.returncode and '424242' in probe.stdout:
                        rejected[name]=thread
                        break
                    failures[name]=thread
                    break
    missing=expected-rejected.keys()-generated
    # The local provider runs the pinned esbuild before any of these entries.
    # Without those tools the crate's local tests fail the same way in the stock
    # and linked runs, and no test can reach them. Name them, never pass them.
    environment=sorted(missing&TOOLS) if 'missing bin/esbuild under' in text else []
    return dict(entries=len(expected),observed=len(calls),refused=rejected,answer_only=bypassed,
                generated=sorted(generated),survived=failures,
                unpaired=sorted(calls.keys()-rejected.keys()-failures.keys()),
                environment=environment,unaccounted=sorted(missing-set(environment)))

TOOLS={'web_modules_graph','web_modules_local_exports','web_modules_local_handler',
       'web_modules_local_resource_row','web_modules_local_schema'}

def message_probe(run, work, libs):
    """The crate tests need not reach the message compiler. Check that adapter independently."""
    import json
    env=dict(os.environ,BINDINGS=str(instrument(work)),ADAPTER=str(Path('oracle/adapter/lib.rs').resolve()),
             SEND=str(Path('oracle/adapter/message.rs').resolve()))
    exe=work/'send-replay'
    run('rustc','--edition=2021','-O','oracle/adapter_replay.rs',*libs,'-L',work,'-lstatic=webmodules','-o',exe,env=env)
    count=int(run(exe,env=env))
    expected=sum(json.loads(line)['op']=='send' for line in Path('oracle/vectors.jsonl').read_text().rstrip('\n').split('\n'))
    assert count and count==expected
    refused=[]
    for name in ['web_world_send','web_world_declarations']:
        reply=subprocess.run([exe],env=dict(env,MODULES_SKIP=name),capture_output=True,text=True)
        assert reply.returncode and '424242' in reply.stderr, (name,reply.stderr)
        refused.append(name)
    report=dict(cases=count,refused=refused)
    print('message adapter',report,flush=True)
    Path('oracle/skip-message.json').write_text(json.dumps(report,indent=2)+'\n')

def publication_probe(run,work,libs,count=1_000_000):
    """Use ordinary bindings for generated comparisons, then disable or replace one root."""
    import json
    roots=['web_modules_publish','web_world_files','web_modules_local_files',
           'web_world_bundle_files','web_preview_files']
    def build(name,bindings):
        exe=work/name
        run('rustc','--edition=2021','-O','oracle/publication_probe.rs',*libs,
            '-L',work,'-lstatic=webmodules','-o',exe,env=dict(os.environ,BINDINGS=str(bindings)))
        return exe
    exe=build('publication-cases',work/'webmodules.rs')
    assert int(run(exe,str(count)))==count
    raw=instrument(work).read_text()
    for name in roots:
        prefix='if std::env::var("MODULES_SKIP").as_deref()==Ok("'+name+'")'
        assert raw.count(prefix)==1
        raw=raw.replace(prefix,prefix.replace('MODULES_SKIP','MODULES_REPLACE')+' { return Ok(0) }\n    '+prefix)
    path=work/'publication-faults.rs'
    path.write_text(raw)
    exe=build('publication-controls',path)
    assert int(run(exe,'16'))==16
    refused={}
    for variable in ['MODULES_SKIP','MODULES_REPLACE']:
        refused[variable]=[]
        for name in roots:
            reply=subprocess.run([exe,'16'],env=dict(os.environ,**{variable:name}),capture_output=True,text=True)
            indicator='424242' if variable=='MODULES_SKIP' else 'assertion'
            assert reply.returncode and indicator in reply.stderr, (name,reply.stderr)
            refused[variable].append(name)
    report=dict(compiler_pin=os.environ['K_PIN'],rust_pin=os.environ['EXACT3_PIN'],
                seed=1241,cases_per_root=count,refused=refused)
    print('publication',report,flush=True)
    if count==1_000_000:
        Path('oracle/publication-results.json').write_text(json.dumps(report,indent=2)+'\n')
    return [dict(entry=name,cases=count,different=0,seed=1241) for name in roots]
