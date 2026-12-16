"""Replay committed data without a Rust tree, then independently rebuild its oracle."""
import csv
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import statistics
import subprocess
import sys
import tempfile

env = os.environ
laser = env['LASER']
work = Path(tempfile.mkdtemp(prefix='vfy-',dir=env['TMPDIR'])).resolve()
program = work/'verifier.lsrk'
tests = work/'replay.lsrk'
vector_file = Path('oracle/vectors.jsonl')
from replay import join
from integrate import integrated, describe
from mutations import scroll_fault

def command(*args):
    return subprocess.check_output(args,text=True).strip()

def run_json(*args):
    r=subprocess.run([laser,*args,'--json'],capture_output=True,text=True)
    if r.returncode:
        raise RuntimeError((r.stderr+r.stdout)[-3000:])
    result=json.loads(r.stdout)
    assert result['ok'],result
    return result

def build(path,wasm):
    args = ['--target=wasm32','-o',work/'verify.wasm'] if wasm else [
        '--emit-abi',work/'abi','--static-lib',work/'libvfy.a']
    r = run_json('build',path,'--release','--lean',*args)
    assert r['verification_mode']=='lean4' and r['lean_approved']>0
    return {k:r[k] for k in ('lean_approved','lean_total','checks_emitted','verification_mode')}

def test():
    r = run_json('test',tests)
    assert r['passed']>0 and not r['failed'] and not r['fuel_exhausted']
    assert set(r['arms'])=={'native-o3','native-asan-ubsan','pilot'}
    return {k:r[k] for k in ('passed','failed','fuel_exhausted','arms')}

private_groups={'lib','walk','urls','served','facts','properties','replay','call_failures','requests','failure_replay','authored','call_ordering','results'}

def compare():
    groups={'lib':'lib','walk':'walk','urls':'urls','served':'served','facts':'facts','properties':'properties','results':'results','call_ordering':'call_ordering','authored':'authored','failure_replay':'failure_replay','requests':'requests','call_failures':'call_failures','replay':'replay','orbit':'orbit','symmetry':'symmetry','world':'world','key':'key','child':'child','seed':'seed','failure_view':'failure_view','reference': None, 'scan': 'scan', 'index':'index', 'inventory':'inventory','scene':'scene'}
    observed={}
    for key,mode in groups.items():
        args = [work/'reference'] if mode is None else [work/('private' if key in private_groups else 'extended'),mode]
        run=subprocess.run(args,capture_output=True)
        assert run.returncode==0,(key,run.stderr.decode()[-2000:])
        file=vector_file if mode is None else Path(f'oracle/{mode}.jsonl')
        assert run.stdout==file.read_bytes(),f'{key} vectors differ'
        observed[key]=run.stderr.decode().strip()
        if key=='walk':
            observed[key]='\n'.join(x for x in observed[key].splitlines() if x.startswith(('walk ','apple-gestures ','exact-state budget=')))
            assert 'gestures' in observed[key]
        if key=='seed':
            observed[key]=observed[key].splitlines()[-1]
            assert observed[key]=='seed 2 restored panics in 6 launches'
        print(key,observed[key],flush=True)
    entries={'lib':['pattern','verify','verify_text'],'walk':['next','walk_key','walk','walk_text'],'urls':['url','url_text','url_part'],'served':['serve','wire','serve_text'],'facts':['fact','termination','fact_text'],'properties':['written','eval','prop','value_text','prop_text'],'results':['results','result_claim','sample','packet','result_text'],'call_ordering':['ordering','order_root','order_text'],'authored':['schedule','authored','issued','author_text'],'failure_replay':['admit','witness_text','contract'],'requests':['request','refused','work_field','request_claim','reason_order','request_text'],'call_failures':['call_probe','call_text'],'replay':['step','directory','replay','record_input','viewport','replay_error','drive'],'orbit':['orbit','orbit_scope'],'symmetry':['sym_visit','sym_event','eligible','reason'],'world':['history','target_page','pending','provider','same_call','world_text','settle','outstanding','process'],'key':['schema','hash','visible','route','read_order','depth','control','key_text','image','state'],'child':['journal_io','child','child_text','previous','input','record','noted','journal'],'seed':['seed','seed_answer'],'failure_view':['target','guard','witness','release','read'], 'scene':['passed','ancestor','pointer','modal','focus','cover','interactive','scroll','message'],
             'reference':['canonical','tag','transfer','hash_page'],'scan':['scan','scan_window'],'index':['index','rehash'],
             'inventory':['root','entry','order','static_class','inventory','visit','merge_paths']}
    skipped=[]
    for key,names in entries.items():
        args=[work/'reference_skip'] if key=='reference' else [work/('private_skip' if key in private_groups else 'extended_skip'),key]
        for name in names:
            entry='vfy_'+name
            r=subprocess.run(args,env=dict(env,VFY_SKIP=entry),capture_output=True,timeout=60)
            assert r.returncode!=0 and b'panicked' in r.stderr and ('K bypass '+entry).encode() in r.stderr,entry
            skipped.append(entry)
    assert set(skipped)==set(re.findall(r'@export_abi\npub fn (vfy_\w+)',program.read_text()))
    observed['projection_controls']=challenge()
    observed['wide']=command(work/'reference','wide')
    print(observed['wide'],flush=True)
    subprocess.run([work/'integrated','verify'],check=True)
    observed['integrated']='two normalized receipts compared through the full adapter'
    return observed,skipped

