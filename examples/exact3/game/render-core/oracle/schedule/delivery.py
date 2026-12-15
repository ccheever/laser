"""Profile follow-up. Isolate the development-only switch in a release frame."""
import csv
import os
import random
import statistics
import subprocess


def compare(run, compile_frame, oracle, work, overlay):
    # Restrict the experiment to the frame benchmark. Never change a
    # checked build, an Exact3 source file or any of the generated bindings.
    renderer = overlay/'game/render-core/src/renderer.rs'
    source = renderer.read_text()
    call = """crate::rc_native::rc_fault_active(self.faults as u64,
            (self.faults >> 64) as u64, fault as u32,cfg!(any(debug_assertions, exact_post_seed))).unwrap()"""
    assert source.count(call) == 1
    gate = 'cfg!(any(debug_assertions, exact_post_seed)) && '
    control = call.replace('crate::rc_native::rc_fault_active', 'flat_fault::active').removesuffix('.unwrap()')
    run('rustc','--edition=2021','--crate-type=rlib','--crate-name=flat_fault','-O',
        '-C','overflow-checks=yes',oracle/'flat_fault.rs','-o',work/'libflat_fault.rlib',cwd=overlay/'game')
    # Check all tag positions, including invalid bits in the last word,
    # against the exact release K archive used in the timed build.
    checker = work/'faults.rs'
    checker.write_text("""mod k { include!("joined-abi/joined.rs"); }
fn main(){
    let mut count=0;
    for bit in 0..128 {
        let mask=1u128<<bit;
        for tag in (0..=128).chain([u32::MAX]) {
            for enabled in [false,true] {
                let (lo,hi)=(mask as u64,(mask>>64) as u64);
                let native=k::rc_fault_active(lo,hi,tag,enabled).unwrap();
                assert_eq!(flat_fault::active(lo,hi,tag,enabled),native);
                assert_eq!(enabled && k::rc_fault_active(lo,hi,tag,true).unwrap(),native);
                count+=1;
            }
        }
    }
    println!("{count}");
}
""")
    run('rustc','--edition=2021','-O',checker,'--extern','flat_fault='+str(work/'libflat_fault.rlib'),
        '-Lnative='+str(work),'-lstatic=joined','-o',work/'faults',cwd=overlay/'game')
    print('Checked fault decisions',run('./faults').strip(),flush=True)
    old = os.environ.get('RUSTFLAGS','')
    try:
        renderer.write_text(source.replace(call,gate+call))
        compile_frame(overlay,'gated')
        # Only this control links the Rust comparison entry.
        os.environ['RUSTFLAGS']=old+' -L'+str(work)
        renderer.write_text(source.replace(call,control)+'\nextern crate flat_fault;\n')
        compile_frame(overlay,'flat')
    finally:
        renderer.write_text(source)
        os.environ['RUSTFLAGS']=old
    arms = ('ship','integrated','gated','flat','ship')
    rows = []
    expected = None
    # Each arm runs first equally often. Use one process per sample so
    # neither peak RSS nor a cached renderer crosses a measurement.
    with (work/'delivery.csv').open('w') as out:
        writer=csv.writer(out,lineterminator='\n')
        writer.writerow(['round','first','shipping_ns','integrated_ns','gated_ns','flat_ns','control_ns',
                         'digest','checksum','bytes','shipping_rss','integrated_rss','gated_rss','flat_rss','control_rss'])
        for i in range(30):
            ns, rss = [0]*len(arms), [0]*len(arms)
            for j in range(len(arms)):
                a=(i+j)%len(arms)
                with (work/'delivery-sample').open('w') as capture:
                    p=subprocess.Popen([str(work/arms[a])],stdout=capture,cwd=work)
                    _,status,resources=os.wait4(p.pid,0)
                    p.returncode=os.waitstatus_to_exitcode(status)
                assert not p.returncode, (arms[a],p.returncode)
                elapsed,*result=(work/'delivery-sample').read_text().split()
                if expected is None:
                    expected=result
                assert result==expected, (arms[a],result,expected)
                ns[a]=int(elapsed)
                rss[a]=resources.ru_maxrss
            if i>=5:
                rows.append(ns)
                writer.writerow([i-5,i%len(arms),*ns,*expected,*rss])
    rng=random.Random(401)
    for a,b in [(1,0),(2,0),(2,1),(1,3),(2,3),(4,0)]:
        diffs=[100*(r[a]/r[b]-1) for r in rows]
        boot=sorted(statistics.median(rng.choices(diffs,k=len(diffs))) for _ in range(10000))
        print('delivery',a,b,statistics.median(diffs),boot[250],boot[9750],flush=True)
