import hashlib, json, os, platform, re, shlex, shutil, subprocess, sys
from pathlib import Path

env = os.environ
work = Path(env['TMPDIR'])
laser = env['LASER']
mode = sys.argv[1] if len(sys.argv)>1 else 'check'
evidence = dict(host=platform.platform(),compiler_pin=env['K_PIN'],rust_pin=env['EXACT3_PIN'])
phase = evidence['rung1'] = dict(commands=[])
def clean(s):
    s=s.replace(str(Path.cwd()),'.')
    for k in ['TMPDIR','LASER','RUST_TREE','CARGO_TARGET_DIR','HOME']:
        if env.get(k):
            s = s.replace(env[k], '$'+k)
    return s

def run(*cmd, reject=False, log=None, **kw):
    label = clean(shlex.join([str(c) for c in cmd]))
    (phase if log is None else log)['commands'].append(label)
    p = subprocess.run(cmd, text=True, capture_output=True, **kw)
    if bool(p.returncode)!=reject:
        raise RuntimeError(label+'\n'+p.stdout[-1800:]+'\n'+p.stderr[-2000:])
    return p.stdout

def stage():
    base = Path('../../base/snapshot')
    version = max(p.name for p in base.iterdir() if p.is_dir() and p.name.isdigit())
    for p in sorted(Path('vendor/base').glob('*/*.lsrk')):
        assert p.read_bytes()==(base/version/p.name).read_bytes(),p
        print(p.name,'matches',version)
        shutil.copy(p,work/p.name)
    # Rename only the file, since both groups have a bytes.lsrk.
    phase['providers']={}
    for local,provider in [('web/routing_bytes','routing/bytes'),('web/sanitize','sanitize/sanitize'),
                           ('contract/shared','sanitize/vendor/contract/shared'),('contract/url','sanitize/vendor/contract/url')]:
        public=Path('..')/(provider+'.lsrk')
        copy=Path('vendor')/(local+'.lsrk')
        assert copy.read_bytes()==public.read_bytes(),(copy,public)
        phase['providers'][str(copy)]=dict(source=str(public),sha256=hashlib.sha256(copy.read_bytes()).hexdigest())
        print(copy,'matches',public)
    for p in Path("vendor").glob("*/*.lsrk"): shutil.copy(p,work/p.name)
    phase['snapshot']=version
    shutil.copy('../types.lsrk',work)
    body='\n'.join(p.read_text() for p in sorted(Path('.').glob('*.lsrk')))
    src = work/'history.lsrk'
    src.write_text(body)
    phase['source']=hashlib.sha256(body.encode()).hexdigest()
    for target,opts in [('native',['--static-lib',work/'libhistory.a','--emit-abi',work]),
                        ('wasm',['--target=wasm32','-o',work/'history.wasm'])]:
        if target=='native' and mode=='wasm-audit': continue
        r=json.loads(run(laser,'build',src,'--release','--lean',*opts,'--json'))
        assert r['ok']
        phase[target]=dict(approved=r['lean_approved'],residual=r['lean_total']-r['lean_approved'])
    return body

