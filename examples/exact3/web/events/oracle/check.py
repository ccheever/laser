from peers import shared,assemble,tested
import hashlib, os, sys, json, shutil, platform, subprocess, shlex, re
from pathlib import Path as P

env = os.environ
work = P(env['TMPDIR'])
laser = env['LASER']
report = dict(host=platform.platform(), rust_pin=env['EXACT3_PIN'], compiler_pin=env['K_PIN'],
              rung1={}, rung2={}, rung3={}, commands=[])
mode = sys.argv[1] if len(sys.argv)>1 else 'check'
if mode in ('proof','bench','page'):
    work=work/(mode+"-work")
    work.mkdir(exist_ok=True)
if mode not in ('prepare','test','proof','bench','page','rung2','rung2-report','harvest','check','quick','linked','integration','report','mutations','differential','controls','census','direct','repro'):
    sys.exit('unknown check '+mode)

def fingerprint():
    from census import provider_files
    files=sorted([*provider_files(),*(P(os.path.relpath(p)) for p in shared(P.cwd())),*P('repro').glob('*.lsrk'),
                  *[P('../regions',name+'.lsrk') for name in ('eligibility','name_guards','graph','bytes')],
                  *[P('../windows',name+'.lsrk') for name in ('bytes','reach','reach_runtime')],
                  P('../oracle/tempdir.cjs'),*P('.').glob('*.lsrk'),*P('vendor').rglob('*.lsrk'),P('../types.lsrk'),
                  *P('oracle/adapter').glob('*.rs'),P('oracle/vectors.jsonl'),P('check.sh'),
                  *[p for p in P('oracle').iterdir() if p.suffix in {'.py','.lsrk','.rs','.sh','.mjs'}]])
    digest=hashlib.sha256()
    for p in files:
        digest.update(str(p).encode()+b'\0'+hashlib.sha256(p.read_bytes()).digest())
    return digest.hexdigest()
report['source_sha256']=fingerprint()

def clean(s):
    for key in ('LASER','RUST_TREE','TMPDIR','CARGO_TARGET_DIR','LANE_ROOT','HOME'):
        if key in env:
            s = s.replace(env[key], '$'+key)
    return s

def run(*args, cwd=None, fail=False):
    cmd = clean(shlex.join(list(map(str,args))))
    report['commands'].append(cmd)
    print(cmd,flush=True)
    p = subprocess.run(args,cwd=cwd,text=True,stdout=subprocess.PIPE,stderr=subprocess.PIPE)
    if bool(p.returncode)!=fail:
        if len(args)>1 and args[0]==laser and args[1]=='test' and p.stdout:
            try:
                bad=json.loads(p.stdout)
                print(clean(str(bad.get('failures',[])[:4]))[:2000],flush=True)
            except ValueError:pass
        raise RuntimeError(clean((p.stdout+p.stderr)[-4000:]))
    return p.stdout+p.stderr if fail else p.stdout

