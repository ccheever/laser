import hashlib, json, os, platform, random, re, shlex, shutil, statistics, subprocess, sys
from pathlib import Path
from checked import checked

env = os.environ
work = Path(env['TMPDIR'])
laser = env['LASER']
mode = sys.argv[1] if len(sys.argv)>1 else 'check'
report = dict(host=platform.platform(), compiler_pin=env['K_PIN'], failures=[])
stage = report['rung1'] = dict(commands=[])

def run(*args, reject=False, **kwargs):
    cmd = shlex.join(list(map(str,args))).replace(str(work),'$TMPDIR').replace(laser,'$LASER')
    stage['commands'].append(cmd)
    p = subprocess.run(args, capture_output=True, text=True, **kwargs)
    if bool(p.returncode)!=bool(reject) or (isinstance(reject,str) and reject not in p.stderr):
        if 'arm64e.x1' in p.stderr:
            print('Set SDKROOT to an installed macOS 26 SDK and rerun check.sh.',file=sys.stderr)
        raise RuntimeError(cmd+'\n'+p.stdout[-3000:]+p.stderr[-3000:])
    return p.stdout

def literal(data):
    return 'b"'+''.join(chr(x) if 32<=x<127 and x not in (34,92) else f'\\x{x:02x}' for x in data)+'"'

def fields():
    root = Path(env['RUST_TREE'])
    report.update(rust_pin=env['EXACT3_PIN'],rustc=run('rustc','--version').strip())
    assert report['rustc'].split()[1] in (root/'rust-toolchain.toml').read_text()
    code = (root/'web/src/viewport_topology.rs').read_text()
    decl = work/'field.rs'
    decl.write_text(code[code.index('#[derive'):code.index('pub(super) struct Watches')])
    names = work/'names'
    inputs = re.findall(r'Self::\w+ => "(\w+)"',decl.read_text())[:6]
    for test in ['viewport','viewport_copies']:
        inputs.extend(re.findall(r'"(\w+)"',(root/f'web/tests/{test}.rs').read_text()))
    names.write_text('\n'.join(dict.fromkeys(inputs)))
    binary=work/'fields'
    flags=['--cfg','bench','-L',work,'-lstatic=viewport'] if mode=='bench' else []
    run('rustc','--edition=2021','-O','oracle/fields.rs',*flags,'-o',binary,
        env=dict(env,FIELD_SOURCE=str(decl),FIELD_NAMES=str(names),ABI=str(work/'viewport.rs')))
    if mode=='bench':
        pairs=[list(map(int,row.split())) for row in run(binary,'bench').splitlines()]
        rng=random.Random(1879)
        def summary(a):
            boot=sorted(statistics.median(rng.choices(a,k=len(a))) for _ in range(4000))
            return [statistics.median(a),boot[100],boot[-101]]
        data=dict(columns='calls input_bytes rust_ns k_ns control_ns',raw=pairs,
                  delta_ns=summary([(k-r)/n for n,_,r,k,c in pairs]),
                  noise_ns=summary([(c-r)/n for n,_,r,k,c in pairs]))
        print(json.dumps(data))
        Path('baseline.json').write_text(json.dumps(data,indent=2)+'\n')
        return
    output=run(binary)
    if mode=='harvest': Path('oracle/fields.tsv').write_text(output)
    assert output==Path('oracle/fields.tsv').read_text()

def field_tests():
    lines=['pub fn test_web_viewport_fields() -> bool:','\tfacets fuel']
    for row in Path('oracle/fields.tsv').read_text().splitlines():
        data,tag=row.split('\t')
        lines.append(f'\tif web_viewport_field({literal(bytes.fromhex(data))})!={tag}: return false')
    stage['names']=len(lines)-2
    return '\n'.join(lines+['\treturn true\n'])

