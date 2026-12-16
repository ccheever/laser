import os, sys, hashlib, json, subprocess, shlex, re, shutil, platform, tempfile
from pathlib import Path
from production import assemble
from source import fixtures, groups
from replay import replay, replay_walk, tree_packets

root=Path.cwd()
oracle=root/'oracle'
target=Path(os.environ['CARGO_TARGET_DIR']).resolve()
work=target/'xtc'
laser=os.environ['LASER']
mode=sys.argv[1:] or ['full']
payload_only=mode==['payload']
if payload_only:
    work=work/'payload'
assert mode in [['payload'],['full'],['bench'],['build'],['replay'],['harvest'],['mutate'],['differential'],['web'],['integration'],['seeds'],['host']]
if mode in [['mutate'],['seeds']]:
    temporary=tempfile.TemporaryDirectory(dir=work/'tmp')
    work=Path(temporary.name)
if mode==['build']:
    from joined import whole_crate, check_outputs
    for output in ('libxtc.a','xtc.rs','libxtc.wasm'):
        (work/output).unlink(missing_ok=True)
    source=whole_crate(root,work)
else:
    source=assemble(root,work,{'payload'} if payload_only else None)
sha=lambda data: hashlib.sha256(data).hexdigest()
rungs={str(i):{'commands':[]} for i in range(1,4)}
report={'scope':'joined Unix payload, storage, transport, signing, archive, origin, client, catalog and publish overlays, rotation cases, payload differential','host':platform.platform(),
        'compiler':os.getenv('K_PIN') or os.environ['LASER_PIN'],
        'compiler_sha256':sha(Path(shutil.which(laser)).read_bytes()),
        'source_sha256':sha(source.encode()),'rungs':rungs,
        'modules':{name:sha((work/name).read_bytes()) for name in sorted(
            {'xtc.lsrk','fields.lsrk'} | set(re.findall(r'from "([^"]+)" import',source)))}}
if payload_only:
    report['scope']='payload binary validation, directories, host calls and protocol tests'
    report['rungs']['3']['status']='see the combined overlay'

def record():
    if mode in [['full'],['differential'],['payload']]:
        info=dict(report)
        if info.get('sdk'): info['sdk']=Path(info['sdk']).name
        encoded=json.dumps(info,indent=2)
        for value,alias in [(str(work),'$WORK'),(str(root),'$CRATE'),(laser,'$LASER'),
                            (str(target),'$CARGO_TARGET_DIR'),(os.getenv('RUST_TREE',''),'$RUST_TREE')]:
            if value: encoded=encoded.replace(value,alias)
        destination=root/'payload' if payload_only else root
        (destination/'evidence.json').write_text(encoded+'\n')

def run(rung,*args,refuse=False):
    args=[str(x) for x in args]
    env=os.environ.copy()
    if args[0]==laser and sys.platform=='darwin' and not env.get('XTC_SDK'):
        from sdk import sdk
        if 'sdk' not in report: report['sdk']=str(sdk())
        if report['sdk']: env['SDKROOT']=report['sdk']
    r=subprocess.run(args,cwd=work,capture_output=True,env=env)
    log=(r.stdout+r.stderr).decode(errors='replace')
    command=shlex.join(args)
    entry={'command':command,'exit':r.returncode}
    rungs[str(rung)]['commands'].append(entry)
    if refuse:
        if not r.returncode or not re.search(r'\bFAIL(?:ED)?\b|[0-9]+/[0-9]+ passed',log):
            raise RuntimeError(command+' mutation did not fail at replay\n'+log[-1200:])
        entry['expected']='test refusal'
    elif r.returncode:
        entry['failure']=log[-1600:]
        raise RuntimeError(command+'\n'+log[-1600:])
    return log

def with_trials(src):
    # Only the private round-trip test needs the API reader and writer
    # when the archive and transport modules are absent.
    if payload_only:
        key='from "policy.lsrk" import '
        assert src.count(key)==1
        src=src.replace(key,key+'xtc_component_id, xtc_component_wire, ')
    return src+trial

