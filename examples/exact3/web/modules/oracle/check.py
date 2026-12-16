from pathlib import Path as P
import vectors
import hashlib, json, os, platform, re, shlex, shutil, subprocess, sys

env = os.environ
laser = env['LASER']
tmp = P(env['TMPDIR'])
mode = sys.argv[1] if len(sys.argv)>1 else 'check'
stats = dict(compiler_pin=env['K_PIN'], rust_pin=env['EXACT3_PIN'], host=platform.platform(),
             commands=[], rung1={}, rung2={}, rung3={})

def run(*args, reject=False, **kwargs):
    label = shlex.join(list(map(str,args)))
    for key in ['LASER','TMPDIR','RUST_TREE','CARGO_TARGET_DIR']:
        if key in env:
            label=label.replace(env[key],'$'+key)
    label=re.sub(r'( -L dependency=[^ ]+)+',' -L dependency=<Cargo artifact directories>',label)
    print(label, flush=True)
    stats['commands'].append(label)
    p=subprocess.run(args, text=True, capture_output=True, **kwargs)
    if bool(p.returncode)!=reject:
        raise RuntimeError((p.stdout+p.stderr)[-5000:])
    return p.stdout

def harvest():
    src=P(env['RUST_TREE'])/'web/src'
    for file, name, dest in [('world','wire','wire'), ('events','replace_once','replace')]:
        text=(src/(file+'.rs')).read_text()
        start=text.index('pub(crate) fn '+name+'(')
        (tmp/(dest+'.rs')).write_text(text[start:text.index('\n}',start)+2])
    run('rustc','--edition=2021','-O','oracle/wire.rs','-o',tmp/'oracle',
        env=dict(env, WORLD=str(src/'world.rs')), **{})
    vectors=run(tmp/'oracle')
    path=P('oracle/wire.tsv')
    if mode=='harvest':
        path.write_text(vectors)
    assert path.read_text()==vectors

def replay():
    for i, line in enumerate(P('oracle/wire.tsv').read_text().splitlines()):
        flag, raw, ok, data=line.split('\t')
        count=len(data)//2
        def lit(s):
            return 'b"'+''.join('\\x'+s[j:j+2] for j in range(0,len(s),2))+'"'
        call=f'web_world_wire(enabled: {flag}, runtime: {lit(raw)}, edit dst: buf.as_mut_slice().take_mut({count}))'
        yield f'pub fn test_web_modules_wire_{i}() -> bool:\n\tfacets fuel\n\tvar buf: FixedArray[u8, {max(1,count)}]=fixed_new()'
        if ok=='0':
            yield f'\tif {call}!= -5: return false'
            call='web_world_wire_error(edit dst: buf.as_mut_slice())'
        if count:
            yield '\tif '+call.replace(f'take_mut({count})', f'take_mut({count-1})').replace('as_mut_slice())',f'as_mut_slice().take_mut({count-1}))')+'!= -1: return false'
        yield f'\tif {call}!={count}: return false\n\treturn buf.as_slice().eq_at(0,{lit(data)})\n'

def origin_comparison():
    cmd=['python3','-B','oracle/origins.py']
    result=subprocess.run(cmd)
    if result.returncode not in (0,1): result.check_returncode()
    path=P('oracle/origins.tsv')
    rows=[line.split('\t') for line in path.read_text().splitlines()[1:]]
    different=sum(rust!=k for _,rust,k in rows)
    assert rows and bool(result.returncode)==bool(different)
    return dict(command=' '.join(cmd),exit=result.returncode,cases=len(rows),
                different=different,output=str(path))

def entry_report(path,reject=False):
    report=json.loads(run(laser,'test',path,'--json','--native-timeout-ms','3600000',reject=reject))
    assert report['test_report_version']==2 and not report['entry_errors']
    entry,=report['entries']
    assert P(entry['path']).resolve()==path.resolve() and entry['status']=='complete',entry['error']
    assert all(t['status'] in ('passed','failed') for t in entry['tests'])
    assert report['passed']+report['failed']==len(entry['tests'])
    entry['path']=path.name
    for failure in report['failures']: failure['path']=path.name
    return report