def main():
    global stage
    if mode not in ['k','check','bench','vectors','harvest','mutations']:
        raise SystemExit('usage: ./check.sh [k|bench|vectors|harvest|mutations]')
    report['compiler']=run(laser,'--version').strip()
    assert 'git='+env['K_PIN'] in report['compiler']
    if platform.system()=='Darwin':
        report['sdk']=Path(env.get('SDKROOT') or run('xcrun','--sdk','macosx','--show-sdk-path').strip()).name
    from snapshot import snapshot
    stage['private_dependencies']=snapshot()
    snap=sorted(Path('../../base/snapshot').glob('[0-9]*'))[-1]
    stage['base_files']={}
    for path in sorted(Path('vendor').glob('**/base/**/*.lsrk')):
        stage['base_files'][str(path)]=snap.name
        print(path,snap.name,flush=True)
        rel=path.parts[path.parts.index('base')+1:]
        assert path.read_bytes()==snap.joinpath(*rel).read_bytes(),path
    for path in Path('vendor/base').glob('*.lsrk'):
        shutil.copy(path,work)
    for path in list(Path('vendor/contract').glob('*.lsrk'))+[Path('oracle/vendor/web/sanitize/sanitize.lsrk'),Path('../types.lsrk')]:
        shutil.copy(path,work)
    from stage import stage as stage_number
    stage['number']=stage_number(work)
    from fingerprint import verified
    previous=verified(work)
    report['cached_faults']=dict(source=previous['source'],compiler=previous['compiler'],
        record=hashlib.sha256(Path('oracle/audit/round2/record.json').read_bytes()).hexdigest(),
        checked_inputs=len(previous['files']),original_inputs=previous['original_inputs'])
    print('Verified recorded fault trials',report['cached_faults'],flush=True)
    if mode=='mutations':
        from samples import samples
        print(samples(json.loads(Path('oracle/audit.json').read_text())))
        return
    src=work/'viewport.lsrk'
    paths=Path('order').read_text().splitlines()
    assert sorted(paths)==sorted(p.name for p in Path('.').glob('*.lsrk'))
    body='\n'.join(Path(p).read_text() for p in paths)
    declarations=re.findall(r'(?m)^(?:pub )?(?:fn|const|record|sum|owner) +(\w+)',body)
    assert len(declarations)==len(set(declarations)), 'duplicate declaration in viewport join'
    stage['declarations']=len(declarations)
    stage['sha256']=hashlib.sha256(body.encode()).hexdigest()
    stage['base']=snap.name
    src.write_text(body)
    for target in ['native64','wasm32']:
        r=json.loads(run(laser,'verify',src,'--lean','--target='+target,'--json'))
        assert r['ok'] and r['lean_certify_ok']
        n=r['lean_approved_sites']
        stage[target]=dict(approved=n,residual=r['lean_total_sites']-n)
    run(laser,'build',src,'--release','--lean','--emit-abi',work,'--static-lib',work/'libviewport.a')
    run(laser,'build',src,'--release','--lean','--target=wasm32','-o',work/'viewport.wasm')
    stage=report['rung2']=dict(commands=[])
    from harvest import extra
    if mode!='k':
        fields()
        data=extra(Path(env['RUST_TREE']),work,run)
        if mode=='harvest': Path('oracle/boundaries.jsonl').write_text(data)
        assert data==Path('oracle/boundaries.jsonl').read_text()
    if mode=='bench': return
    test=work/'replay.lsrk'
    from replay import cases
    if mode in ('check','harvest'):
        from dependencies import build
        stage['dependencies']=build(work)
    if mode=='harvest':
        from integration import capture
        from harvest import select
        result=capture(work)
        if result['failed_tests']!=['viewport_bytes_and_seeded_growth'] and result['failed']: raise RuntimeError(result)
        Path('oracle/vectors.jsonl').write_text(select(work/'capture.jsonl'))
        return
    rows=[json.loads(x) for name in ('vectors','boundaries','color','guards','comparisons') for x in Path('oracle/'+name+'.jsonl').read_text().splitlines()]
    stage['vectors']=len(rows)
    stage['refusals']=sum('Err' in r[-1] for r in rows)
    private=Path('oracle/private.lsrk').read_text()+'\n'+Path('oracle/seam_tests.lsrk').read_text()+'\n'+Path('oracle/parts_tests.lsrk').read_text()+'\n'+Path('oracle/round2_regressions.lsrk').read_text()
    test.write_text(body+'\n'+field_tests()+private+'\n'+cases(rows,literal))
    r=json.loads(run(laser,'test',test,'--pilot-fuel','200000000','--native-timeout-ms','3600000','--json'))
    r=checked(r,test)
    print(r,flush=True)
    assert r['ok'] and r['arms']==['native-o3','native-asan-ubsan','pilot']
    assert r['passed']==len(rows)+1+private.count('pub fn test_')
    stage.update(passed=r['passed'],arms=r['arms'])
    stage['wasm']=json.loads(run('node','oracle/wasm.mjs',work/'viewport.wasm'))
    stage['pointer_guards']=previous['pointer_guards']
    pointer=json.loads(run('node','oracle/wasm.mjs',work/'viewport.wasm','0','pointer'))
    assert pointer==stage['pointer_guards']['control']
    print('Pointer guard control',pointer,flush=True)
    if mode=='k':
        from fixture import replay
        print(replay(work,offline=True))
        return
    from harvest import generated
    stage["generated"]=generated(work,run)
    print('Generated',stage['generated'],flush=True)
    from driver import native
    stage['bypass']=native(work,run,rows)
    print('Bypass',stage['bypass'],flush=True)
    if mode=='vectors': return
    from integration import stock,capture,integrated,ignored,repeated
    from release import check as release
    stage['release']=release(work)
    print('Release',stage['release']['cases'],stage['release']['selected'],flush=True)
    stage['stock']=stock(work)
    from concurrent.futures import ThreadPoolExecutor
    from stock_failures import compare as stock_web
    worker=ThreadPoolExecutor(max_workers=1)
    reference=worker.submit(stock_web,work)
    stage['capture']=capture(work)
    from fixture import replay
    fixture=repeated(work,trace=True)
    if fixture.get('passed'):
        stage['fixture']=replay(work)
    else:
        stage['fixture']=fixture
        report['failures'].append('repeated capture')
    print('repeated fixture',stage['fixture'],flush=True)
    if not stage['capture']['identical']: report['failures'].append('capture differs from committed vectors')
    stage['mutations']=previous['mutations']
    tags=json.loads(Path('oracle/refusal-faults.json').read_text())
    assert tags['sha256']==report['rung1']['sha256']
    assert tags['faults'] and all(t[-1]=='refused' for t in tags['faults'])
    stage['tag_changes_refused']=len(tags['faults'])
    from recheck import replay as audit_replay
    stage['audit']=audit_replay(work/'recheck',[])
    stage=report['rung3']=integrated(work)
    stage['control']=ignored(work)
    stage['repeated']=repeated(work)
    report['rung2']['stock']['web']=reference.result()
    worker.shutdown()
    for key in ('control','repeated'):
        if stage[key]['exit'] or not stage[key].get('passed'): report['failures'].append(key)
    required={str(i) for i in [0,1,2,3,4,5,14,15,16,17,18,19,20,21]}
    def missing(counts):
        return sorted(op for op in required if counts.get(op,0)<1)
    calls=stage['observed']
    if missing(calls): report['failures'].append('missing K calls '+str(missing(calls)))
    else:
        for op in required:
            assert missing({**calls,op:0})==[op]
        stage['required_operations']=sorted(map(int,required))
    from compare import main as compare
    compare(report)
    if report['failures']: raise RuntimeError(', '.join(report['failures']))

try:
    main()
except Exception as e:
    report['failures'].append(str(e))
    raise
finally:
    if mode in ('check','vectors'): Path('evidence.json' if mode=='check' else work/'vectors.json').write_text(json.dumps(report,indent=2)+'\n')