def tests(src, name='vectors',refuse=False):
    (work/(name+'.lsrk')).write_text(with_trials(src)+checks)
    log=run(2,laser,'test',name+'.lsrk',refuse=refuse)
    if not refuse:
        assert f'{count+1}/{count+1} passed' in log,log[-1200:]
        print(count,'three-arm comparisons',flush=True)

if mode!=['build']:
    trial=(oracle/'walk.lsrk').read_text()+'\n'+(oracle/'private.lsrk').read_text()
def prepare(rows):
    global checks,count
    walks=[json.loads(line) for line in (oracle/'directories.jsonl').read_bytes().splitlines()]
    packets=tree_packets(walks)
    (work/'packets.json').write_text(json.dumps(packets))
    (work/'probe.lsrk').write_text(with_trials(source))
    checks=replay(rows)+replay_walk(packets)
    count=len(rows)+len(packets)
    rungs['2']['directories']=len(packets)
    rungs['2']['binaries']=len(rows)
    rungs['2']['private_tests']=1

def faults(wasm):
    seeds=json.loads((oracle/'seeds.json').read_text())
    counts=rungs['2']
    counts['mutations_refused']=0
    counts['mutations_sha256']=sha((oracle/'seeds.json').read_bytes())
    from seed_cache import reuse, proof
    if wasm and reuse(root, 'payload' if payload_only else 'joined', work, source, rungs, len(seeds)):
        counts['mutations_refused']=len(seeds)
        return
    from mutations import mutation_modules
    modules=mutation_modules(work,'payload')
    for i,(old,new) in enumerate(seeds):
        assert source.count(old)+sum(text.count(old) for text in modules.values())==1,old
        try:
            for name,text in modules.items():
                if old in text:
                    (work/name).write_text(text.replace(old,new))
            replay_fault(wasm,counts,i,old,source.replace(old,new))
        finally:
            for name,text in modules.items():
                if old in text:
                    (work/name).write_text(text)

    if wasm: counts['mutation_commands_sha256']=proof(rungs,len(seeds))

def replay_fault(wasm,counts,i,old,changed):
    if wasm:
        (work/'fault.lsrk').write_text(with_trials(changed))
        run(1,laser,'build','fault.lsrk','--release','--lean','--target=wasm32','-o','fault.wasm')
        # An error at build time or in the harness cannot count as a kill.
        r=subprocess.run(['node','wasm.js','fault.wasm'],cwd=work,capture_output=True,text=True)
        mismatch=re.search(r'Error: (wrong result at [0-9]+|directory [0-9]+|private protocol checks)',r.stderr)
        entry=dict(command='node wasm.js fault.wasm',seed=i,exit=r.returncode)
        counts['commands'].append(entry)
        if not r.returncode or not mismatch:
            raise RuntimeError(f'seed {i} {old} did not fail at comparison: '+r.stderr[-650:])
        entry['expected']=mismatch.group(1)
    else:
        tests(changed,f'seed_{i}',True)
    counts['mutations_refused']+=1
    print(f'seed {i} refused',flush=True)

def integration(which):
    cmd=[sys.executable,'-B',str(oracle/'adapter/run.py'),which]
    r=subprocess.run(cmd,cwd=work,stdout=subprocess.PIPE,text=True)
    entries=[json.loads(line) for line in r.stdout.splitlines()]
    rungs['3']['commands'].extend(entries)
    if mode==['full']:
        from case_reports import save_cases
        save_cases(root,work,report,entries)
    for item in entries:
        print(item['command'],item['passed'],'passed',item['failed'],'failed',item['calls'],'payload calls',item['storage_calls'],'storage calls',flush=True)
    if r.returncode or not entries:
        rungs['3']['status']='failed'
        raise RuntimeError('integration failed, see '+str(work))
    rungs['3']['status']='partial payload, storage, transport, signing, archive, origin, client, catalog and publish overlays'