def challenge():
    honest=work/'reference_skip'
    discard=work/'reference_discard'
    for binary in [honest,discard]:
        subprocess.run([binary,'challenge'],check=True)
        assert subprocess.check_output([binary])==vector_file.read_bytes()
    controls=[]
    for field in ('digest','bytes'):
        settings=dict(env,VFY_CORRUPT=field)
        def run(*args):
            r=subprocess.run(args,env=settings,capture_output=True)
            assert ('changed K '+field).encode() in r.stderr
            return r
        assert run(honest,'challenge').returncode==0
        negative=run(discard,'challenge')
        assert negative.returncode and b'adapter did not forward K output' in negative.stderr
        bad=run(honest)
        assert bad.returncode and b'assertion' in bad.stderr
        controls.append(field)
    return dict(corruption_refused=controls,discard_refused=controls)

def benchmark():
    run = subprocess.run([work/'reference','bench'],text=True,capture_output=True,check=True)
    scene = subprocess.run([work/'extended','bench'],text=True,capture_output=True,check=True)
    private = subprocess.run([work/'private','bench'],text=True,capture_output=True,check=True)
    whole = subprocess.run([work/'integrated','bench'],text=True,capture_output=True,check=True)
    raw={}
    for line in (run.stdout+scene.stdout+private.stdout+whole.stdout).splitlines():
        key,*row=line.split()
        raw.setdefault(key,[]).append(list(map(int,row)))
    data = dict(columns=['rust_ns','k_ns','rust_control_ns'],memory=(run.stderr+scene.stderr+private.stderr).splitlines(),
                compiler=env['K_PIN'],rustc=command('rustc','--version'),host=platform.platform())
    # Separate processes share the same executable and differ only in
    # the implementation selected for these two bounded verification runs.
    data['peak_rss_bytes']={}
    for name in ('rust','k'):
        proc=subprocess.Popen([work/'integrated',name])
        _,status,usage=os.wait4(proc.pid,0)
        proc.returncode=os.waitstatus_to_exitcode(status)
        assert proc.returncode==0
        data['peak_rss_bytes'][name]=usage.ru_maxrss*(1 if sys.platform=='darwin' else 1024)
    for name,rows in raw.items():
        delta = sorted(100*(k/r-1) for r,k,_ in rows)
        data[name] = dict(pairs=rows,median_percent=statistics.median(delta),
                    interval_percent=[delta[5],delta[15]],
                    control_percent=statistics.median(100*(c/r-1) for r,_,c in rows))
    print(json.dumps(data,indent=2))
    Path('bench.json').write_text(json.dumps(data,indent=2)+'\n')

def stock_macos():
    args=['cargo','test','--offline','--locked','-p','exact-cli','--test','table','--','macos_']
    settings=dict(env,EXACT_SESSION_TEST_PREBUILT='1',RUST_TEST_THREADS='2')
    if env.get('VFY_ORACLE_TARGET_DIR'):
        settings['CARGO_TARGET_DIR']=env['VFY_ORACLE_TARGET_DIR']
    log=work/'stock-macos.log'
    with log.open('w') as stream:
        status=subprocess.call(args,cwd=env['RUST_TREE'],env=settings,stdout=stream,stderr=subprocess.STDOUT)
    result=describe(log,status)
    assert result['passed']+result['failed']>0,log
    return {' '.join(args):result}

