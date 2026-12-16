import json,os,sys,subprocess,shutil
from pathlib import Path

def bench(tmp,rust,args):
    shutil.copy('oracle/bench.rs',tmp/'bench.rs')
    shutil.copy(rust/'js/ts-build/src/define.rs',tmp/'original.rs')
    objects=[]
    for f in sorted((tmp/'abi').glob('*.c')):
        obj=f.with_suffix('.o')
        subprocess.run(['clang','-std=c11','-ffp-contract=off','-O3','-c',f,'-o',obj],check=True)
        objects.append(obj)
    subprocess.run(['rustc','--edition=2021','-O','-Awarnings','bench.rs',*args,*['-Clink-arg='+str(p) for p in objects]],cwd=tmp,check=True)
    samples=[]
    for i in range(7):
        sample={}
        for label in (['rust','k'] if i%2==0 else ['k','rust']):
            p=subprocess.Popen([tmp/'bench',label],stdout=subprocess.PIPE,text=True)
            pid,status,usage=os.wait4(p.pid,0)
            assert status==0
            p.returncode=0
            sample[label]=dict(ns=int(p.stdout.read()),peak_rss_bytes=usage.ru_maxrss*(1 if sys.platform=='darwin' else 1024))
        print(sample,flush=True)
        samples.append(sample)
    Path('bench.json').write_text(json.dumps(dict(workload='100000 independent public environment inserts and first key lengths',pairs=samples),indent=2)+'\n')
