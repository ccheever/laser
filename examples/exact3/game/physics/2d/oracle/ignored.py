"""Run the ignored physics unit cases and scene suites from the Cargo test build."""
import os,subprocess,sys
from pathlib import Path

def extra(target,game,out):
    root=target/'debug/build/exact-game-physics-2d'
    out.mkdir(parents=True,exist_ok=True)
    for name in ['durable_save','save_layout','source_ground','sweep','swept_rest','exact_game_physics_2d']:
        binary,=[p for p in root.glob('*/out/'+name+'-*') if p.is_file() and os.access(p,os.X_OK)]
        with (out/(name+'.log')).open('w') as f:
            r=subprocess.run([binary,'--ignored','--test-threads=1'],cwd=game/'physics/2d',stdout=f,stderr=subprocess.STDOUT)
        print(name,r.returncode,flush=True)

def drawn(target,game,out):
    root=target/'debug/build/exact-game-physics-2d'
    binary,=[p for p in root.glob('*/out/drawn-*') if p.is_file() and os.access(p,os.X_OK)]
    out.mkdir(parents=True,exist_ok=True)
    with (out/'drawn.log').open('w') as f:
        r=subprocess.run([binary,'--ignored','--test-threads=1','drawn::kept::','drawn::one'],
            cwd=game/'physics/2d',env=dict(os.environ,DRAWN_SEED='0'),stdout=f,stderr=subprocess.STDOUT)
    print('drawn',r.returncode,flush=True)

if __name__=='__main__':
    args=list(map(Path,sys.argv[1:]))
    extra(*args)
    drawn(*args)
