"""Run a group's source-derived Rust oracle, K replays and live ABI challenges."""
import csv, json, os, platform, re, runpy, shutil, subprocess, sys
from pathlib import Path
from test_reports import checked

here=Path.cwd()
name=here.name
root=here.parent
target=Path(os.environ['CARGO_TARGET_DIR']).resolve()
work=target/('apple-unit-'+name)
work.mkdir(parents=True,exist_ok=True)
laser=os.environ['LASER']
src=Path(os.environ['RUST_TREE']).resolve()
mode=sys.argv[1:] or []
report=dict(group=name,host=platform.platform(),compiler=os.environ['K_PIN'],
            rust_pin=os.environ['EXACT3_PIN'],commands=[])
archive='libapple_'+name+'.a'
def run(args,negative=False,cwd=work):
    args=list(map(str,args))
    env=os.environ.copy()
    if args[:2]==[laser,'test']: args+=['--native-timeout-ms','3600000']
    if args[:2]==[laser,'test'] and sys.platform=='darwin': env['CCC_OVERRIDE_OPTIONS']='x-fuse-ld=lld'
    p=subprocess.run(args,cwd=cwd,env=env,text=True,capture_output=True)
    command=' '.join(args).replace(laser,'$LASER').replace(str(root),'$APPLE').replace(str(target),'$CARGO_TARGET_DIR')
    report['commands'].append(dict(command=command,exit=p.returncode))
    if bool(p.returncode)!=negative:
        print(p.stderr[-1500:],p.stdout[-500:],file=sys.stderr)
        raise RuntimeError(command)
    if args[:2]==[laser,'test']:
        assert p.returncode in (0,1)
        return json.dumps(checked(p.stdout, [args[2]], negative))
    return p.stdout