def main():
    if mode not in ('check','isolated','bench','test','k','recheck','message-bench','evidence','harvest'):
        raise SystemExit(f'unknown check mode {mode}')
    for p in P('vendor/base').glob('*/*.lsrk'):
        latest=P('../../base/snapshot')/p.parent.name
        assert latest.name==max(q.name for q in latest.parent.iterdir() if q.is_dir() and q.name.isdigit())
        assert p.read_bytes()==(latest/p.name).read_bytes()
        print(p.name,latest.name)
        shutil.copy(p,tmp/p.name)
    shutil.copy('../types.lsrk',tmp)
    src=tmp/'webmodules.lsrk'
    from stage import stage
    body=stage(tmp)
    src.write_text(body)
    from audit import audit
    stats["audit"]=audit(body)
    run(laser,"check",src)
    stats['sha256']=hashlib.sha256(body.encode()).hexdigest()
    stats['dependencies']={p.name:hashlib.sha256(p.read_bytes()).hexdigest()
                           for p in sorted([P('../types.lsrk'),P('../sanitize/sanitize.lsrk'),P('../shared/file_map.lsrk'),
                               *P('vendor/base').glob('*/*.lsrk'),*P('vendor/contract').glob('*.lsrk')])}
    if mode not in ['k','test','recheck','message-bench']:
        stats['rustc']=run('rustc','--version').strip()
        harvest()
        if mode!='bench':
            vectors.harvest(run,tmp,mode=='harvest')
            stats['unicode']=run('python3','-B','oracle/idna.py').strip()
    if mode in ('bench','message-bench'):
        run(laser,'build',src,'--release','--lean','--emit-abi',tmp,'--static-lib',tmp/'libwebmodules.a')
        if mode=='message-bench':
            from message_bench import bench as messages
            stats['rustc']=run('rustc','--version').strip()
            messages(run,tmp)
            stats['samples_sha256']=hashlib.sha256(P('message-baseline.csv').read_bytes()).hexdigest()
            P('oracle/message-bench.json').write_text(json.dumps(stats,indent=2)+'\n')
            return
        bench=tmp/'bench.rs'
        bench.write_text(P('oracle/wire.rs').read_text().split('fn hex')[0]+P('oracle/bench.rs').read_text())
        run('rustc','--edition=2021','-O',bench,'-L',tmp,'-lstatic=webmodules','-o',tmp/'bench',
            env=dict(env, BINDINGS=str(tmp/'webmodules.rs'), ADAPTER=str(P('oracle/adapter/lib.rs').absolute())))
        samples=run(tmp/'bench')
        print(samples)
        P('baseline.csv').write_text(samples)
        bench.write_text(P('oracle/bench.rs').read_text().split('fn main()')[0]+P('oracle/publication_bench.rs').read_text())
        run('rustc','--edition=2021','-O',bench,'-L',tmp,'-lstatic=webmodules','-o',tmp/'publication-bench',
            env=dict(env, BINDINGS=str(tmp/'webmodules.rs'), ADAPTER=str(P('oracle/adapter/lib.rs').absolute())))
        samples=run(tmp/'publication-bench')
        print(samples)
        P('publication-baseline.csv').write_text(samples)
        return
    tests='\n'.join([*replay(),*vectors.replay(),P('oracle/private.lsrk').read_text()])
    path=tmp/'replay.lsrk'
    path.write_text(body+'\n'+tests)
    result=entry_report(path)
    print('replay',result['passed'],result['arms'],flush=True)
    assert result['ok'] and result['passed']==tests.count('pub fn test_')
    assert result['arms']==['native-o3','native-asan-ubsan','pilot']
    stats['rung2']['isolated']=result
    if mode=='test': return
    for target,opts in [('native',['--emit-abi',tmp,'--static-lib',tmp/'libwebmodules.a']),
                        ('wasm32',['--target=wasm32','-o',tmp/'webmodules.wasm'])]:
        log=run(laser,'build',src,'--release','--lean',*opts)
        a,t=map(int,re.search(r'LEAN (\d+)/(\d+)',log).groups())
        stats['rung1'][target]=dict(approved=a,residual=t-a)
    wasm=tmp/'replay.wasm'
    run(laser,'build',path,'--release','--lean','--target=wasm32','-o',wasm)
    stats['rung2']['wasm32']=json.loads(run('node','oracle/wasm.mjs',wasm,str(result['passed'])))
    if mode=='k': return
    if mode=='recheck':
        from mutate import recheck
        previous=json.loads(P('evidence.json').read_text())
        for field in ('compiler_pin','rust_pin','sha256'):
            assert previous[field]==stats[field],field
        stats['rung2']['private']=P('oracle/private.lsrk').read_text().count('pub fn test_')
        stats['rung2']['vectors']=result['passed']-stats['rung2']['private']
        stats['sample_sha256']=hashlib.sha256(P('oracle/publication-initial.tsv').read_bytes()).hexdigest()
        results=recheck(tmp)
        stats['rung2']['recheck']=results
        P('oracle/publication-recheck.json').write_text(json.dumps(stats,indent=2)+'\n')
        sys.exit(int(any(row['failed'] for row in results)))
    from concurrent.futures import ThreadPoolExecutor
    from integration import integrate
    pool=ThreadPoolExecutor(max_workers=2)
    if mode in ('isolated','check'):
        cmd=['python3','-B','oracle/mutate.py','12']
        stats['commands'].append(shlex.join(cmd))
        mutations=pool.submit(subprocess.run,cmd)
    if mode=='check':
        # Cargo uses a different workspace for the dependent's stock control.
        # Finish linking both native probes before Cargo can replace those rlibs.
        from gate import controls
        controls()
        from generate import compare
        stats['generated']=compare(run,tmp)
        if any(row['different'] for row in stats['generated']):
            P('evidence.json').write_text(json.dumps(stats,indent=2)+'\n')
            raise AssertionError([r for r in stats['generated'] if r['different']])
        stats['origins']=origin_comparison()
        linked=pool.submit(integrate,tmp,True)
    path=tmp/'fault.lsrk'
    path.write_text(body.replace('worldDestroyAll();','worldDestroy();')+'\n'+tests)
    fault=entry_report(path,True)
    assert fault['failed'] and not fault['ok']
    stats['rung2']['refused']=['omit All in destroy']
    from controls import directed
    from sampling import summarize
    stats['rung2']['directed']=directed(run,laser,tmp,body,tests)
    stats['rung2']['vectors']=sum(1 for _ in P('oracle/vectors.jsonl').open())-1+len(P('oracle/wire.tsv').read_text().splitlines())
    stats['rung2']['private']=P('oracle/private.lsrk').read_text().count('pub fn test_')
    def record():
        P('evidence.json').write_text(json.dumps(stats,indent=2)+'\n')
    record()
    if mode in ('check','isolated'):
        status=mutations.result().returncode
        stats['rung2']['kmutate']=dict(summarize(tmp),exit=status)
        record()
        if mode=='isolated': sys.exit(status)
        stats['rung3']=linked.result()
        stats['gate']={'matched_stock':stats['rung3']['matched'],
                       'clean_integration':not any(t['exit'] for t in stats['rung3']['targets'].values()),
                       'generated_equal':not any(row['different'] for row in stats['generated']),
                       'origins_equal':stats['origins']['exit']==0,'mutations':status==0}
        record()
        if status or any(row['different'] for row in stats['generated']) or stats['origins']['exit'] or not stats['rung3']['matched']: sys.exit(1)
    elif mode in ('harvest','evidence'):
        stats['rung2']['kmutate']=summarize(tmp)
        record()

if __name__=='__main__': main()
