from pathlib import Path as P
import hashlib, json, os, platform, re, subprocess, sys

work=P(os.environ['TMPDIR'])
rust=P(os.environ['RUST_TREE'])
engine=rust/'engine/core-engine'
laser=os.environ['LASER']
abi=work/'abi'
abi.mkdir(exist_ok=True)
commands=[]
def run(*args,cwd=None,negative=False):
    command=' '.join(map(str,args)).replace(laser,'laser').replace(str(work),'$TMPDIR')
    if rust!=P('.'):
        command=command.replace(str(rust),'$RUST_TREE')
    print(command,flush=True)
    commands.append(command)
    env=dict(os.environ)
    if args[:2]==(laser,'test') and sys.platform=='darwin':
        def sdk(flag):
            return subprocess.check_output(['xcrun','--sdk','macosx']+flag,text=True).strip()
        env.update(CCC_OVERRIDE_OPTIONS='#x-fuse-ld=lld',SDKROOT=sdk(['--show-sdk-path']),
                   PATH=str(P(sdk(['--find','clang'])).parent)+os.pathsep+env['PATH'])
    p=subprocess.run(args,cwd=cwd,env=env,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    if negative and p.returncode and 'FAIL test_ce_' in p.stdout: return p.stdout
    if negative or p.returncode: raise RuntimeError(command+'\n'+p.stdout[-3500:])
    return p.stdout

def harvest():
    src=(engine/'src/publisher.rs').read_text()
    start=src.index('    pub fn acknowledge(')
    method=src[start:src.index('\n    }',start)+6]
    (work/'method.rs').write_text('impl Publisher {\n'+method+'\n}\n')
    run('rustc','--edition=2021','-O','oracle/ack.rs','-o',work/'ack')
    return run(work/'ack')

def replays(rows):
    cases=[]
    for i,line in enumerate(rows.splitlines()):
        base,flight,s,g,r,status,b,f=line.split()
        cases.append(f"""
@export_abi
fn test_ce_publish_receipt_{i}() -> bool:
    var h: FixedArray[u64,6]=fixed_new()
    h[0]=1
    h[1]=1
    h[2]={max(int(flight),int(base))}
    h[3]={base}
    h[4]={flight}
    let result=ce_publish_ack(edit state:h.as_mut_slice(),session:{s},generation:{g},revision:{r})
    return result=={status} and h[3]=={b} and h[4]=={f}
""".replace("    ","\t"))
    return ''.join(cases)

def build_view(source):
    # One selected persistent owner per archive. Only the queue archive
    # exports the public scalar functions to avoid duplicate link symbols.
    view=work/'view.lsrk'
    view.write_text(source.replace('@export_abi\n',''))
    run(laser,'build',view,'--owner','CePublishView','--lean','--release',
        '--emit-abi',abi,'--static-lib',abi/'libview.a')

def build(source):
    src=work/'publish.lsrk'
    src.write_text(source)
    info={}
    for target in ['native64','wasm32']:
        flags=['--target='+target,'--lean']
        data=json.loads(run(laser,'verify',src,*flags,'--json'))
        assert data['ok'] and data['lean_certify_ok'] and data['verification_mode']=='lean4'
        n=data['lean_approved_sites']
        info[target]=dict(approved=n,residual=data['lean_total_sites']-n)
        out=['--emit-abi',abi,'--static-lib',abi/'libpublish.a'] if target=='native64' else ['-o',work/'publish.wasm']
        build_flags=['--owner','CePublishQueue','--lean'] if target=='native64' else flags
        run(laser,'build',src,*build_flags,'--release',*out)
        if target=='native64': build_view(source)
    return info

def source_code():
    # The owner build flattens sibling code. The lead's graph resolves
    # the same imports from join.list, including the drain back-reference.
    root=P(os.environ.get('CE_ENGINE_ROOT','..'))
    providers=[root/'types.lsrk',root/'shared/shown.lsrk',root/'shared/epochs.lsrk']
    providers.extend(root/'shared'/f'{name}.lsrk' for name in ['commands','services','visit_store','covered_slots'])
    providers.append(root/'routes/visits.lsrk')
    chunks=[p.read_text() for p in providers]
    for name,stop in [('cache','ce_routes_contains'),('routing','ce_routes_expire')]:
        provider=(root/'routes'/f'{name}.lsrk').read_text()
        chunks.append(provider[:provider.index('@export_abi\npub fn '+stop+'(')])
    state=(root/'state/state.lsrk').read_text()
    start=state.index('fn ce_publication_new(')
    chunks.append(state[start:state.index('\n\n',start)])
    chunks.extend(P(p).read_text() for p in P('oracle/standalone.list').read_text().splitlines())
    code='\n'.join(chunks)
    names=set(re.findall(r'^(?:pub )?(?:record|fn|sum|owner|const) (\w+)',code,re.M))
    for group in re.findall(r'^from "[^"]+" import (.+)',code,re.M):
        missing=set(group.split(', '))-names
        assert not missing, missing
    code=re.sub(r'^from "[^"]+" import .*\n','',code,flags=re.M)
    return re.sub(r'^pub fn ', 'fn ',code,flags=re.M)

def main():
    source=source_code()
    import pairs, mutations, deltas, audit, geometry
    copies=audit.vendor() if 'k' not in sys.argv else {}
    info=build(source) if "k" not in sys.argv else {}
    vectors=P('oracle/receipts.txt')
    if 'k' not in sys.argv:
        values=harvest()
        if 'bench' in sys.argv:
            import bench
            bench.bench(work,run)
            return bench.integrated(work,run,rust)
        if 'record' in sys.argv: (work/'receipts.txt').write_text(values)
        assert vectors.read_text()==values
        assert P('oracle/pairs.txt').read_text()==pairs.harvest(engine,work,run)
    tests=source+P('oracle/inspect.lsrk').read_text()+mutations.allocation_probes(source)+replays(vectors.read_text())+pairs.tests(P('oracle/pairs.txt').read_text())+deltas.tests()+geometry.tests()+pairs.matcher()+P('oracle/limits.lsrk').read_text()
    path=work/'tests.lsrk'
    path.write_text(tests)
    result=run(laser,'test',path)
    print(result[-250:])
    n,total=map(int,re.search(r'(\d+)/(\d+) passed',result).groups())
    assert n==total and n>0
    if 'k' in sys.argv: return
    wasm=work/'tests.wasm'
    run(laser,'build',path,'--lean','--target=wasm32','--release','-o',wasm)
    assert int(run('node','oracle/wasm_test.js',wasm))==n
    bad=work/'mutant.lsrk'
    packet,denied=mutations.generate(tests)
    bad.write_text(packet)
    failed=run(laser,'test',bad,negative=True)
    assert set(re.findall(r'FAIL (test_ce_\w+): pilot=Ok\(0\)',failed))==set(denied),failed[-2000:]
    subprocess.run([sys.executable,'-B','oracle/spans.py'],check=True)
    report=dict(base=copies,host=platform.platform(),compiler=run(laser,'--version').strip(),
        rustc=run('rustc','--version').strip(),exact3=os.environ['EXACT3_PIN'],
        sha256=hashlib.sha256(source.encode()).hexdigest(),
        rungs={1:info,2:dict(geometry=len(P("oracle/geometry.txt").read_text().splitlines()),tests=n,wasm=n,mutants=len(denied),faults=mutations.faults)},commands=commands)
    (work/'evidence.json').write_text(json.dumps(report,indent=2)+'\n')

    if 'unit' not in sys.argv:
        import integrate
        subprocess.run([sys.executable,'-B','oracle/overflow.py'],check=True)
        report['overflow']=json.loads((work/'overflow.json').read_text())
        subprocess.run([sys.executable,'-B','oracle/audit.py'],check=True)
        report['bypass']=json.loads((work/'bypass.json').read_text())['stock']
        results=integrate.check(rust,work,abi)
        report['site_controls']=json.loads((work/'sites-result.json').read_text())
        subprocess.run([sys.executable,'-B','oracle/entry_builds.py'],check=True)
        report['entry_builds']=json.loads((work/'entry-builds.json').read_text())
        subprocess.run([sys.executable,'-B','oracle/selector_faults.py'],check=True)
        report['selector_faults']=json.loads((work/'selector-faults.json').read_text())
        report['rungs'][3]=results
        (work/'evidence.json').write_text(json.dumps(report,indent=2)+'\n')
        subprocess.run([sys.executable,'-B','oracle/native.py'],check=True)
        native=json.loads((work/'native.json').read_text())
        assert native['sha256']==report['sha256']
        results.update({'native_'+name:item for name,item in native.items() if isinstance(item,dict)})
        results['native_flags']=native['flags']
        early=json.loads((work/'early-returns.json').read_text())
        report['early_returns']=early
        missing=set(report['site_controls']['operations'])-set(early)
        failures=integrate.regression_failures(results)+sorted(missing)
        results['passed']=results['equal'] and all(item['exit']==0 for item in results.values() if isinstance(item,dict))
        required=['stock','comparison','library','row_pairs','other_targets','oracle','dependent','ignored_pairs']
        valid=results['equal'] and not failures and all(results[name]['passed'] for name in required)
        report['regression_gate']=dict(passed=valid,unexpected=failures,
            stock_failure=results['stock_contract'].get('failed_targets',[]),
            controls_rejected=integrate.regression_controls(results))
        (work/'evidence.json').write_text(json.dumps(report,indent=2)+'\n')
        if not valid: raise SystemExit('Unexpected integration failures: '+', '.join(failures))
        if not results['passed']: print('No new failures. Stock and adapted contract both failed to compile. Rung 3 remains open.')

if __name__=='__main__': main()
