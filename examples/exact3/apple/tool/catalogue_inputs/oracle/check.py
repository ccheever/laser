import join
import schedule
import replay,shutil,os,sys,re,subprocess,json,platform
from pathlib import Path
w=Path(os.environ["W"])
root=Path.cwd()
laser=os.environ["LASER"]
def run(*args,cwd=w,native=False):
    env=os.environ.copy()
    if native and env.get("AT_SDKROOT"):
        env["SDKROOT"]=env["AT_SDKROOT"]
    p=subprocess.run(args,cwd=cwd,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,env=env)
    if p.returncode:
        raise RuntimeError((args,p.stdout[-4000:]))
    return p.stdout

def manifest_provider():
    return Path(os.environ.get("AT_CI_PROVIDER",".."))/"shared/root_manifest.lsrk"

def source():
    join.stage(w)
    for path in Path('vendor/base').rglob('*.lsrk'): shutil.copyfile(path,w/path.name)
    body=''.join(Path(f).read_text()+'\n' for f in Path('order').read_text().splitlines())

    return join.join(manifest_provider().read_text()+'\n'+body)

def tests():
    for path in sorted(Path('oracle/bounds').glob('*.lsrk')):
        yield path.read_text()
    yield Path("oracle/queue.lsrk").read_text()
    yield Path("oracle/projection.lsrk").read_text()
    yield Path("oracle/recipe.lsrk").read_text()
    yield Path("oracle/archive.lsrk").read_text()
    yield Path("oracle/storage.lsrk").read_text()
    yield Path("oracle/host.lsrk").read_text()
    yield Path("oracle/execution.lsrk").read_text()
    yield Path("oracle/payload.lsrk").read_text()
    yield Path("oracle/handoff.lsrk").read_text()
    yield Path("oracle/batch.lsrk").read_text()
    yield Path("oracle/command.lsrk").read_text()
    yield Path("oracle/publish.lsrk").read_text()
    yield Path("oracle/graph.lsrk").read_text()
    yield Path("oracle/watch.lsrk").read_text()
    yield Path("oracle/schedule_bounds.lsrk").read_text()
    yield from schedule.queues()
    yield from replay.streams()
    yield Path("oracle/loader.lsrk").read_text()
    yield Path("oracle/scope.lsrk").read_text()
    yield Path("oracle/config.lsrk").read_text()
    yield from replay.cases()
    yield Path("oracle/state.lsrk").read_text()
    for i,row in enumerate(Path('oracle/jobs.tsv').read_text().splitlines()):
        c,s,n=row.split('\t')
        yield f'pub fn test_job_{i}() -> bool:\n\treturn at_catalogue_jobs(cores: {c}, value: b"{s}")=={n}\n'

def suite():
    cases=list(tests())
    count=''.join(cases).count('pub fn test_')
    (w/'replay.lsrk').write_text(source()+''.join(cases))
    raw=run(laser,'test','replay.lsrk','--json','--native-timeout-ms','3600000',native=True)
    (w/'replay.json').write_text(raw)
    report=json.loads(raw)
    entry,=report['entries']
    assert report['ok'] and entry['status']=='complete' and entry['path']=='replay.lsrk'
    assert report['arms']==['native-o3','native-asan-ubsan','pilot']
    assert report['passed']==count==len(entry['tests']) and all(t['status']=='passed' for t in entry['tests'])
    print(report['arms'],report['passed'],'passed',flush=True)
    return report['passed']

def build():
    (w/'catalogue.lsrk').write_text(source())
    log=run(laser,'build','catalogue.lsrk','--lean','--release','--static-lib','libcatalogue.a','--emit-abi','abi',native=True)
    print(log[-700:],flush=True)
    m=re.search(r'LEAN (\d+)/(\d+)|(\d+)/(\d+) CheckIr sites approved by Lean',log)
    good,total=[int(s) for s in m.groups() if s]
    return dict(command='laser build catalogue.lsrk --lean --release --static-lib libcatalogue.a --emit-abi abi',approved=good,residual=total-good)

def wasm():
    tests_text=''.join(tests())
    count=tests_text.count('pub fn test_')
    (w/'portable.lsrk').write_text(source()+tests_text.replace("pub fn test_", "@export_abi\npub fn test_"))
    cmd=['build','portable.lsrk','--lean','--release','--target=wasm32','-o','portable.wasm']
    log=run(laser,*cmd,native=True)
    passed=int(run('node',root/'oracle/wasm.js',str(count)))
    assert passed==count
    good,total=map(int,re.search(r'LEAN (\d+)/(\d+)',log).groups())
    return dict(command="laser "+" ".join(cmd),approved=good,residual=total-good,replay=f"node oracle/wasm.js {count}",passed=passed,
                wrapper=Path(os.environ['LASER_WASM_CC']).name, clang=run(os.environ['LA_WASM_CLANG'],'--version').splitlines()[0])
