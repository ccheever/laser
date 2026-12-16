"""Paired release timings and a separate cumulative allocation count."""
from pathlib import Path
from statistics import median
import os,subprocess,json,shutil,tempfile,sys
repeat=int(sys.argv[1]) if len(sys.argv)>1 else 400

src=Path(os.environ['RUST_TREE'])/'loop/src'
work=Path(os.environ['CARGO_TARGET_DIR']).resolve()/'artifacts'
def take(p,a,b=None):
    s=p.read_text()
    start=s.index(a)
    return s[start:s.index(b,start) if b else None]

here=Path('oracle/guard_bench')
p=src/'hourly/artifacts.rs'
adapter=Path('oracle/adapter')
parts={
    'GROUPS':next(s for s in (src/'process.rs').read_text().splitlines() if 'const HOURLY_CHILD_GROUPS:' in s),
    'GROW':take(adapter/'evidence.rs','pub(super) fn grow','pub(super) fn unpack'),
    'FRAMING':take(adapter/'plan.rs','fn artifact_frame'),
    'TYPE':take(Path('oracle/environment.rs'),'struct Directory','// GUARD')+
        take(p,'pub(super) struct Guard','impl Guard {').replace('pub(super) struct Guard','struct Guard').replace('tempfile::TempDir','Directory'),
    'STOCK':take(p,'    fn environment(&self, command:', '    pub fn directory(&self)').replace('fn environment(', 'fn stock('),
    'ADAPTER':(adapter/'environment.rs').read_text(),
    'FIXTURE':take(Path('oracle/environment.rs'),'fn fixture(', 'fn expected('),
}
main=(here/'main.rs').read_text()
for k,v in parts.items():
    assert main.count('// '+k+'\n')==1
    main=main.replace('// '+k+'\n',v+'\n')
with tempfile.TemporaryDirectory(dir=work) as tmp:
    d=Path(tmp)
    shutil.copy(work/'abi/artifacts.rs',d/'art_abi.rs')
    (d/'main.rs').write_text(main)
    env=dict(os.environ)
    for k in ['EXACT_HOURLY_CHILD_GROUPS','EXACT_HOURLY_PRIVATE_TARGET']:
        env.pop(k,None)
    def run(*args):
        subprocess.run(['rustc','-O','--edition=2021','-Awarnings','main.rs','-L',work,'-lstatic=art',*args],cwd=d,check=True)
        return [list(map(int,l.split(','))) for l in subprocess.check_output(['./main',str(repeat)],cwd=d,env=env,text=True).splitlines()]
    times=run()
    alloc=run('--cfg','allocations')
    assert len(times)==12 and len(alloc)==2
    r=[2*b/(a+c) if i%2==0 else (a+c)/(2*b) for i,(a,b,c) in enumerate(times)]
    print(json.dumps(dict(workload=f'Command creation, Guard environment application and drop, 128 rows x{repeat}',
        compiler=subprocess.check_output([os.environ['LASER'],'--version'],text=True).strip(),
        rust=subprocess.check_output(['rustc','--version'],text=True).strip(),
        timing='rustc -O. Alternating Rust/K/Rust then K/Rust/K. Nanoseconds.',
        samples=times,median=median(r),range=[min(r),max(r)],
        control_drift=median(abs(a-c)/a for a,b,c in times),
        memory='Rust then K adapter. Allocation requests and cumulative requested bytes for 128 calls, including Command and reallocations. Rust allocator only. Separate build.',
        allocations=alloc),indent=2))