def harvest():
    root = P(env['RUST_TREE'])
    tree = work/'reference'
    if not tree.exists():
        shutil.copytree(root,tree,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
    src = tree/'web/src'
    library = (root/'web/src/lib.rs').read_text()+'\n#[cfg(test)] mod event_oracle;\n'
    for name,extra in [('lib.rs',library),('events.rs',(root/'web/src/events.rs').read_text()+'\n'+P('oracle/event_vectors.rs').read_text())]:
        if (src/name).read_text()!=extra: (src/name).write_text(extra)
    for name,extra in [('commands','command_vectors'),('press_rows','press_vectors'),('regions',None),('event_oracle','policy_vectors')]:
        code=(P('oracle/harvest.rs') if name=='event_oracle' else root/('web/src/'+name+'.rs')).read_text()
        code+='\n'+(P('oracle/'+extra+'.rs').read_text() if extra else '#[cfg(test)] pub(crate) use press::press_vectors;\n')
        if name=='event_oracle':code+='\n'+P('oracle/adapter/value.rs').read_text()
        path=src/(name+'.rs')
        if not path.exists() or path.read_text()!=code: path.write_text(code)
    with (work/'actual.jsonl').open('wb') as out:
        for config in ('normal','audit'):
            path=work/(config+'.jsonl')
            path.unlink(missing_ok=True)
            opts=['EXACT_CONTROL_AUDIT=1'] if config=='audit' else []
            output=run('env','EVENT_VECTORS='+str(path),*opts,'cargo','test','--offline','--locked',
                       '-p','exact-static-web','--lib','--','--exact','event_oracle::harvest_web_events',cwd=tree)
            rows=path.read_bytes()
            assert '1 passed' in output and rows
            out.write(rows)

def literal(s):
    return 'b"'+''.join(chr(c) if 32<=c<127 and c not in (34,92) else f'\\x{c:02x}' for c in s.encode())+'"'

def cases(rows):
    tests = P('oracle/replay.lsrk').read_text()
    declarations={}
    for fn,params in re.findall(r'pub fn web_(\w+)\((.*?)\) ->',stage()):
        declarations[fn]=[a.strip().split(":")[0].split()[-1] for a in params.split(",") if a]
    for i,row in enumerate(rows):
        op=row[0]
        tests+=f'\npub fn test_web_events_{i}() -> bool:\n\tfacets fuel\n'
        if op=='lower':
            _,kind,window,flags,text=row
            tests+=f'\treturn web_events_expect_lower(kind: {kind}, window: {window}, flags: {flags}, text: {literal(text)})\n'
            continue
        _,args,expected=row[:3]
        fn=op if op in declarations else 'events_'+op
        labels=declarations[fn]
        actual=[]
        for name,value in zip(labels,args):
            if isinstance(value,dict):
                words=value['words']
                tests+=f'\tvar {name}: FixedArray[u32, {max(1,len(words))}]=fixed_new()\n'
                for j,x in enumerate(words):tests+=f'\t{name}[{j}]={x}\n'
                val=f'{name}.as_slice().take({len(words)})'
            elif isinstance(value,list): val='b"'+''.join(f'\\x{x:02x}' for x in value)+'"'
            elif isinstance(value,str): val=literal(value)
            else: val=str(value)
            actual.append(name+': '+val)
        if op=='patch':
            size=max(len(args[-1].encode()),len(expected.encode()))+256
            for buf in ('scratch','value'):
                tests+=f'\tvar {buf}: FixedArray[u8, {size}]=fixed_new()\n'
                actual.append(f'edit {buf}: {buf}.as_mut_slice()')
        if op=='chords':
            tests+=f'\tvar scratch: FixedArray[u8, {len(args[0].encode())}]=fixed_new()\n'
            tests+=f'\tvar ends: FixedArray[u32, {len(args[1]["words"])//5}]=fixed_new()\n'
            actual+=['edit scratch: scratch.as_mut_slice()','edit ends: ends.as_mut_slice()']
        if op=='policy':
            tests+='\tvar state: FixedArray[u32, 8]=fixed_new()\n'
            actual.append('edit state: state.as_mut_slice()')
        if op=='press_map':
            size=5*(len(row[3])-2)
            tests+=f'\tvar scratch: FixedArray[u32, {max(1,size)}]=fixed_new()\n'
            actual.append(f'edit scratch: scratch.as_mut_slice().take_mut({size})')
        if op in ('press_rows','press_map'):
            tests+=f'\tvar sources: FixedArray[u32, {len(row[3])}]=fixed_new()\n'
            actual.append('edit sources: sources.as_mut_slice()')
        call='web_'+fn+'('+', '.join(actual)
        if len(actual)==len(labels):
            tests+='\treturn '+call+')=='+str(expected).lower()+'\n'
        else:
            assert len(actual)+1==len(labels) and labels[-1]=='dst', (fn,labels)
            n=len(expected.encode()) if isinstance(expected,str) else 0
            tests+=f'\tvar dst: FixedArray[u8, {size if op=="patch" else max(n,1)}]=fixed_new()\n'
            call+=(', ' if actual else '')+'edit dst: dst.as_mut_slice()'
            if n:
                tests+=f'\tif {call}.take_mut({n-1}))!=-1: return false\n'
            tests+=f'\tlet n={call})\n'
            if op in ('press_rows','press_map'):
                for j,x in enumerate(row[3]): tests+=f'\tif sources[{j}]!={x}: return false\n'
            if n: tests+=f'\treturn n=={n} and dst.as_slice().eq_at(0,{literal(expected)})\n'
            else: tests+='\treturn n=='+str(expected or 0)+'\n'
    return tests

def stage():
    shutil.copyfile('../shared/plan_view.lsrk',work/'plan_view.lsrk')
    shutil.copyfile('../types.lsrk',work/'types.lsrk')
    shutil.copyfile("vendor/web_events_location.lsrk",work/"web_events_location.lsrk")
    for path in P('vendor/base').glob('*.lsrk'):
        shutil.copyfile(path,work/path.name)
    lines='\n'.join(p.read_text() for p in sorted(P('.').glob('*.lsrk'))).splitlines()
    return assemble(P.cwd(),'\n'.join(lines))

def checkpoint(name,keys,first,lean=False):
    # Preserve the input pins and the individual commands from the full
    # run so a later targeted replay can be checked against the same build.
    part=dict(report,rung1=report['rung1'] if lean else {},rung3={},
              rung2={key:report['rung2'][key] for key in keys},
              commands=report['commands'][:1]+report['commands'][first:])
    for key in ('controls','calls'):part.pop(key,None)
    P(name+'.json').write_text(json.dumps(part,indent=2)+'\n')

def check():
    report['rustc']=run('rustc','--version').strip()
    root=P(env['RUST_TREE']) if 'RUST_TREE' in env else None
    if mode=='repro':
        from repro import examples
        report['rung2']['provider_examples']=examples(work,stage(),run)
        return
    if mode=='direct':
        from direct import direct
        assert (work/'webevents.lsrk').read_text()==stage()
        from integrate import build_bindings
        build_bindings(work,run)
        report['rung2']['direct']=direct(root,work,run)
        return
    if mode in ('quick','integration','linked'):
        if mode=='linked': assert (work/'webevents.lsrk').read_text()==stage()
        from integrate import integration
        return integration(work,P(env['RUST_TREE']),run,report,clean,mode)
    vectors=P('oracle/vectors.jsonl')
    if mode=='controls':
        from integrate import compare_runs
        return compare_runs(work,root,report,clean)
    if mode in ('report','differential','rung2-report'):
        parts=['proof','harvest','census']
        if mode=='rung2-report':parts.append('direct')
        if mode=='report':parts=['integration']+parts+['direct','repro']
        for name in parts:
            part=json.loads(P(name+'.json').read_text())
            for key in ('host','rust_pin','compiler_pin','source_sha256','rustc'): assert part[key]==report[key],key
            assert 'error' not in part,(name,part.get('error'))
            report['commands']+=[cmd for cmd in part['commands'] if cmd not in report['commands']]
            for key in ('rung1','rung2','rung3'):report[key].update(part[key])
            for key in ('controls','calls'):
                if key in part:report[key]=part[key]
        run('python3','-B','oracle/sweep.py','--verify')
        if mode=='report':
            assert report['rung3'] and report['rung2']['direct']['rejected']
            assert report['rung2']['provider_examples']['trace']
        return conclude()
    if mode=='harvest':
        harvest()
        assert (work/'actual.jsonl').read_bytes()==vectors.read_bytes()
        report['rung2']['rust_reproduced']=True
        return
    if mode=='mutations':
        run('python3','-B','oracle/sweep.py')
        return conclude()
    if mode in ('proof','check','rung2'):
        run('rustc','--edition=2021','-O','oracle/debug_table.rs','-o',work/'debug_table')
        assert run(work/'debug_table').strip()==P('diagnostic.lsrk').read_text().splitlines()[0]
        report['rung1']['debug_table']='all Unicode scalars match rustc'
        refresh=run('python3','../../base/refresh.py','vendor/base')
        print(refresh,flush=True)
        report['rung1']['base']=clean(refresh.splitlines()[-1])
        loc=P('vendor/web_events_location.lsrk').read_bytes()
        for part in ('store','url'):
            orig=P('vendor/location/events_location_'+part+'.lsrk').read_bytes()
            assert orig in loc
    body=stage()
    if mode in ('check','census','rung2'):
        from census import consumer
        first=len(report['commands'])
        report['rung2']['census']=consumer(work,run,body)
        if mode in ('check','rung2'):checkpoint('census',['census'],first)
        if mode=='census':return
    if mode in ('bench','page'):
        from bench import bench
        src=work/'webevents.lsrk'
        src.write_text(body)
        run(laser,'build',src,'--lean','--release','--emit-abi',work,'--static-lib',work/'libwebevents.a')
        if mode=='page':
            from direct import direct
            env['BINDINGS']=str(work/'webevents.rs')
            run('rustc','--edition=2021','--crate-type=rlib','--crate-name','event_bindings','-O',
                'oracle/adapter/lib.rs','-L',work,'-lstatic=webevents','-o',work/'libevent_bindings.rlib')
            report['benchmark']=direct(root,work,run,measure=True)
            P('page-baseline.json').write_text(json.dumps(report,indent=2)+'\n')
            return
        return bench(work,P(env['RUST_TREE']),run)
    rows=list(map(json.loads,vectors.read_text().strip().split("\n")))
    tests=cases(rows)
    if mode=="prepare":
        P(env["EVENT_TESTS"]).write_text(tests)
        return
    src=work/'webevents.lsrk'
    replay=work/'replay.lsrk'
    src.write_text(body)
    replay.write_text(body+tests)
    from silent import audit
    report['rung1']['source_audit']=audit(body,body+tests)
    args=[laser,'test',replay,'--json','--native-timeout-ms','3600000','--pilot-fuel','200000000']
    result=tested(json.loads(run(*args)),replay)
    assert result['ok'] and result['passed']==tests.count('pub fn test_web_')
    report['rung2'].update(result,vectors=len(rows))
    print(result['passed'],'tests passed',flush=True)
    if mode=='test': return
    for target in ['native64','wasm32']:
        log=json.loads(run(laser,'verify',src,'--lean','--target='+target,'--json'))
        assert log['ok'] and log['lean_certify_ok']
        n=log['lean_approved_sites']
        report['rung1'][target]=dict(approved=n,residual=log['lean_total_sites']-n)
    run(laser,'build',src,'--lean','--release','--emit-abi',work,'--static-lib',work/'libwebevents.a')
    run(laser,'build',replay,'--lean','--release','--target=wasm32','-o',work/'replay.wasm')
    count=int(run('node','oracle/wasm.mjs',work/'replay.wasm'))
    assert count==result['passed']
    report['rung2']['wasm']=count
    replay.write_text(body+tests)
    from probes import probes
    report['rung2']['binding_bypasses_refused']=probes(work,run)
    if mode in ('check','rung2'):
        first=len(report['commands'])
        harvest()
        assert (work/'actual.jsonl').read_bytes()==vectors.read_bytes()
        report['rung2']['rust_reproduced']=True
        checkpoint('harvest',['rust_reproduced'],first)
    from generated import generated
    report['rung2']['generated']=generated(root,work,run)
    from reviewer import reviewed
    report['commands'].append('oracle/reviewer.py via oracle/mutate.py')
    report['rung2']['reviewer_mutations']=reviewed(work,tests)
    if mode in ('check','rung2'):
        checkpoint('proof',sorted(set(report['rung2'])-{'census','rust_reproduced'}),1,lean=True)
        from integrate import integration
        # Two independent mutation builds alongside the two-job Cargo run.
        # The mutation copy lives in its own directory.
        report['commands'].append('python3 -B oracle/sweep.py')
        audit=subprocess.Popen(['python3','-B','oracle/sweep.py'],stdout=(work/'audit.log').open('w'),stderr=subprocess.STDOUT)
        try:
            if mode=='check':
                integration(work,root,run,report,clean,mode,checkpoint)
            else:
                from integrate import build_bindings
                from direct import direct
                build_bindings(work,run)
                first=len(report['commands'])
                report['rung2']['direct']=direct(root,work,run)
                checkpoint('direct',['direct'],first)
        finally:
            if audit.wait():raise RuntimeError(clean((work/'audit.log').read_text()[-2000:]))
        conclude()

class IntegrationFailed(RuntimeError):
    pass

def conclude():
    from status import mutations,assigned_messages
    assigned_messages(report)
    summary=mutations()
    report['rung2']['mutations']=summary
    report['rung2']['audit']='oracle/sweep.py via oracle/audit.sh'
    assert all(row['refused'] and not row['unresolved'] for row in summary.values())
    if mode=='mutations':return
    assert report['rung2']['rust_reproduced']
    if mode=='differential':return
    r=report['rung2']
    from reviewer import FAULTS
    assert len(r['reviewer_mutations'])==len(FAULTS)
    from direct import verify_calls
    verify_calls(r['direct'])
    assert r['ok'] and r['passed']==r['wasm'] and r['generated'] and r['binding_bypasses_refused']
    assert r['census']['passed']==r['census']['wasm'] and r['census']['ok']
    assert all(report['rung1'][t]['approved'] for t in ('native64','wasm32'))
    assert report['source_sha256']==fingerprint(), 'inputs changed during check'
    report['gates']=dict(rung2='passed',rung3='not run')
    print('Rung 2 passed',flush=True)
    if mode in ('rung2','rung2-report'):return
    assert set(report['rung3'])=={'dependent','web','assigned','hourly','dialogs','press'}
    from status import compare_failures
    failed=compare_failures(report)
    report['gates']['rung3']=('failed' if failed else
                              'matches stock failures' if report.get('controls') else 'passed')
    if failed:raise IntegrationFailed('Integration failed '+str(failed))

try:
    check()
except IntegrationFailed as e:
    report['error']=str(e)
    print(e,file=sys.stderr)
    sys.exit(3)
except Exception as e:
    report['error']=clean(str(e) or repr(e))
    raise
finally:
    if mode in ('proof','harvest','report','check','differential','census','direct','repro','rung2','rung2-report'):
        out=mode if mode in ('proof','harvest','census','direct','repro') else 'evidence'
        if mode in ('rung2','rung2-report'):out='rung2'
        P(out+'.json').write_text(json.dumps(report,indent=2)+'\n')
