"""Use a completed joined-bench stage to count requests outside the timed build."""
import argparse,csv,json,os,shutil,statistics,subprocess,tempfile
from pathlib import Path

def compile_probe(stage,dst,trace):
    tree=dst/'src'
    shutil.copytree(stage/'overlay/layout/grid/src',tree)
    api=stage/'joined-release/release'
    files=list(api.rglob('*.rlib'))
    flags=['--edition=2021','-O','-Cpanic=abort','-Clto=thin']
    flags+=['-Ldependency='+str(d) for d in sorted({p.parent for p in files})]
    for name in ('gd_native','exact_layout'):
        lib,=[f for f in files if f.name.startswith('lib'+name+'-')]
        flags.append('--extern='+name+'='+str(lib))
    bench=Path('lane_updates/oracle/bench.rs').read_text()
    if trace:
        base=tree/'lib.rs'
        base.write_text(base.read_text()+"""
pub static REQUESTS:[core::sync::atomic::AtomicU64;54]=[const{core::sync::atomic::AtomicU64::new(0)};54];
pub fn observe(slot:usize){REQUESTS[slot].fetch_add(1,core::sync::atomic::Ordering::Relaxed);}
""")
        p=tree/'lanes/incremental.rs'
        s=p.read_text()
        before='let reply = match request {'
        assert s.count(before)==1
        s=s.replace(before,'crate::observe(mode as usize * 17 - 17 + request as usize);\n        '+before)
        # Count actual per-pick reads, ignoring the independent prefix scan.
        anchor=s.index('            10 => {')
        head,tail=s[:anchor],s[anchor:]
        key='arena.with(pc.fragment, |f| {'
        assert tail.count(key)>=1
        tail=tail.replace(key,key+'\n                        crate::observe(51);\n                        if s[7]!=0{crate::observe(52);}else if s[4]>=s[6]{crate::observe(53);}',1)
        p.write_text(head+tail)
        before='        if step > 0 {\n            elapsed +='
        assert bench.count(before)==1
        bench=bench.replace(before,'''        if step==0 {
            for c in &grid_with_geometry::REQUESTS { c.store(0, std::sync::atomic::Ordering::Relaxed); }
        }
'''+before)
        bench=bench[:bench.index('fn main()')]+'''
fn main(){
    for append in [true,false] {
        for seed in 0..8 {
            let (_,h,_)=batch(true,append,seed,false);
            let counters=grid_with_geometry::REQUESTS.iter().map(|a|a.load(std::sync::atomic::Ordering::Relaxed)).collect::<Vec<_>>();
            println!("[{},{},{},{:?}]",append,seed,h,counters);
        }
    }
}'''
    else:
        bench=bench[:bench.index('fn main()')]+'''
fn main(){
    let append=std::env::args().nth(1).unwrap()=="append";
    let mut elapsed=0;
    let mut checksum=0;
    for turn in 0..8 {
        let (t,h)=timed(true,append);
        if turn!=0{assert_eq!(checksum,h);}
        checksum=h;
        elapsed+=t;
    }
    println!("{elapsed} {checksum}");
}'''
    lib=dst/'libgrid_with_geometry.rlib'
    subprocess.run(['rustc',tree/'lib.rs',*flags,'--crate-name=grid_with_geometry','--crate-type=rlib','-Awarnings','-o',lib],check=True)
    driver=dst/'driver.rs'
    driver.write_text(bench)
    flags+=['--extern=grid_with_geometry='+str(lib),'--extern=exact_layout_grid='+str(stage/'libexact_layout_grid.rlib')]
    exe=dst/'driver'
    subprocess.run(['rustc',driver,*flags,'-Awarnings','-o',exe],env=dict(os.environ,GEOMETRY_WORK=str(stage)),check=True)
    return exe

def profile(stage,output):
    with tempfile.TemporaryDirectory(dir=os.environ['CARGO_TARGET_DIR']) as temp:
        probe=compile_probe(stage,Path(temp),True)
        rows=[json.loads(r) for r in subprocess.check_output([probe],text=True).splitlines()]
        assert len(rows)==16
        counts={}
        for flag,mode in [(True,'append'),(False,'resize')]:
            totals=[sum(col) for col in zip(*(r[3] for r in rows if r[0]==flag))]
            counts[mode]={'requests':{key:totals[i*17:(i+1)*17] for i,key in enumerate(('cold','append','patch'))},
                          'epoch_reads':totals[51],'with_bookmark':totals[52],'after_dirty':totals[53]}
        output.write_text('{"totals": '+json.dumps(counts)+', "rows": [\n'+
                          ',\n'.join(map(json.dumps,rows))+'\n]}\n')
        print(counts)

def sample(exe,mode):
    ns,checksum=map(int,subprocess.check_output([exe,mode],text=True).split())
    assert ns>0
    return ns,checksum

def compare(base,other,output):
    with tempfile.TemporaryDirectory(dir=os.environ['CARGO_TARGET_DIR']) as temp:
        arms=[]
        for i,stage in enumerate([base,other]):
            dst=Path(temp)/str(i)
            dst.mkdir()
            arms.append(compile_probe(stage,dst,False))
        with output.open('w') as f:
            writer=csv.writer(f,lineterminator='\n')
            writer.writerow(['workload','pair','first','iterations','current_ns','candidate_ns','control_ns','checksum'])
            for mode in ('append','resize'):
                ratios=[]
                for i in range(31):
                    a,b,c=[sample(arms[j],mode) for j in [i%2,1-i%2,0]]
                    assert a[1]==b[1]==c[1]
                    current,other=(a,b) if i%2==0 else (b,a)
                    writer.writerow([mode,i+1,'current' if i%2==0 else 'candidate',2048,current[0],other[0],c[0],a[1]])
                    ratios.append(other[0]/current[0])
                print(mode,statistics.median(ratios))

if __name__=='__main__':
    parser=argparse.ArgumentParser()
    parser.add_argument('stage',type=Path)
    parser.add_argument('output',type=Path)
    parser.add_argument('--compare',type=Path)
    args=parser.parse_args()
    if args.compare: compare(args.stage,args.compare,args.output)
    else: profile(args.stage,args.output)
