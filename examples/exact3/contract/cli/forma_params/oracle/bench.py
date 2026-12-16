import resource, time
from pathlib import Path

def bench(oracle, work, rust, run):
    import shutil, subprocess, os
    for f in ('bench.rs','vectors.tsv'):
        shutil.copy(oracle/f,work)
    ref=''
    for module,fn in [('levels','bare'),('uses','names')]:
        s=(rust/('contract/cli/src/forma_'+module+'.rs')).read_text()
        start=s.index('pub fn '+fn+'(')
        ref+=s[start:s.index('\n}',start)+2]+'\n'
    (work/'reference.rs').write_text(ref)
    run(['rustc','-O','--edition=2024','bench.rs','-L','.','-lstatic=forma'])
    samples=[]
    for i in range(7):
        sample={}
        for which in (['rust','k'] if i%2==0 else ['k','rust']):
            with (work/'timing').open('w') as f:
                p=subprocess.Popen(['./bench',which],cwd=work,stdout=f)
                _,status,r=os.wait4(p.pid,0)
                p.returncode=os.waitstatus_to_exitcode(status)
                assert p.returncode==0
            sample[which]=dict(ns=int((work/'timing').read_text()),maxrss=r.ru_maxrss)
        samples.append(sample)
        print(sample)
    return samples