def main(mode):
    if mode not in ('bench','check','replay','differential'):
        raise SystemExit('usage: ./check.sh [bench|differential|replay]')
    n = join(program,tests,sys.argv[2] if mode=='replay' and len(sys.argv)>2 else None)
    if mode=='replay':
        print(test())
        return
    native=build(program,False)
    identity=dict(compiler=env['K_PIN'],rust_pin=env['EXACT3_PIN'],rustc=command('rustc','--version'),
                  host=platform.platform(),source_sha256=hashlib.sha256(program.read_bytes()).hexdigest(),
                  native_sha256=hashlib.sha256((work/'libvfy.a').read_bytes()).hexdigest())
    (work/'build.json').write_text(json.dumps(identity))
    print('K workspace',work,flush=True)
    if mode=='bench':
        subprocess.run(['python3','oracle/cargo.py',work],check=True)
        benchmark()
        return
    results=test()
    wasm=build(program,True)
    build(tests,True)
    count=int(command('node','oracle/wasm.js',work/'verify.wasm'))
    assert count==results['passed']
    subprocess.run(['python3','oracle/cargo.py',work],check=True)
    observed,skipped=compare()
    print('Rust vectors',n,flush=True)
    scroll=scroll_fault(work)
    old=tests.read_text()
    tests.write_text(old.replace('if force:', 'if true:',1))
    mutant=subprocess.run([laser,'test',tests,'--json'],capture_output=True,text=True)
    assert mutant.returncode and json.loads(mutant.stdout)['failed']>0,mutant.stdout[:300]
    tests.write_text(old)
    rows=list(csv.DictReader(open('coverage.csv')))
    tree=Path(env['RUST_TREE'])
    files={str(p.relative_to(tree)) for folder in ['src','tests']
           for p in (tree/'session/verify'/folder).rglob('*.rs')
           if next(d for d in p.parents if (d/'Cargo.toml').exists())==tree/'session/verify'}
    assert len(rows)==len(files) and files=={r['rust_path'] for r in rows}
    for row in rows:
        assert len((tree/row['rust_path']).read_bytes().splitlines())==int(row['rust_lines'])
    fixture_source=(tree/'session/verify/tests/s4_protocol_validate_scene.rs').read_text()
    for fixture in ['clean','occluded']:
        text=fixture_source.split('let '+fixture+'_src = r#"')[1].split('"#;')[0]
        assert text==Path('oracle/fixtures',fixture+'.contract').read_text()
    evidence=dict(**identity,
                  rung1={'laser build --release --lean':native,'laser build --target=wasm32 --release --lean':wasm},
                  rung2={'laser test':results,'node oracle/wasm.js':count,
                         'python3 oracle/cargo.py + reference':n,'extended':observed,'bypasses_refused':skipped,'forced_digest_mutant_refused':True,'scroll_mutant':scroll},rung3=None)
    # Start the live sweep while Cargo builds. Keep the paired timings
    # separate from the sweep. A runner failure never earns a refusal.
    mutation_log=(work/'mutations.log').open('w')
    sweep=subprocess.Popen([sys.executable,'oracle/mutations.py',work],
                           stdout=mutation_log,stderr=subprocess.STDOUT)
    extra={}
    if mode=='check':
        control=stock_macos()
        reports=integrated(work)
        evidence['rung3']=reports
        evidence['stock_macos']=control
        hourly=env.get('VFY_HOURLY','0')
        assert hourly in ('0','1','debug','release')
        if hourly!='0' and len(reports)==3:
            for profile in (['debug','release'] if hourly=='1' else [hourly]):
                print('Testing ignored cases',profile,flush=True)
                run=subprocess.run(['python3','oracle/hourly.py',work,profile],capture_output=True,text=True)
                print(run.stderr,file=sys.stderr,flush=True)
                extra.update(json.loads(run.stdout))
            evidence['ignored_suites']=extra
    print('Awaiting live mutation results',work/'mutations.log',flush=True)
    assert sweep.wait()==0,work/'mutations.log'
    mutation_log.close()
    results=json.loads((work/'mutations.json').read_text())
    assert set(results)==set(n)
    for key,result in results.items():
        assert hashlib.sha256(Path(result['file']).read_bytes()).hexdigest()==result['sha256']
    evidence['rung2']['kmutate']=results
    if env.get('VFY_BENCH')=='1':
        benchmark()
    print('Live mutations refused',sum(r['refused'] for r in results.values()),flush=True)
    Path('evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
    if mode=='check':
        if len(reports)==3:
            cli=list(reports.values())[-1]
            stock=next(iter(control.values()))
            for field in ('passed_tests','failures'):
                assert set(stock[field])<=set(cli[field]),'stock macOS outcome differs'
        if len(reports)!=3 or any(r['exit'] for r in [*reports.values(),*extra.values()]):
            raise SystemExit("Integration failed. See evidence.json and logs under "+str(work))

main(sys.argv[1] if len(sys.argv)>1 else 'check')