def rust():
    root = Path(env['RUST_TREE'])
    evidence['rustc']=run('rustc','--version').strip()
    assert evidence['rustc'].split()[1] in (root/'rust-toolchain.toml').read_text()
    src=(root/'web/src/web_persist.rs').read_text()
    ref=work/'reference.rs'
    ref.write_text(src[src.index('pub(crate) fn wrap_init'):src.index('/// Compact')])
    env.update(REFERENCE=str(ref),BINDINGS=str(work/'history.rs'))
    if mode in ('check','generated','differential'):
        from control import generated,control,shapes
        phase['generated']=generated(work,run)
        run('rustc','--edition=2021','-O','oracle/wide.rs','-L',work,'-lstatic=history','-o',work/'wide',
            env=dict(env,TOKEN=str(work/'token.rs'),WIRE=str(work/'wire.rs'),EVENT=str(work/'event.rs')))
        phase['wide']=json.loads(run(work/'wide'))
        assert phase['wide']['bytes']>=1<<32
        print(phase['wide'],flush=True)
        run('rustc','--edition=2021','-O','oracle/unicode.rs','-o',work/'unicode')
        table=run(work/'unicode')
        assert table in Path('settings_shape.lsrk').read_text()
        phase['debug_table']=hashlib.sha256(table.encode()).hexdigest()
        phase['bypass']=control(work,run,(work/'history.lsrk').read_text())
    if mode=='bench':
        run('rustc','--edition=2021','-O','oracle/bench.rs','-L',work,'-lstatic=history','-o',work/'bench')
        rows=[]
        for i in range(7):
            pair={}
            for arm in (['rust','k'] if i%2==0 else ['k','rust']):
                cmd=['/usr/bin/time','-l' if sys.platform=='darwin' else '-v',work/'bench',arm]
                p=subprocess.run(cmd,capture_output=True,text=True,check=True)
                rss=re.search(r'(\d+)\s+maximum resident set size',p.stderr) if sys.platform=='darwin' else re.search(r'Maximum resident set size .*: (\d+)',p.stderr)
                pair[arm]=[int(p.stdout),int(rss[1])*(1 if sys.platform=='darwin' else 1024)]
            rows.append(pair)
        print(json.dumps(dict(workload='first acceptance x 10000',units=['ns','peak RSS bytes'],pairs=rows),indent=2))
        return
    from control import boundaries
    env['BOUNDARIES']=boundaries(work,root)
    run('rustc','--edition=2021','-O','oracle/harvest.rs','-o',work/'harvest')
    # The same Rust with overflow-checks on: panics are results (R12).
    run('rustc','--edition=2021','-O','-C','overflow-checks=on','oracle/harvest.rs','-o',work/'harvest-checked')
    checked=run(work/'harvest-checked',env=dict(env,HISTORY_CHECKED='1'))
    panics=[l.split('\t')[4] for l in checked.splitlines() if l.split('\t')[3]=='-5']
    assert panics and set(panics)=={'attempt to add with overflow'},checked
    path=Path('oracle/checked.tsv')
    if mode in ('harvest','capture'): path.write_text(checked)
    assert checked==path.read_text(),'Rust drift (overflow-checks)'
    from tree import collect,generated_plans
    generate=mode in ('check','generated','differential')
    result=run(work/'harvest')+collect(run,generate)
    path=Path('oracle/vectors.tsv')
    if mode in ('harvest','capture'): path.write_text(result)
    assert result==path.read_text(),'Rust drift'
    if generate:
        phase['plan_cases']=generated_plans(run)
        phase['settings_shape']=shapes(work,run)

def literal(s):
    return 'b"'+''.join(chr(x) if 32<=x<127 and x not in (34,92) else f'\\x{x:02x}' for x in bytes.fromhex(s))+'"'

def streams(lines):
    # Every Rust answer a part-wise writer reproduces, streamed through
    # web_history_part in parts of 32, 33 and 47 bytes.
    code=''
    for i,line in enumerate(lines):
        name,m,data,want=line.split('\t')
        words=[int(x) for x in m.split(',')] if m else []
        if name=='route_instances' and len(words)==6 and words[3]>0 and words[1]>4:
            # code_replace through web_script_part at the smallest parts.
            for k,part in enumerate((4,5,9)):
                code+=f'\npub fn test_web_script_part_{20000+3*i+k}() -> bool:\n'
                code+=f'\tvar a: FixedArray[u32,6]=fixed_new()\n'
                for j,x in enumerate(words): code+=f'\ta[{j}]={x}\n'
                code+=f'\treturn web_test_code_stream(m: a.as_slice(), data: {literal(data)}, want: {literal(want)}, part: {part})\n'
            continue
        if name=='persist_commit': op=[0]+words
        elif name=='persist_init': op=[1]+words
        elif name=='fragment_href': op=[2]
        elif name=='tab_emit' and words[-1:]==[1]: op=[3]+words
        else: continue
        if len(data)//2<=32 or len(op)>12: continue
        for k,part in enumerate((32,33,47)):
            code+=f'\npub fn test_web_history_part_{20000+3*i+k}() -> bool:\n'
            code+=f'\tvar a: FixedArray[u32,{len(op)}]=fixed_new()\n'
            for j,x in enumerate(op): code+=f'\ta[{j}]={x}\n'
            code+=f'\treturn web_test_part_stream(m: a.as_slice(), data: {literal(data)}, want: {literal(want)}, part: {part})\n'
    return code

