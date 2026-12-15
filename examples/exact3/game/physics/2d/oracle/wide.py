"""Run the recorded ranges so Rust itself checks the drawn adjudication counts."""
import os,re,subprocess,sys
from pathlib import Path
from results import counts

def wide(game,latest,out,arm):
    record=(game/'physics/awaited.toml').read_text().split('[drawn]\n')[1]
    within,outside=[re.search(r'(?m)^'+key+r' = "(\d+\.\.\d+)"',record)[1] for key in ['within','outside']]
    folder=out/arm
    folder.mkdir(parents=True,exist_ok=True)
    env=dict(os.environ,DRAWN_SEEDS=within,DRAWN_OUTSIDE=outside,DRAWN_THREADS='1',TMPDIR=str(folder))
    workspace=game
    if arm=='adapter':
        workspace=latest/'integrated/game'
        env['CARGO_TARGET_DIR']=str(latest/'integrated-target')
        env['RUSTFLAGS']=env['RUSTDOCFLAGS']=f'-Ldependency={latest} --extern p2_bridge={latest}/libp2_bridge.rlib'
    path=folder/'drawn-wide.log'
    with path.open('w') as f,(folder/'drawn-build.err').open('w') as err:
        result=subprocess.run(['cargo','test','--offline','--locked','--release','-p','exact-game-physics-2d',
            '--test','drawn','--','--ignored','--exact','drawn::wide','--show-output','--test-threads=1'],
            env=env,cwd=workspace,stdout=f,stderr=err)
    print(arm,within,outside,result.returncode,counts(path.read_text()),flush=True)

if __name__=='__main__':wide(*map(Path,sys.argv[1:4]),sys.argv[4])
