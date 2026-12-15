"""One untimed setup, one warmup, then seven alternating pairs."""
import json, os, platform, shutil, subprocess, sys
from pathlib import Path

w=Path(sys.argv[1])
exe=Path(os.environ['CARGO_TARGET_DIR'])/'release/examples/camera_digest'
for name,root in [('rust',Path(os.environ['RUST_TREE'])),('adapter',w/'overlay')]:
    subprocess.run(['cargo','build','--offline','--locked','--release','-p','exact-game-camera','--example','camera_digest'],cwd=root/'game',check=True)
    shutil.copy(exe,w/name)
subprocess.run(['clang','-O2','oracle/measure.c','-o',w/'measure'],check=True)
baseline=subprocess.check_output([w/'camera_digest'],text=True).strip()
samples=[]
for i in range(8):
    pair={}
    for name in (['rust','adapter'] if i%2==0 else ['adapter','rust']):
        result,ns,rss=subprocess.check_output([w/'measure',w/name],text=True).split()
        assert result==baseline and result.startswith('0x'),result
        pair[name]=dict(ns=int(ns),peak_bytes=int(rss)*(1 if sys.platform=='darwin' else 1024))
    print(i,baseline,pair,flush=True)
    samples.append(pair)
data=dict(host=platform.platform(),compiler=os.environ['LASER_PIN'],rust=os.environ['EXACT3_PIN'],
          rustc=subprocess.check_output(['rustc','--version'],text=True).strip(),
          workload='camera_digest 600 ticks including process startup',digest=baseline,
          warmup=samples[0],pairs=samples[1:])
Path('benchmark.json').write_text(json.dumps(data,indent=2)+'\n')
