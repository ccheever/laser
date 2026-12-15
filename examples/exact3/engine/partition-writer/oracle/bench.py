from stock import base,tree,P
import shutil
import os,subprocess,sys,json
def bench():
    overlay=base/'bench'
    if not overlay.exists():shutil.copytree(tree,overlay,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
    crate=overlay/'engine/partition-writer'
    (crate/'src/bin').mkdir(exist_ok=True)
    (crate/'src/bin/pw_bench.rs').write_text(P('oracle/bench.rs').read_text())
    os.environ['PW_ABI']=str(base/'abi/writer.rs')
    # Link this example alone. Cargo builds the unmodified reference under its release profile.
    subprocess.run(['cargo','rustc','--locked','--offline','--release','-p','exact-partition-writer',
                    '--bin','pw_bench','--','-L',str(base)],cwd=overlay,check=True)
    exe=P(os.environ['CARGO_TARGET_DIR'])/'release/pw_bench'
    pairs=[]
    for i in range(9):
        pair={}
        for arm in (['rust','k'] if i%2==0 else ['k','rust']):
            time=[shutil.which('time')]
            time+=['-l'] if sys.platform=='darwin' else ['-f','%M']
            result=subprocess.run([*time,exe,arm],text=True,capture_output=True,check=True)
            ns,checksum=map(int,result.stdout.split())
            memory=result.stderr
            if sys.platform=='darwin':
                kb=int(next(s.split()[0] for s in memory.splitlines()
                            if 'maximum resident' in s))//1024
            else:
                kb=int(memory)
            pair[arm]=dict(ns=ns,rss_kib=kb,checksum=checksum)
        assert pair['rust']['checksum']==pair['k']['checksum']
        print(pair,flush=True)
        pairs.append(pair)
    (base/'samples.json').write_text(json.dumps(pairs,indent=2)+'\n')