def edge_tests():
    # Guard edges of the ABI (oracle/edges.py). Refusals are exact codes;
    # answered rows only must not be refused at a 4096-byte destination.
    code=''
    path=Path('oracle/edges.tsv')
    if not path.exists(): return code
    for i,line in enumerate(path.read_text().splitlines()):
        name,m,data,want=line.split('\t')
        words=m.split(',') if m else []
        code+=f'\npub fn test_web_{name}_{30000+i}() -> bool:\n'
        code+=f'\tvar a: FixedArray[u32,{max(len(words),1)}]=fixed_new()\n'
        for j,x in enumerate(words): code+=f'\ta[{j}]={x}\n'
        code+='\tvar d: Arena[u8]=arena_new(0)\n\tfor i in 0..<4096:\n\t\tif not d.push(0): return false\n\tlet v=a.as_slice()\n'
        code+=f'\tlet r=web_{name}(m: v.take({len(words)}), data: {literal(data)}, edit dst: d.as_mut_slice())\n'
        code+=f'\treturn r=={want}\n' if want!='ok' else '\treturn r>=0\n'
    return code

def tests():
    code=Path('oracle/extra.lsrk').read_text()
    lines=Path('oracle/vectors.tsv').read_text().splitlines()
    refusals=Path('oracle/refusals.tsv').read_text().splitlines()
    # oracle/checked.tsv: answers of Rust built with overflow-checks, a
    # panic recorded as -5 with its message.
    checked=Path('oracle/checked.tsv').read_text().splitlines()
    lines=lines+[l for l in checked if not l.split('\t')[3].startswith('-')]
    refusals=refusals+['\t'.join(l.split('\t')[:4]) for l in checked if l.split('\t')[3].startswith('-')]
    for i,line in enumerate(lines+refusals):
        name,m,data,want=line.split('\t')
        words=m.split(',') if m else []
        count=len(want)//2
        code+=f'\npub fn test_web_{name}_{i}() -> bool:\n'
        code+=f'\tvar a: FixedArray[u32,{max(len(words),1)}]=fixed_new()\n'
        for j,x in enumerate(words): code+=f'\ta[{j}]={x}\n'
        code+=f'\tvar d: FixedArray[u8,{max(count,1)}]=fixed_new()\n\tlet v=a.as_slice()\n'
        call=f'web_{name}(m: v.take({len(words)}), data: {literal(data)}, edit dst: '
        if i>=len(lines):
            assert int(want)<-1
            code+=f'\treturn {call}d.as_mut_slice())=={int(want)}\n'
            continue
        # Every short destination is refused with -1, at the edges of the
        # header words and of the answer, so no capacity guard goes untested.
        caps=sorted({c for c in (0,1,2,3,4,7,8,9,count//4,count//2,count-2,count-1) if 0<=c<count})
        if 0<count<=600:
            # Short answers: every destination length below the answer.
            code+=f'\tfor c in 0..<{count}:\n\t\tlet buf=d.as_mut_slice()\n\t\tif {call}buf.take_mut(c))!=-1: return false\n'
        elif caps:
            code+=f'\tvar caps: FixedArray[u32,{len(caps)}]=fixed_new()\n'
            for j,c in enumerate(caps): code+=f'\tcaps[{j}]={c}\n'
            code+=f'\tfor k in 0..<{len(caps)}:\n\t\tlet buf=d.as_mut_slice()\n\t\tif {call}buf.take_mut(caps[k]))!=-1: return false\n'
        code+=f'\tif {call}d.as_mut_slice())!={count}: return false\n'
        code+=f'\tlet got=d.as_slice()\n\treturn got.eq_at(0,{literal(want)})\n'
    code+=streams(lines)
    code+=edge_tests()
    from plan_model import cases as plan_cases
    for i,(m,want) in enumerate(plan_cases()):
        code+=f'\npub fn test_web_instance_plan_{40000+i}() -> bool:\n\tvar a: FixedArray[u32,{len(m)}]=fixed_new()\n'
        for j,x in enumerate(m): code+=f'\ta[{j}]={x}\n'
        code+=f'\tvar d: FixedArray[u8,{len(want)}]=fixed_new()\n'
        code+=f'\tif web_instance_plan(m: a.as_slice(), data: b"", edit dst: d.as_mut_slice())!={len(want)}: return false\n'
        code+=f'\tlet got=d.as_slice()\n\treturn got.eq_at(0,{literal(want.hex())})\n'
    phase.update(vectors=len(lines),abi_refusals=len(refusals),refusal_digest=hashlib.sha256('\n'.join(refusals).encode()).hexdigest(),digest=hashlib.sha256('\n'.join(lines).encode()).hexdigest())
    return code

def replay(body):
    code=tests()
    path=work/'replay.lsrk'
    path.write_text(body+'\n'+code)
    r=json.loads(run(laser,'test',path,'--pilot-fuel','200000000','--json'))
    assert r['ok'] and r['passed']==code.count('pub fn test_') and r['arms']==['native-o3','native-asan-ubsan','pilot']
    phase.update(passed=r['passed'],arms=r['arms'])
    print(r,flush=True)
    phase['wasm']=int(run('node','oracle/wasm.mjs',work/'history.wasm'))
    assert phase['wasm']==phase['vectors']+phase['abi_refusals']
    if mode in ('replay','capture'): return
    mutations(body,code)

def join():
    sys.path.insert(0,str(Path('../oracle').resolve()))
    import join as combined
    cwd=Path.cwd()
    log={}
    try:
        os.chdir('..')
        combined.build(['embed','sanitize','history'],work,log)
    finally:
        os.chdir(cwd)
    Path('join.json').write_text(json.dumps(log,indent=2)+'\n')
    return log

def sweeps():
    # An exhaustive sweep is not rerun by the check: its recorded inputs
    # hash is compared with the current one (oracle/sweep.py).
    from audit import fingerprint
    out={}
    for table in sorted(Path('.').glob('sweep-*.json')):
        for name,row in json.loads(table.read_text()).items():
            rows=[l for l in Path(table.stem+'.tsv').read_text().splitlines()[1:] if l.startswith(name+'.lsrk\t')]
            results={r:sum(1 for l in rows if l.split('\t')[4]==r) for r in ('refused','equivalent','timeout','SURVIVED','pending')}
            out[table.stem+'/'+name]=dict(pin=row['pin'],current=row['inputs']==fingerprint(name),complete=row['complete'],**results)
    return out

def mutations(body,code):
    if mode!='wasm-audit' and './check.sh seeds' not in phase['commands']: phase['commands'].append('./check.sh seeds')
    phase['refused']=[]
    from faults import mutate
    for fault in mutate(body,code,work):
        phase['refused'].append(fault)


if __name__=='__main__' and mode=='edges':
    # Regenerate the ABI edge table from the committed K (wasm32 build).
    from edges import generate
    stage()
    body='\n'.join(p.read_text() for p in sorted(Path('.').glob('*.lsrk')))
    Path('oracle/edges.tsv').write_text('')
    Path('oracle/edges.tsv').write_text(generate(work,laser,body,tests(),Path('oracle/vectors.tsv').read_text().splitlines()))
    sys.exit(0)

if __name__=='__main__' and mode=='join':
    join()
    sys.exit(0)

if __name__=='__main__' and mode=='seeds':
    # This continuation may reuse only a matching completed replay.
    path=Path('evidence.json')
    saved=json.loads(path.read_text())
    assert saved['compiler_pin']==env['K_PIN'] and saved['rust_pin']==env['EXACT3_PIN']
    source='\n'.join(p.read_text() for p in sorted(Path('.').glob('*.lsrk')))
    assert saved['rung1']['source']==hashlib.sha256(source.encode()).hexdigest()
    code=tests()
    assert all(phase[k]==saved['rung2'][k] for k in ('digest','refusal_digest'))
    phase=saved['rung2']
    assert phase['passed']==code.count('pub fn test_') and phase['wasm']==phase['vectors']+phase['abi_refusals']
    mutations(source,code)
    path.write_text(json.dumps(saved,indent=2)+'\n')
    sys.exit(0)

def whole(source):
    # Separate scratch source trees and Cargo targets for the two full
    # integrations. Keep all results, even when the unmodified suite fails.
    from concurrent.futures import ThreadPoolExecutor
    from functools import partial
    from audit import audit,report
    from stock import stock
    from adapter.link import integrate
    from compare import difference
    linked=evidence['rung3']=dict(commands=[])
    failed={}
    def save():
        Path('evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
    def attempt(key,action):
        try:
            return action()
        except Exception as e:
            failed[key]=clean(str(e))
            print(key,failed[key][-1200:],flush=True)
        finally:
            save()
    def sample():
        audit([])
        return report()
    def compare():
        # The stock suites fail here too (stock.json). The gate is the
        # failure set: the linked suites must fail exactly the tests the
        # stock control fails, by name. Different text of a test failing in
        # both is recorded, not gated.
        reference=json.loads(Path('stock.json').read_text())
        assert reference['pin']==evidence['rust_pin']
        assert reference['rustc']==linked['rustc']
        result=difference(reference,linked)
        # Noise control: a test failing on one side only is rerun alone in
        # alternating pairs (compare.rerun). It is noise only when the side
        # that passed in the suite fails it at the same place and the side
        # that failed passes it. Any other difference fails the gate.
        from compare import rerun
        unexplained=[]
        for name,row in result.items():
            control,trial=row['stock'],row['linked']
            assert control[0]+control[1]==trial[0]+trial[1] and control[2]==trial[2],(name,control,trial)
            row['reruns']={}
            for test,failing in [(t,'linked') for t in row['linked_only']]+[(t,'stock') for t in row['stock_only']]:
                r=rerun(work,name,test,failing)
                row['reruns'][test]=r
                print('rerun',name,test,r['failed'],'noise' if r['noise'] else 'difference',flush=True)
                if not r['noise']: unexplained.append((name,test))
        assert not unexplained,unexplained
        return result
    with ThreadPoolExecutor(max_workers=2) as pool:
        sampling=pool.submit(sample)
        control=pool.submit(stock)
        attempt('reference',rust)
        trial=pool.submit(integrate,work,Path(env['RUST_TREE']),partial(run,log=linked),linked,clean)
        def combined():
            run(sys.executable,'-B','oracle/check.py','join')
            return json.loads(Path('join.json').read_text())
        evidence['joined']=attempt('join',combined)
        attempt('replay',lambda:replay(source))
        phase['kmutate']=attempt('audit',sampling.result)
        phase['sweeps']=attempt('sweeps',sweeps)
        attempt('control',control.result)
        evidence['control']='stock.json'
        attempt('linked',trial.result)
        if 'exact-web-routes-check' in linked:
            evidence['comparison']=attempt('comparison',compare)
        if len(linked.get('routed',[]))==2:
            from routed import compare_publications
            evidence['routed_control']=attempt('routed_control',lambda:compare_publications(work,run))
    if failed:
        evidence['failed_stages']=failed
        raise RuntimeError('failed stages: '+', '.join(failed))

if __name__=='__main__':
    try:
        source=stage()
        phase=evidence['rung2']=dict(commands=[])
        if mode=='wasm-audit':
            from faults import wasm_test
            from audit import audit,report
            phase=evidence['wasm_audit']=evidence.pop('rung2')
            code=tests()
            phase['wasm']=int(run('node','oracle/wasm.mjs',work/'history.wasm'))
            assert phase['wasm']==phase['vectors']+phase['abi_refusals']
            phase['commands'].append('./check.sh wasm-audit')
            r=wasm_test(source+'\n'+code,work/'wasm_cases.lsrk')
            assert r['ok'] and r['passed']==code.count('pub fn test_web_'),r
            phase['passed']=r['passed']
            print(r,flush=True)
            mutations(source,code)
            audit([])
            phase['kmutate']=report()
            phase['sweeps']=sweeps()
        elif mode=='check': whole(source)
        elif mode=='differential':
            from audit import audit,report
            from concurrent.futures import ThreadPoolExecutor
            with ThreadPoolExecutor(max_workers=1) as pool:
                sampling=pool.submit(audit,[])
                rust()
                replay(source)
                sampling.result()
                phase['kmutate']=report()
        elif mode in ('linked','focused'):
            from adapter.link import integrate
            phase=evidence['rung3']=dict(commands=[])
            integrate(work,Path(env['RUST_TREE']),run,phase,clean,mode=='focused')
        else:
            if mode!='replay': rust()
            if mode not in ('bench','generated'): replay(source)
    except Exception as e:
        evidence['failure']=clean(str(e))
        raise
    finally:
        if mode in ('differential','wasm-audit'):
            Path(mode+'.json').write_text(json.dumps(evidence,indent=2)+'\n')
        if mode in ('check','harvest','capture'):
            Path('evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
        if mode in ('linked','focused','check') and 'rung3' in evidence:
            Path('focused.json' if mode=='focused' else 'integration.json').write_text(json.dumps(evidence,indent=2)+'\n')