def check():
    global checks,count
    if mode in [['mutate'],['seeds']]:
        prepare([json.loads(x) for x in (oracle/'vectors.jsonl').read_bytes().splitlines()])
        for name in ['vectors.jsonl','wasm.js']:
            shutil.copyfile(oracle/name,work/name)
        run(1,laser,'build','probe.lsrk','--release','--lean','--target=wasm32','-o','xtc.wasm')
        result=run(2,'node','wasm.js')
        assert 'directory comparisons' in result
        if mode==['seeds']: faults(True)
        return
    if mode==['replay']:
        rows=[json.loads(x) for x in (oracle/'vectors.jsonl').read_text().splitlines()]
        prepare(rows)
        tests(source)
        return
    run(1,laser,'verify','xtc.lsrk','--lean')
    built=run(1,laser,'build','xtc.lsrk','--release','--lean','--emit-abi','.','--static-lib','libxtc.a')
    lean=re.search(r'LEAN (\d+)/(\d+)',built)
    n,total=map(int,lean.groups())
    rungs['1'].update(approved=n,residual=total-n)
    print('Lean',n,total-n,'residual',flush=True)
    if mode==['build']:
        # Compile the very same production graph, without replay probes.
        wasm=run(1,laser,'build','xtc.lsrk','--release','--lean','--target=wasm32','-o','libxtc.wasm')
        wn,wt=map(int,re.search(r'LEAN (\d+)/(\d+)',wasm).groups())
        check_outputs(work)
        print('wasm32 Lean',wn,wt-wn,'residual',flush=True)
        return
    if mode in [['web'],['integration']]:
        integration('exact-static-web' if mode==['web'] else 'exact-cli')
        return
    tree=Path(os.environ['RUST_TREE']).resolve()
    report['rust']=os.environ['EXACT3_PIN']
    from scope import scope
    if payload_only:
        run(2,root/'shared/entries/check.sh')
        report['entries_sha256']=sha((root/'shared/entries/evidence.json').read_bytes())
        report['coverage_sha256']=sha((root/'payload/coverage.csv').read_bytes())
    else:
        report['inventory']=scope(root,tree)
    if mode==['full']:
        from scope import joined_receipt
        for row in groups(root):
            name=row['group']
            receipt=joined_receipt(root,work,row)
            path=str(receipt.relative_to(root))
            group=receipt.read_bytes()
            report[name]={'file':path,'sha256':sha(group),'passed':json.loads(group)['passed'],
                          'coverage_sha256':sha((root/name/'coverage.csv').read_bytes())}
    report['rustc']=run(2,'rustc','--version').strip()
    if mode==['full']:
        from scope import published, published_receipt
        report['published']={}
        for folder in published(root):
            run(2,folder/'check.sh')
            report['published'][folder.name]=published_receipt(folder,report)
    if mode==['full']:
        # Check the actual joined binding against PathBuf::sort. These
        # are synthetic OS replies, separate from the live host pairs.
        driver=oracle/'entry_order.rs'
        shutil.copyfile(driver,work/driver.name)
        run(2,'rustc','--edition=2021','-O',driver.name,'-L','.','-l','static=xtc','-o','entry_order')
        order=json.loads(run(2,'./entry_order'))
        assert order['stats']>=1_000_000 and order['reads']+order['trees']==order['stats']
        assert order['link_refusals']>0
        order['driver_sha256']=sha(driver.read_bytes())
        rungs['2']['entry_order']=order
        print(order['stats'],'ordered entries and',order['link_refusals'],'link refusals',flush=True)
    fixtures(tree,work)
    for f in ['Cargo.lock','main.rs','directories.rs','generated.rs','loan.rs','unicode.rs','file_cases.rs','wasm.js']:
        shutil.copyfile(oracle/f,work/f)
    shutil.copyfile(oracle/'adapter/payload.rs',work/'bridge.rs')
    manifest=(oracle/'Cargo.toml').read_text().replace('reference/',str(tree)+'/')
    (work/'Cargo.toml').write_text(manifest)
    run(2,'cargo','rustc','--offline','--locked','--release','--','-L',work,'-l','static=xtc')
    exe=target/'release/xtc-oracle'
    if mode==['bench']:
        from bench import pairs
        pairs(exe)
        return
    answers=run(2,exe).encode()
    directories=run(2,exe,'directories').encode()
    walks=oracle/'directories.jsonl'
    committed=oracle/'vectors.jsonl'
    if mode==['harvest']:
        committed.write_bytes(answers)
        walks.write_bytes(directories)
        return
    assert directories==walks.read_bytes(),'Rust directory answers changed'
    assert answers==committed.read_bytes(),'Rust answers changed'
    assert run(2,exe,'bridge').encode()==answers,'native binary adapter differed'
    assert run(2,exe,'directories','bridge').encode()==directories,'native directory adapter differed'
    if mode==['full']:
        from impact import check as check_impact
        impact=check_impact(work,target)
        rungs['2']['payload_impact']=impact
        print(len(impact['refused']),'payload stock-return controls refused',flush=True)
    observed=run(2,exe,'host').splitlines()
    assert len(observed)==7
    rungs['2']['host_samples']=[json.loads(row) for row in observed]
    rungs['2']['native_adapter']=len(answers.splitlines())+len(directories.splitlines())
    rungs['2']['host_pairs']=sum(row[1]!='unavailable' for row in rungs['2']['host_samples'])
    print(rungs['2']['native_adapter'],'native adapter comparisons and',rungs['2']['host_pairs'],'live host pairs',flush=True)
    loan=json.loads(run(2,exe,'loan'))
    if os.name=='posix' and sys.maxsize>2**32:
        assert loan==dict(comparisons=5,largest=2**32-1),loan
    loan['driver_sha256']=sha((oracle/'loan.rs').read_bytes())
    rungs['2']['file_loan']=loan
    debug=json.loads(run(2,exe,'unicode'))
    assert debug['scalars']==0x110000-0x800 and debug['transitions']>0
    rungs['2']['unicode_debug']=debug
    print(debug['scalars'],'Unicode target refusals matched',flush=True)
    generated=[json.loads(line) for line in run(2,exe,'generated').splitlines()]
    assert [v['kind'] for v in generated]==[0,1,2,3,5,6,7,8,9,4,'file']
    assert all(v['ok']+v['refused']>=1_000_000 for v in generated)
    rungs['2']['generated']=generated
    print(sum(v['ok']+v['refused'] for v in generated),'generated payload comparisons',flush=True)
    if mode==['host']: return
    (work/'vectors.jsonl').write_bytes(answers)
    rows=[json.loads(x) for x in answers.splitlines()]
    assert rows
    prepare(rows)
    rungs['2'].update(vectors=count,sha256=sha(answers),directories_sha256=sha(directories))
    tests(source)
    rungs['2']['three_arm']=count
    if shutil.which('wasm-ld') and shutil.which('node'):
        run(1,laser,'build','probe.lsrk','--release','--lean','--target=wasm32','-o','xtc.wasm')
        log=run(2,'node','wasm.js')
        assert f'{len(rows)} wasm comparisons' in log and f'{count-len(rows)} directory comparisons' in log
        rungs['2']['wasm32']=count
    else:
        rungs['2']['wasm_skip']='missing wasm-ld or node'
    faults('wasm32' in rungs['2'])
    print(rungs['2']['mutations_refused'],'mutations refused',flush=True)
    rungs['2']['passed']=True
    if mode==['full']:
        rungs['3']['status']='pending'
        integration('exact-cli')

try:
    check()
    report['passed']=True
except BaseException as exc:
    report['passed']=False
    report['error']=str(exc)[-1600:]
    raise
finally:
    record()
