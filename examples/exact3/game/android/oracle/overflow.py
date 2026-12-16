import os
import subprocess
from pathlib import Path

def overflow(work,oracle,options,evidence):
    original=Path(os.environ['GA_RING']).read_text()
    shim=original[:original.index('struct Ring<T>')]+(oracle/'adapter/ring.in').read_text()
    (work/'test-ring.rs').write_text(shim)
    os.environ['GA_SHIM_RING']=str(work/'test-ring.rs')
    results={}
    for checks in ['yes','no']:
        for debug in ['yes','no']:
            flags=['-C','overflow-checks='+checks,'-C','debug-assertions='+debug]
            subprocess.run(options+flags+['-L','native='+str(work),'-l','static=ga',oracle/'overflow.rs','-o','overflow'],cwd=work,check=True)
            evidence['commands'].append('rustc oracle/overflow.rs with Cargo artifacts and libga.a '+' '.join(flags))
            out=subprocess.check_output([work/'overflow'],cwd=work,text=True).strip()
            assert ('panic=true' in out)==(checks=='yes'),out
            results[' '.join(flags)]=out
    evidence['ring_overflow']=results
    print(len(results),'overflow/debug combinations',flush=True)
