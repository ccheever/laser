"""Time the real publication, verifying all outputs outside the timed region."""
from pathlib import Path
import hashlib, json, os, shutil, subprocess, sys, time
from adapter import stage

work=stage.work
source=stage.root/'web/tests/tx_split_adoption.rs'
# Both functions keep their own assertions. Only the test scheduler is replaced.
runner=work/'publication.rs'
runner.write_text(source.read_text().replace('#[test]\n','')+'''
fn main(){
    build_tx_split_storefront_fixture();
    build_tx_split_browser_fixtures();
}
''')

def build(tree,env,name):
    command=['cargo','build','--release','--locked','--offline','-p','exact-static-web','--message-format=json']
    log=subprocess.check_output(command,cwd=tree,env=env,text=True)
    paths={work}
    library=None
    for line in log.splitlines():
        artifact=json.loads(line)
        for item in artifact.get('filenames',[]):
            p=Path(item)
            if p.suffix in ('.rlib','.dylib','.so'):
                paths.add(p.parent)
            if p.suffix=='.rlib' and artifact['target']['name']=='exact_static_web':
                library=p
    assert library
    flags=[arg for path in sorted(paths) for arg in ('-L',str(path))]
    binary=work/name
    subprocess.run(['rustc','--edition=2021','-O','-Cpanic=abort',str(runner),*flags,
                    '--extern',f'exact_static_web={library}','-o',str(binary)],check=True,
                    env=dict(env,CARGO_MANIFEST_DIR=str(stage.root/'web')))
    return binary

rust=build(stage.root,os.environ,'stock')
mixed=build(stage.tree,stage.install(),'adapted')
output=work/'artifacts'
env=dict(os.environ,EXACT_TX_SPLIT_OUT=str(output/'storefront'),EXACT_TX_BROWSER_OUT=str(output/'browser'))
expected=None

def sample(binary):
    global expected
    if output.exists(): shutil.rmtree(output)
    start=time.perf_counter_ns()
    pid=os.posix_spawn(str(binary),[str(binary)],env)
    _,status,usage=os.wait4(pid,0)
    elapsed=time.perf_counter_ns()-start
    if status: raise RuntimeError((binary.name,status))
    actual={str(p.relative_to(output)):hashlib.sha256(p.read_bytes()).hexdigest()
            for p in sorted(output.rglob('*')) if p.is_file()}
    assert actual
    if expected is None: expected=actual
    if actual!=expected:
        raise ValueError([p for p in actual.keys()|expected.keys() if actual.get(p)!=expected.get(p)])
    return elapsed,usage.ru_maxrss*(1 if sys.platform=='darwin' else 1024)

sample(rust)
sample(mixed)
report=Path('publication.txt')
digest=hashlib.sha256(json.dumps(expected,sort_keys=True).encode()).hexdigest()
with report.open('w') as out:
    def record(*values):
        print(*values,flush=True)
        print(*values,file=out,flush=True)
    record('tx_split_adoption',len(expected),'file hashes',digest)
    record('first rust_ns adapted_ns noise_rust_ns rust_rss_bytes adapted_rss_bytes noise_rss_bytes')
    for i in range(8):
        if i%2==0: a,b=sample(rust),sample(mixed)
        else: b,a=sample(mixed),sample(rust)
        c=sample(rust)
        record('rust' if i%2==0 else 'adapted',a[0],b[0],c[0],a[1],b[1],c[1])