def providers():
    files=[]
    for name in unit.get('providers',[]):
        copy=here/'vendor'/name
        assert copy.read_bytes()==(root.parent/name).read_bytes(),name
        # K permits a single indentation style per translation unit.
        files.append(re.sub(r'^(?:  )+',lambda m:'\t'*(len(m[0])//2),copy.read_text(),flags=re.M))
    if isinstance(unit.get('base'),str):
        import join
        directory=Path.cwd()
        try:
            os.chdir(root)
            snapshot=sorted(Path('../base/snapshot').glob('[0-9][0-9][0-9]'))[-1]
            assert Path('vendor/base/text.lsrk').read_bytes()==(snapshot/'text.lsrk').read_bytes()
            files.append(join.take('base/text',unit['base']))
        finally:os.chdir(directory)
    return ''.join(t+'\n' for t in files)

def source():
    return '\n'.join(p.read_text() for p in sorted(here.glob('*.lsrk')))+'\n'

def signatures(code):
    found={}
    for key,params,ret in re.findall(r'^pub fn (\w+)\((.*)\) -> (\w+):',code,re.M):
        assert key.startswith('apple_'+name+'_'),key
        found[key]=([tuple(s.split(': ')) for s in params.split(', ') if s],ret)
    return found

def literal(x): return str(x).lower()
def cases(vectors,code):
    sig=signatures(code)
    called=set()
    tests=[]
    driver=['fn main(){','let skip=std::env::args().nth(1).unwrap_or_default();']
    for ix,line in enumerate(vectors.splitlines()):
        fn,inputs,answer=json.loads(line)
        params,ty=sig[fn]
        assert len(params)==len(inputs),line
        called.add(fn)
        body=[]
        args=[]
        native=[]
        for (key,kind),x in zip(params,inputs):
            if kind=='Slice[u8]':
                value='b"'+''.join('\\x%02x'%i for i in x)+'"'
                rust=value
            elif kind.startswith('Slice['):
                n=max(len(x),1)
                item=kind[6:-1]
                body.append(f'var a_{key}: FixedArray[{item}, {n}]=fixed_new()')
                body.extend(f'a_{key}[{j}]={v}' for j,v in enumerate(x) if v)
                value=f'a_{key}.as_slice()'+('' if x else '.take(0)')
                rust='&'+str(x)
            else: value=rust=literal(x)
            args.append(key+': '+value)
            native.append(rust)
        body.append('return '+fn+'('+', '.join(args)+')=='+literal(answer))
        tests.append('@export_abi\npub fn test_apple_'+name+'_'+str(ix)+'() -> bool:\n\tfacets fuel\n\t'+'\n\t'.join(body))
        driver.append('assert_eq!(if skip=="'+fn+'" { '+('false' if ty=='bool' else '0')+' } else { k::'+fn+'('+','.join(native)+').unwrap() }, '+literal(answer)+', "case '+str(ix)+'");')
    assert called==set(sig),(called,set(sig)-called)
    driver.append('}')
    return '\n'.join(tests)+'\n','\n'.join(driver)+'\n',sorted(called)

def build(code):
    (work/'unit.lsrk').write_text(providers()+code)
    result=json.loads(run([laser,'build','unit.lsrk','--symbol-prefix','apple'+name+'_','--release','--lean',
                           '--emit-abi','./abi','--static-lib','./'+archive,'--json']))
    assert result['ok'] and result['verification_mode']=='lean4'
    report['lean']=dict(approved=result['lean_approved'],residual=result['lean_total']-result['lean_approved'])
    if os.environ.get('APPLE_LIBRARIES'):
        Path(os.environ['APPLE_LIBRARIES']).write_text(str(work/archive)+'\n')

def challenge(code,tests):
    mutations=unit['faults']
    # Each mutant gets all the matching replay cases, with its own symbol set.
    # A rejected compiler input or a timeout is never counted as a false case.
    parts=[]
    expected=[]
    for i,(before,after,fn) in enumerate(mutations):
        assert code.count(before)==1,before
        rows=[t for t in tests.split('@export_abi\n')[1:] if 'return '+fn+'(' in t]
        assert rows,fn
        prefix=f'apple_seed{i}_'
        expected.append('test_'+prefix)
        parts.append((code.replace(before,after)+'\n'+'\n'.join(rows)).replace('apple_',prefix).replace('@export_abi\n',''))
    (work/'faults.lsrk').write_text(providers()+'\n'.join(parts))
    result=json.loads(run([laser,'test','faults.lsrk','--json'],negative=True))
    assert result['fuel_exhausted']==0
    failed=[r['test'] for r in result['failures']]
    assert all(any(n.startswith(prefix) for n in failed) for prefix in expected),failed[:10]
    report['seeds']=dict(refused=len(expected),failed_cases=result['failed'])

def exercise():
    code=source()
    build(code)
    if 'supplement' in unit:
        report['controller']=unit['supplement'](work,src,mode)
        if os.environ.get('APPLE_LIBRARIES'):
            with Path(os.environ['APPLE_LIBRARIES']).open('a') as manifest:
                manifest.write(str(work/'control/libapple_control.a')+'\n')
    if mode==['build']:return
    report['rustc']=run(['rustc','--version']).strip()
    path=here/'oracle/vectors.txt'
    oracle=unit['oracle'](src/'apple')
    (work/'stock.rs').write_text((root/'oracle/vectors_prelude.rs').read_text()+oracle)
    run(['rustc','--edition=2021','-O','stock.rs','-o','stock'])
    rows=run(['./stock'])
    if mode==['refresh']:path.write_text(rows)
    assert rows==path.read_text(), 'oracle drift in '+name
    report['vectors']=len(rows.splitlines())
    tests,driver,entries=cases(rows,code)
    (work/'exercise.lsrk').write_text(providers()+code+tests)
    result=json.loads(run([laser,'test','exercise.lsrk','--json']))
    assert result['passed']==report['vectors'] and result['ok'] and result['fuel_exhausted']==0
    assert set(result['arms'])=={'native-o3','native-asan-ubsan','pilot'}
    report['native']=result
    run([laser,'build','exercise.lsrk','--target=wasm32','--release','--lean','-o','unit.wasm'])
    report['wasm']=int(run(['node',root/'oracle/wasm.js','unit.wasm']))
    assert report['wasm']==report['vectors']
    prefix='#[allow(dead_code,unused_imports)] #[path="abi/unit.rs"] mod k;\n'
    (work/'driver.rs').write_text(prefix+driver)
    run(['rustc','--edition=2021','-O','driver.rs','-Lnative=.','-lstatic=apple_'+name,'-o','driver'])
    run(['./driver'])
    report['bypasses']=[]
    for entry in entries:
        run(['./driver',entry],negative=True)
        report['bypasses'].append(entry)
    if 'generate' in unit:
        (work/'million.rs').write_text(prefix+unit['generate'](src/'apple'))
        run(['rustc','--edition=2021','-O','million.rs','-Lnative=.','-lstatic=apple_'+name,'-o','million'])
        report['generated']=json.loads(run(['./million']))
        assert min(report['generated'].values())>=1000000
        if 'generated_bypass' in unit:
            run(['./million',unit['generated_bypass']],negative=True)
            report['bypasses'].append(unit['generated_bypass'])
    challenge(code,tests)
    (here/'evidence.json').write_text(json.dumps(report,indent=2)+'\n')
    print(name,report['vectors'],'vectors',len(entries),'bypasses',report['seeds']['refused'],'seeds',flush=True)

def mutate():
    stage=work/'mutation_source'
    if stage.exists():shutil.rmtree(stage)
    stage.mkdir()
    for p in here.glob('*.lsrk'): shutil.copyfile(p,stage/p.name)
    tests,_,_=cases((here/'oracle/vectors.txt').read_text(),source())
    (stage/'providers.inc').write_text(providers())
    (stage/'tests.inc').write_text(tests)
    shutil.copyfile(root/'oracle/wasm.js',stage/'wasm.js')
    (stage/'replay.py').write_text('''from pathlib import Path
import subprocess,os
src='\\\\n'.join(p.read_text() for p in sorted(Path('.').glob('*.lsrk')) if p.name!='check.lsrk')
Path('check.lsrk').write_text(Path('providers.inc').read_text()+src+'\\\\n'+Path('tests.inc').read_text())
subprocess.run([os.environ['LASER'],'build','check.lsrk','--target=wasm32','--release','--lean','-o','check.wasm'],check=True)
subprocess.run(['node','wasm.js','check.wasm'],check=True)
'''.replace('\\\\n','\\n'))
    counts=[]
    for p in sorted(here.glob('*.lsrk')):
        dest=work/(p.stem+'.tsv')
        dest.unlink(missing_ok=True)
        args=['kmutate',p.name,'--root','.','--run','python3 -B replay.py','--max','12','--seed','1',
              '--jobs','1','--timeout','90','--out',str(dest)]
        result=subprocess.run(args,cwd=stage)
        assert result.returncode in (0,1) and dest.exists()
        counts.extend(csv.DictReader(dest.open(),delimiter='\t'))
    assert counts
    with (here/'oracle/mutations.tsv').open('w') as f:
        w=csv.DictWriter(f,list(counts[0]),delimiter='\t',lineterminator='\n')
        w.writeheader()
        w.writerows(counts)
    allowed=here/'mutation-survivors.tsv'
    same=set()
    def key(r):return tuple(r[k] for k in ('file','line','was','became'))
    if allowed.exists():
        same={key(r) for r in csv.DictReader(allowed.open(),delimiter='\t') if r.get('reason')}
    assert all(r['result']=='refused' or (r['result']=='SURVIVED' and key(r) in same) for r in counts)

if __name__=='__main__':
    unit=runpy.run_path(str(here/'oracle/unit.py'))
    if mode==['mutate']:mutate()
    else:
        assert mode in ([],['build'],['refresh'])
        exercise()
