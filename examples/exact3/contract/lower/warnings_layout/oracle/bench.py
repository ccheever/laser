"""Time the same two diagnostic messages in separate processes."""
import sys, os, json, re, shutil, subprocess
from pathlib import Path
from adapter import integrate

def benchmark(work,run,stage):
    ref,src,w=stage()
    integrate.link(work,ref,src,w)
    shutil.copyfile(Path(__file__).with_suffix('.rs'),w/'bench.rs')
    with (src/'warnings.rs').open('a') as f:f.write('\n#[cfg(test)] mod bench;\n')
    cmd=['cargo','test','--offline','--locked','-p','contract-lower','--lib',
         '--no-run','--message-format=json','--config','profile.test.package.contract-lower.opt-level=3']
    outputs=run(cmd,'bench-build',ref)
    samples(work,ref,outputs)

def samples(work,ref,outputs):
    binary,=[item['executable'] for item in (json.loads(l) for l in outputs.splitlines() if l.startswith('{'))
             if item.get('executable') and item['target']['name']=='contract_lower']
    def measure(arm):
        # A small time process avoids attributing the Python parent's
        # peak at fork to every Rust and K sample.
        timer=['time','-l'] if sys.platform=='darwin' else ['time','-f','peak_kib=%M']
        cmd=timer+[binary,'--exact','warnings::bench::paired_layout','--nocapture']
        p=subprocess.run(cmd,cwd=ref,env=dict(os.environ,WL_ARM=arm),text=True,
                         stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
        (work/'bench.log').write_text(p.stdout)
        assert p.returncode==0 and '1 passed' in p.stdout,p.stdout
        elapsed=re.search(r'elapsed_ns=(\d+)',p.stdout)[1]
        if sys.platform=='darwin':
            peak=str(int(re.search(r'(\d+)\s+maximum resident set size',p.stdout)[1])//1024)
        else:
            peak=re.search(r'peak_kib=(\d+)',p.stdout)[1]
        return [elapsed,peak]
    print('workload\tn\tfirst\trust_ns\tk_ns\trust_peak_kib\tk_peak_kib\trust_control_ns',flush=True)
    for i in range(7):
        pair=('k','rust') if i%2 else ('rust','k')
        times={a:measure(a) for a in pair}
        control=measure('rust')[0]
        print('\t'.join(['line-height-choice','10000',pair[0],
                         *(times[a][j] for j in (0,1) for a in ('rust','k')),control]),flush=True)
