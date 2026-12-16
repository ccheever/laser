"""Per-consumer checks against the unchanged shared declaration graph."""
import csv, hashlib, json, os, re, shutil, subprocess, sys, tempfile
from pathlib import Path

here=Path(__file__).resolve().parent
root=here.parents[1]
sys.path[:0]=[str(root/'oracle'),str(root/'oracle/adapter')]
from test_report import OPTIONS, validate
import bypass

laser=os.environ['LASER']
version=subprocess.check_output([laser,'--version'],text=True).strip()
def sha(p):
    return hashlib.sha256(p.read_bytes()).hexdigest()

def stage(work, name, test=False):
    copied={}
    def add(src):
        dst=work/src.name
        if dst.exists(): return
        shutil.copyfile(src,dst)
        copied[src.name]=sha(dst)
        for module in re.findall(r'^from "([^"]+)" import',dst.read_text(),re.M):
            provider=root/'shared/contracts'/module
            if module in ('mirror.lsrk','dirty.lsrk'): provider=root/'storage'/module
            add(provider if provider.is_file() else here/module)
    add(here/(name+('_test' if test else '')+'.lsrk'))
    return copied

def audit(name, refresh=False, record=False):
    work=Path(tempfile.mkdtemp(prefix='frame-'+name+'.',dir=os.environ['CARGO_TARGET_DIR']))
    sources=stage(work,name,True)
    shutil.copyfile(root/'oracle/schedule/wasm.js',work/'wasm.js')
    shutil.copyfile(here/'local.py',work/'local.py')
    for f in ['wasm.js','local.py']: sources[f]=sha(work/f)
    identity=dict(inputs=sources,compiler=version)
    tsv=here/(name+'.tsv')
    cache=here/(name+'.json')
    entry=name+'_test.lsrk'
    if refresh:
        cmd='. "$LANE_ROOT/lane-env.sh"; python3 local.py '+name
        run=subprocess.run(['kmutate',name+'.lsrk','--root','.','--fast',cmd,'--run',cmd+' all',
            '--max','40','--jobs','2','--out',tsv],cwd=work)
        assert run.returncode in (0,1)
    if refresh or record:
        cache.write_text(json.dumps(dict(**identity,results=sha(tsv)),indent=2)+'\n')
    assert json.loads(cache.read_text())==dict(**identity,results=sha(tsv)),name
    rows=list(csv.DictReader(tsv.open(),delimiter='\t'))
    assert rows and len(rows)<=40 and all(r['file']==name+'.lsrk' and r['result'] in ('refused','SURVIVED') for r in rows)
    survivors=[(r['line'],r['was'],r['became']) for r in rows if r['result']=='SURVIVED']
    notes=list(csv.DictReader((here/'mutation-survivors.tsv').open(),delimiter='\t'))
    assert survivors==[(r['line'],r['was'],r['became']) for r in notes if r['file']==name+'.lsrk' and r['reason']]
    def run(*cmd):
        return subprocess.check_output(cmd,cwd=work,text=True)
    tests=validate(run(laser,'test',entry,*OPTIONS),entry)
    build=run(laser,'build',entry,'--release','--lean','--target=wasm32','-o','tests.wasm')
    assert int(run('node','wasm.js'))==tests
    result=dict(tests=tests,wasm=tests,arms=3,refused=len(rows)-len(survivors),survivors=len(survivors),cache=sha(cache),lean=build.splitlines()[0])
    print(name,result,flush=True)
    return result

if __name__=='__main__':
    report=here.parent/'evidence.json'
    names=sorted(p.stem[:-5] for p in here.glob('*_test.lsrk'))
    if len(sys.argv)>1:
        assert sys.argv[2] in names
        audit(sys.argv[2],sys.argv[1]=='sweep',sys.argv[1]=='record')
    else:
        results={n:audit(n) for n in names}
        data=json.loads(report.read_text())
        data['rungs']['2']['consumers']=results
        report.write_text(json.dumps(data,indent=2)+'\n')

def controls(work, binding, count, libraries):
    # Test-only caller. Execution and a successful but changed result are
    # separate faults. None of these branch modes ships in the K archive.
    names=re.findall(r'^pub fn (rc_frame_\w+)\(',binding.read_text(),re.M)
    assert names
    for name in names:
        signature=binding.read_text().split('pub fn '+name+'(',1)[1].splitlines()[0]
        # Frame dispatch observes the enabled bit. The report route reads
        # the filter bit through the K function internal to its own call.
        if name=='rc_frame_actions': bypass.replacements[name]='out_ret^=4;'
        elif 'Result<bool,' in signature: bypass.replacements[name]='out_ret=!out_ret;'
        elif 'Result<u' in signature: bypass.replacements[name]='out_ret^=1;'
        else: raise AssertionError(signature)
    bypass.instrument(work,binding)
    for name in names: del bypass.replacements[name]
    source=(Path(os.environ['RUST_TREE'])/'game/render-core/src/frame.rs').read_text()
    writer=source[source.index('#[derive(Default)]'):source.index('    /// Writes the runs of a mirror')]
    (work/'stock.rs').write_text(writer+'}\n')
    mirror=(Path(os.environ['RUST_TREE'])/'game/render-core/src/mirror.rs').read_text()
    methods=mirror[mirror.index('    pub fn stride('):mirror.index('    pub fn byte_len(')]
    methods+=mirror[mirror.index('    pub fn get('):mirror.index('    /// The bytes of the elements')]
    (work/'stock_mirror.rs').write_text('struct Mirror { bytes: Vec<u8>, fill: Vec<u8> } impl Mirror {'+methods+'}')
    shutil.copyfile(here/'probe.rs',work/'probe.rs')
    subprocess.run(['rustc','--edition=2021','-O','probe.rs','-Lnative=.','-lstatic=borrowed',*libraries,'-o','probe'],cwd=work,check=True)
    total=int(subprocess.check_output(['./probe',str(count)],cwd=work))
    assert total==count
    for name in names:
        for mode, marker in [('', 'BYPASSED '),('replace_', 'REPLACED ')]:
            p=subprocess.run(['./probe','64'],cwd=work,env=dict(os.environ,RC_CHECK_CALL=mode+name),
                             text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
            assert p.returncode and marker+name in p.stdout, (name,p.stdout)
    result=dict(rounds=total,skipped=len(names),replaced=len(names),entries=names)
    (work/'controls.json').write_text(json.dumps(result))
    return result
