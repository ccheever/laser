"""Paired wall time and process high-water mark including launch and digest."""
from pathlib import Path
import os,sys,time,json,subprocess,platform
w=Path(sys.argv[1])
exe=Path(os.environ['CARGO_TARGET_DIR'])/'release/examples/camera_digest'
for name,root in [('rust',Path(os.environ['RUST_TREE'])),('adapter',w/'overlay')]:
    subprocess.run(['cargo','build','--offline','--locked','--release','-p','exact-game-camera','--example','camera_digest'],cwd=root/'game',check=True)
    import shutil
    shutil.copy(exe,w/name)
baseline=None
samples=[]
for i in range(8):
    pair={}
    for name in (['rust','adapter'] if i%2==0 else ['adapter','rust']):
        start=time.perf_counter_ns()
        pid,rd=os.forkpty()
        if pid==0: os.execl(w/name,name)
        _,status,usage=os.wait4(pid,0)
        delta=time.perf_counter_ns()-start
        result=os.read(rd,1024).decode().strip()
        os.close(rd)
        assert status==0 and result.startswith('0x'),result
        if baseline is None: baseline=result
        assert baseline==result
        pair[name]=dict(ns=delta,peak_bytes=usage.ru_maxrss*(1 if sys.platform=='darwin' else 1024))
    print(i,baseline,pair,flush=True)
    samples.append(pair)
Path('benchmark.json').write_text(json.dumps(dict(host=platform.platform(),workload='camera_digest 600 ticks including process startup',digest=baseline,warmup=samples[0],pairs=samples[1:]),indent=2)+'\n')
