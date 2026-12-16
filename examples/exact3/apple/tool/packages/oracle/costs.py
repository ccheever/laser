"""Run after check.sh in the same target. Meter runs are separate from wall times."""
import hashlib,json,os,random,statistics,subprocess
from pathlib import Path
from ownership import block
work=Path(os.environ['CARGO_TARGET_DIR'])/'packages'
meter=block(Path('oracle/sdk_bench.rs').read_text(),'#[cfg(meter)]','#[cfg(not(meter))]')
def execute(source,key,flags):
    p=work/(key+'.rs')
    p.write_text(source)
    subprocess.run(['rustc','-Awarnings','--edition=2021','-O',*flags,p.name,'-L','.','-lstatic=packages'],cwd=work,check=True)
    return subprocess.check_output([work/key],cwd=work,text=True).splitlines()
def rows(output):
    result={}
    for line in output:
        if line.startswith('heap '):
            _,kind,n,*values=line.split()
            assert len(values)==6
            result.setdefault(kind,{})[n]=dict(K=list(map(int,values[:3])),Rust=list(map(int,values[3:])))
    return result
# Use exactly the tree, comparison and reference bodies from this check.
program=(work/'scale.rs').read_text().replace('Path::new("scale")','Path::new("meter-tree")')
program=program.replace('for i in 0..reps{','''report(tag,size,bytes::measure(port),bytes::measure(native));
    return;
    for i in 0..reps{''').replace('for i in 0..5{','''report("interfaces",size,bytes::measure(stage),bytes::measure(||stock::stage(&app)));
        for i in 0..0{''')
report='''
#[cfg(meter)]
fn report(name:&str,n:usize,k:[usize;3],r:[usize;3]){
    println!("heap {name} {n} {} {} {} {} {} {}",k[0],k[1],k[2],r[0],r[1],r[2]);
}
'''
root=work/'meter-tree'
root.mkdir(exist_ok=True)
import shutil
if (root/'modules').exists():shutil.rmtree(root/'modules')
memory=rows(execute(program+meter+report,'scale_memory',['--cfg','meter']))
assert set(memory)=={'deep','discovery','entries','interfaces'}
shutil.rmtree(root)
# Reuse the original view loop and the installed framing code with the
# exact plan accessors used in the standalone differential generator.
src=(work/'ownership.rs').read_text().split('mod requested {\n')[1]
reference=block(src,'mod local {','pub(super) fn compare(')
loan=Path('oracle/adapter/provider.rs').read_text().split('        let mut requested=')[1]
bridge=Path('oracle/adapter/bridge.rs').read_text()
framing=block(Path('oracle/adapter/providers.rs').read_text(),'fn provider_bytes','fn next_path')
probe='mod bridge {\ninclude!("abi/packages.rs");\n'+Path('oracle/adapter/frames.rs').read_text()+bridge[bridge.index('pub(super) fn write'):]+'\n}\n'
probe+=meter+report+'\nmod requested {\n'+reference+framing+'''
fn port(plan:&Plan,id:&str,schema:&Schema)->Result<(),String>{
    let mut requested='''+loan+'''
    Ok(())
}
'''+Path('oracle/requested_bench.rs').read_text()+'\n}\nfn main(){requested::bench()}\n'
memory.update(rows(execute(probe,'view_memory',['--cfg','meter'])))
timings={}
for line in execute(probe,'view_time',[]):
    name,size,reps,k,r=line.split()
    timings.setdefault(name,{})[size]=timings.get(name,{}).get(size,dict(reps=int(reps),pairs_ns=[]))
    timings[name][size]['pairs_ns'].append([int(k),int(r)])
rng=random.Random(1024)
for name in ['match','miss']:
    for n in ['1','12','48']:
        row=timings[name][n]
        samples=row['pairs_ns']
        assert len(samples)==17
        ratios=[a/b for a,b in samples]
        dist=sorted(statistics.median(rng.choices(ratios,k=len(samples))) for _ in range(4000))
        row['ratio']=[dist[99],statistics.median(ratios),dist[3900]]
        print(name,n,row['ratio'])
output=dict(compiler=os.environ['K_PIN'],rust=os.environ['EXACT3_PIN'],
    linked_sha256=hashlib.sha256((work/'linked/packages.lsrk').read_bytes()).hexdigest(),
    columns=['K','shipping Rust'],memory_bytes=['return type','retained allocator requests','peak allocator requests'],
    memory=memory,timings=timings)
Path('costs.json').write_text(json.dumps(output,indent=2)+'\n')
