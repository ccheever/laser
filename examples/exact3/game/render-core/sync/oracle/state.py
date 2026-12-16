"""One small assembly per state owner. Each has its own vectors and sweep."""
import csv, hashlib, json, os, re, subprocess, sys, tempfile
from pathlib import Path
import session

group=session.group
root=group.parent
oracle=group/'oracle'
state=group/'state'
target=Path(os.environ['CARGO_TARGET_DIR'])
sys.path.insert(0,str(root/'oracle'))
from test_report import OPTIONS,validate

def units():
    return [Path(name).stem for name in (state/'sources.order').read_text().split()]

def stage(name):
    body=(state/(name+'.lsrk')).read_text()
    prefix=''
    # Assemble dependencies straight from the published modules. Functions
    # in an owner translation unit have internal linkage.
    for path,names in re.findall(r'^from "(\w+.lsrk)" import (.+)$',body,re.M):
        source=((root if path=='types.lsrk' else root/'shared')/path).read_text()
        for item in names.split(', '):
            assert re.search(r'^pub (record|fn) '+item+r'\b',source,re.M),item
        if ',' in names:
            prefix+=source.replace('@export_abi\n','').replace('pub fn ','fn ')+'\n'
        else:
            prefix+=re.search('^pub record '+names+r':\n(?:\t[^\n]*\n)+',source,re.M)[0]+'\n'
    body=re.sub(r'^from .*\n','',body,flags=re.M)
    return {'prefix':prefix,'mutant.lsrk':body,
            'suffix':(oracle/'state'/(name+'_test.lsrk')).read_text(),
            'wasm.js':(root/'oracle/schedule/wasm.js').read_text(),
            'state_trial.py':(oracle/'state_trial.py').read_text()}

def sha(s):
    return hashlib.sha256(s.encode()).hexdigest()

def workdir(name):
    return Path(tempfile.mkdtemp(prefix='sync-'+name+'.',dir=target))

def compile_owner(name,path,trace):
    parts=stage(name)
    source=parts['prefix']+parts['mutant.lsrk']
    entry=re.search(r'^owner (\w+):',source,re.M)[1]
    (path/(name+'.lsrk')).write_text(source)
    cmd=[session.laser,'build',name+'.lsrk','--release','--lean','--owner',entry,
         '--emit-abi','bindings','--static-lib','lib'+name+'.a']
    subprocess.run(cmd,cwd=path,check=True)
    binding=path/'bindings'/(name+'.rs')
    if trace:
        binding=session.witness(binding,name,source)
    return source,binding

def install(src):
    for name in units():
        work=workdir(name)
        source,binding=compile_owner(name,work,bool(os.getenv('RC_SYNC_TRACE')))
        crate='rc_'+name+'_'+sha(source+binding.read_text())[:16]
        out=target/'rc-ffi'/('lib'+crate+'.rlib')
        subprocess.run(['rustc','--edition=2021','-O','--crate-name',crate,'--crate-type=rlib',
                        str(binding),'-Lnative=.','-lstatic='+name,'-o',out],cwd=work,check=True)
        with (src/'renderer.rs').open('a') as f:
            f.write(f'\nextern crate {crate} as {name}_host;\n')

def sweep(name,record):
    parts=stage(name)
    hashes={k:sha(v) for k,v in parts.items()}
    hashes['source']=sha((state/(name+'.lsrk')).read_text())
    out=oracle/'sweeps'/(name+'.tsv')
    meta=out.with_suffix('.json')
    if record:
        work=workdir(name)
        for file,data in parts.items():
            (work/file).write_text(data)
        run='if test -f "$LANE_ROOT/lane-env.sh"; then . "$LANE_ROOT/lane-env.sh"; fi; python3 state_trial.py '
        result=subprocess.run(['kmutate','mutant.lsrk','--root','.', '--max','40','--jobs','2',
            '--timeout','20','--fast',run+'fast','--run',run+'full','--out',str(out)],
            cwd=work,env=dict(os.environ,TMPDIR=str(target)))
        assert result.returncode in [0,1] and out.is_file()
        meta.write_text(json.dumps(dict(hashes=hashes,compiler=os.environ['K_PIN'],log=sha(out.read_text())),
                                   indent=2,sort_keys=True)+'\n')
    report=json.loads(meta.read_text())
    assert report['compiler']==os.environ['K_PIN'] and report['hashes']==hashes and report['log']==sha(out.read_text()),name
    rows=list(csv.DictReader(out.open(),delimiter='\t'))
    assert 0<len(rows)<=40
    survivors=[r for r in rows if r['result']!='refused']
    reasons={(r['file'],r['line'],r['was'],r['became']) for r in csv.DictReader((group/'mutation-survivors.tsv').open(),delimiter='\t') if r['reason']}
    for r in survivors:
        assert r['result']=='SURVIVED' and ('state/'+name+'.lsrk',r['line'],r['was'],r['became']) in reasons,r
    return dict(refused=len(rows)-len(survivors),equivalent=len(survivors),compiler=report['compiler'])

def check(name,n):
    work=workdir(name)
    print('State replay',name,work,flush=True)
    src,binding=compile_owner(name,work,False)
    def run(*args):
        return subprocess.check_output(args,cwd=work,text=True)
    (work/'tests.lsrk').write_text(src+'\n'+stage(name)['suffix'])
    native=validate(run(session.laser,'test','tests.lsrk',*OPTIONS),'tests.lsrk')
    report=dict(native=native,source_sha256=sha(src))
    for arch in ['native64','wasm32']:
        proof=json.loads(run(session.laser,'verify','tests.lsrk','--lean','--json','--target='+arch))
        assert proof['ok'] and proof['lean_certify_ok']
        report[arch]=[proof['lean_approved_sites'],proof['lean_total_sites']]
    run(session.laser,'build','tests.lsrk','--target=wasm32','--release','--lean','-o','tests.wasm')
    report['wasm']=int(run('node',root/'oracle/schedule/wasm.js'))
    assert native==report['wasm']
    game=Path(os.environ['RUST_TREE'])/'game'
    artifacts=run('cargo','build','--manifest-path',game/'Cargo.toml','--locked','--offline','--release',
                  '--message-format=json','-p','exact-game-render-core')
    libs=[Path(f) for line in artifacts.splitlines() if line.startswith('{') for f in json.loads(line).get('filenames',[]) if f.endswith(('.rlib','.dylib','.so'))]
    core=next(f for f in libs if f.name.startswith('libexact_game_core-'))
    (work/'generated.rs').write_text((oracle/'state'/(name+'.rs')).read_text())
    run('rustc','--edition=2021','-O','-C','overflow-checks=yes','generated.rs','--extern','exact_game_core='+str(core),
        *['-Ldependency='+str(d) for d in sorted(set(p.parent for p in libs))],'-Lnative=.','-lstatic='+name,'-o','generated')
    report['generated']=json.loads(run('./generated',str(n)))
    assert all(v>=n for v in report['generated'].values())
    print(name,report,flush=True)
    return report

if __name__=='__main__':
    mode=sys.argv[1]
    if mode=='sweep':
        sweep(sys.argv[2],True)
    elif mode=='sample':
        check(sys.argv[2],2048)
    else:
        report={}
        for name in units():
            report[name]=check(name,1000000)
            report[name]['sweep']=sweep(name,False)
        path=group/'evidence.json'
        evidence=json.loads(path.read_text())
        evidence['state']=report
        path.write_text(json.dumps(evidence,indent=2)+'\n')
