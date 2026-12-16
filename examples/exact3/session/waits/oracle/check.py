import os, platform, subprocess, sys, json, re, shlex
from pathlib import Path

if __name__=='__main__': sys.modules['check']=sys.modules[__name__]
env = os.environ
env.update(CARGO_PROFILE_DEV_DEBUG='0', CARGO_NET_OFFLINE='true', CARGO_PROFILE_RELEASE_LTO='false')
root = Path.cwd()
d = Path(env['CARGO_TARGET_DIR']).resolve() / 'waits'
d.mkdir(exist_ok=True, parents=True)
env['OUT_DIR'] = env['TMPDIR'] = str(d)
laser = env['LASER']
commands = []
def run(*args, cwd=root, allow=False):
    args = list(map(str,args))
    cmd = (('cd '+str(cwd)+' && ') if cwd!=root else '')+shlex.join(args)
    for var in ['LASER','OUT_DIR','RUST_TREE','CARGO_TARGET_DIR']:
        if var in env:
            cmd = cmd.replace(env[var], '$'+var)
    if 'WAIT_TRIALS' in env:cmd=cmd.replace('&& ', '&& WAIT_TRIALS='+env['WAIT_TRIALS']+' ')
    if 'WAIT_IMAGES' in env:cmd=cmd.replace('&& ', '&& WAIT_IMAGES=$OUT_DIR/'+Path(env['WAIT_IMAGES']).name+' ')
    if 'WAIT_FILES' in env:cmd=cmd.replace('&& ', '&& WAIT_FILES=1 ')
    if 'WAIT_GENERATE' in env:cmd=cmd.replace('&& ', '&& WAIT_GENERATE=1 ')
    if 'RUST_WAIT' in env: cmd=cmd.replace('&& ', '&& RUST_WAIT='+env['RUST_WAIT']+' ')
    if 'SKIP_WAIT' in env: cmd=cmd.replace('&& ', '&& SKIP_WAIT='+env['SKIP_WAIT']+' ')
    for key in ('CHANGE_WAIT','DROP_WAIT'):
        if key in env: cmd=cmd.replace('&& ', '&& '+key+'='+env[key]+' ')
    commands.append(cmd)
    print(cmd,flush=True)
    p = subprocess.run(args,cwd=cwd,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    run.code=p.returncode
    if p.returncode and not allow:
        print(p.stdout[-3000:])
        sys.exit(p.returncode)
    return p.stdout

def join(small=False):
    parts = []
    for path in Path('sources.order').read_text().split():
        if small and (path.startswith(("vendor/num/","vendor/observe/")) or Path(path).stem in ("pull","digest","json")): continue
        s=Path(path).read_text()
        if path.startswith('vendor/'):
            s=s.replace('@export_abi\n','')
            if not small: s=s.replace('pub fn plan_code_iter(', '@export_abi\npub fn plan_code_iter(')
            s=re.sub(r'^(  )+',lambda m:'\t'*(len(m[0])//2),s,flags=re.M)
        parts.append(re.sub('^from .*\n','',s,flags=re.M))
    return '\n'.join(parts)

def replay(lines):
    for i,line in enumerate(lines):
        e,a,p,w,h,tag,s=line.split('\t')
        yield f"""pub fn test_ses_revision_{i}() -> bool:
	var dst: FixedArray[u8,256]=fixed_new()
	let r=ses_wait_revisions(engine: {e}, applied: {a}, presented: {p}, wanted: {w}, hostless: {h}, edit dst: dst.as_mut_slice().take_mut({len(s)}))
	return r=={(int(tag)<<32)+len(s)} and dst.as_slice().eq_at(0,b"{s}")
"""

def library():
    from shutil import copyfile
    copyfile('../types.lsrk',d/'types.lsrk')
    snapshot=sorted(Path('../../base/snapshot').glob('[0-9]*'))[-1]
    for base in sorted(Path('vendor').rglob('base')):
        for f in sorted(base.rglob('*.lsrk')):
            assert f.read_bytes()==(snapshot/f.relative_to(base)).read_bytes(),f
            print(f,'snapshot',snapshot.name)
    code=(d/'types.lsrk').read_text()+'\n'+join()
    (d/'waits.lsrk').write_text(code)
    log=run(laser,'build',d/'waits.lsrk','--release','--lean','--emit-abi',d,'--static-lib',d/'libwaits.a')
    return re.search(r'\d+/\d+ CheckIr sites approved by Lean, \d+ residual',log)[0]

def reference_source(rust):
    src=(rust/'session/src/condition.rs').read_text()
    (d/'reference.rs').write_text(src[src.index('pub fn presented('):src.index('#[cfg(test)]')])

def bench():
    run('rustc','--edition=2021','-O','oracle/bench.rs','-Lnative='+str(d),'-lstatic=waits','-o',d/'bench')
    log=run(d/'bench')
    print(log)
    (d/'samples.csv').write_text(log)

def triple():
    import replay as cases
    v=Path('oracle/revisions.tsv').read_text()
    suite=d/'suite.lsrk'
    suite.write_text('\n'.join([(d/'waits.lsrk').read_text(),*replay(v.splitlines()),*cases.suite(),Path('oracle/edges.lsrk').read_text()]))
    log=run(laser,'verify',suite,'--lean','--json')
    (d/'verify.json').write_text(log)
    verify=json.loads(log)
    assert verify['ok'] and verify['lean_certify_ok']
    lean={'approved':verify['lean_approved_sites'],'residual':verify['lean_total_sites']-verify['lean_approved_sites']}
    log=run(laser,'test',suite,'--json')
    (d/'test.json').write_text(log)
    tests=json.loads(log)
    assert tests['ok'] and tests['test_report_version']==2
    assert not tests['entry_errors'] and not tests['failed'] and not tests['fuel_exhausted']
    entry,=tests['entries']
    assert Path(entry['path']).resolve()==suite.resolve() and entry['status']=='complete'
    names=re.findall(r'^(?:pub )?fn (test_\w+)\(',suite.read_text(),re.M)
    assert sorted(names)==sorted(t['name'] for t in entry['tests'])
    assert tests['passed']==len(names)>0 and all(t['status']=='passed' for t in entry['tests'])
    assert set(tests['arms'])=={'native-o3','native-asan-ubsan','pilot'}
    counts={k:tests[k] for k in ('arms','passed','failed','fuel_exhausted','test_report_version','entry_errors')}
    run(laser,'build',suite,'--release','--lean','--target=wasm32','--wasm-ld-arg','-zstack-size=1048576','-o',d/'suite.wasm')
    counts['wasm32']=int(run('node','oracle/wasm.js',d/'suite.wasm',str(tests['passed'])))
    counts['entry']=dict(path=suite.name,status=entry['status'],tests=len(entry['tests']))
    run(laser,'build','repro/ios.lsrk','--release','--lean','--target=wasm32','-o',d/'ios.wasm')
    counts['ios_argv_checks']=int(run('node','oracle/ios.js',d/'ios.wasm'))
    assert counts['ios_argv_checks']==4
    print(lean,counts,flush=True)
    return lean,counts

def runtime(rust,libs):
    import reference, integrate, gates, evaluator
    reference_source(rust)
    run('rustc','--edition=2021','oracle/harvest.rs','-o',d/'harvest')
    v=run(d/'harvest')
    assert v==Path('oracle/revisions.tsv').read_text() and v
    expected=Path('oracle/cases.jsonl').read_text()
    assert reference.harvest(rust)==expected
    generated=reference.generated(rust)
    original_calls=reference.workload(rust,False)
    w=integrate.install()
    assert reference.harvest(w,True)==expected
    import hashlib
    refusals=json.loads((d/'original.files').read_text())
    assert len(refusals)==8 and refusals==json.loads((d/'adapter.files').read_text())
    images=(d/'original.images').read_bytes()
    assert images and (d/'adapter.images').read_bytes()==images
    size=count=0
    while size<len(images):
        size+=8+int.from_bytes(images[size:size+8],'little')
        count+=1
    assert size==len(images)
    env['WAIT_GENERATE']='1'
    try: codec=json.loads(run(d/'adapter',cwd=w))
    finally: del env['WAIT_GENERATE']
    assert sum(codec['by_image'])==codec['trials']>=1000000 and min(codec['by_image'])>0
    assert codec['accepted']>0 and codec['refused']>0
    skipped,substitutions,effects=reference.bypass()
    calls=reference.workload(w,True)
    assert calls==original_calls
    from collections import Counter
    counts=Counter(json.loads(l)[0] for l in expected.splitlines())
    counts['revisions']=len(v.splitlines())
    diff=dict(native=counts,file_refusals=refusals,skips_refused=skipped,rust_substitutions_refused=substitutions,
              result_controls=effects,dependencies=libs,
              generated_inputs=generated,generated_waits=calls,
              generated_plans=codec,
              plan_images=dict(count=count,bytes=size,sha256=hashlib.sha256(images).hexdigest()),
              commands=commands.copy())
    (d/'native.json').write_text(json.dumps(diff,indent=2))
    print(diff,flush=True)
    commands.clear()
    env.pop('CARGO_MANIFEST_DIR',None)
    result=gates.integrated(w)
    result['commands']=commands.copy()
    (d/'integrated.json').write_text(json.dumps(result,indent=2))

def capture(mode, result):
    result['commands']=commands.copy()
    commands.clear()
    (d/(mode+'.json')).write_text(json.dumps(result,indent=2))

def save():
    import hashlib
    facts=dict(exact3=env['EXACT3_PIN'],compiler=env['K_PIN'],
               compiler_sha256=hashlib.sha256(Path(laser).read_bytes()).hexdigest(),
               host=platform.platform(),rustc=run('rustc','--version').strip(),
               environment={'OUT_DIR':'realpath($CARGO_TARGET_DIR)/waits','CARGO_PROFILE_DEV_DEBUG':'0',
                            'CARGO_PROFILE_RELEASE_LTO':'false','CARGO_NET_OFFLINE':'true',
                            'EXACT_SESSION_TEST_PREBUILT':'1 after building CLI'})
    def stage(key):
        return json.loads((d/(key+'.json')).read_text())
    facts['tool_commands']=commands.copy()
    facts['rung1']=stage('portable')
    facts['rung2']=dict(portable=stage('triple'),native=stage('native'),mutations=stage('mutants'))
    result=stage('integrated')
    facts['rung3']=result
    baseline=json.loads(Path('oracle/stock.json').read_text())
    from gates import failure_output,failures,matches_stock,check_comparator
    result['comparator_refused']=check_comparator(baseline)
    result['matches_stock']=matches_stock(result,baseline)
    result['failure_output']=failure_output((d/'workspace.log').read_text())
    result['stock_control']='oracle/stock.json'
    result['new_failures']=sorted(set(failures(result))-set(failures(baseline)))
    result['missing_stock_failures']=sorted(set(failures(baseline))-set(failures(result)))
    result['passed_gate']=bool(result['wait_units'] and result['web']['passed']
        and any(t['target']=='tests/wait_conditions.rs' and t['passed'] for t in result['targets'])
        and any(t['target']=='exact_session_host_engine' and t['passed'] for t in result['targets'])
        and not (result['exit'] or result['web']['exit'] or result['failed']))
    Path('evidence.json').write_text(json.dumps(facts,indent=2)+'\n')
    print('Rust suite:',result['passed'],'passed',result['failed'],'failed',result['ignored'],'ignored')
    for failure in failures(result): print('FAILED',failure)
    print('Matches stock:',result['matches_stock'],'Rung 3:',result['passed_gate'])
    if not result['matches_stock']: sys.exit(1)

def main():
    mode=sys.argv[1] if len(sys.argv)>1 else 'all'
    if mode=='stock':
        from stock import prepare
        from gates import integrated
        stock=integrated(prepare())
        capture('stock-run',stock)
        sys.exit(stock['exit'] or stock['web']['exit'])
    if mode in ('all','build','bench'):
        capture('portable',dict(library=library()))
        if mode=='bench':
            reference_source(Path(env['RUST_TREE']))
            bench()
            return
        import evaluator, plan_image
        libs=evaluator.build()
        libs["plan"]=plan_image.build()
        lean,tests=triple()
        capture('triple',dict(lean=lean,tests=tests,dependencies=libs))
        if mode=='build':return
    if mode=='mutations':
        import mutate
        capture('mutants',mutate.suite())
        return
    if mode=='all':
        # A failed replay must stop before the expensive native stage.
        subprocess.run([sys.executable,'oracle/check.py','mutations'],check=True)
        runtime(Path(env['RUST_TREE']).resolve(),libs)
        save()
    else:
        sys.exit('usage: ./check.sh [build|mutations|stock|bench]')

if __name__=='__main__': main()
