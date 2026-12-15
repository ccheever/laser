"""Collect the unmodified Rust results separately from the K builds."""
import os,subprocess
from pathlib import Path
from ignored import extra,drawn
from sweeps import replay
from release import extra as release_tests
from wide import wide
from results import counts

def reference(s,game):
    target=s/'stock-target'
    stock=s/'stock.log'
    with stock.open('w') as f:
        subprocess.run(['cargo','test','--offline','--locked','--no-fail-fast','-p','exact-game-physics-2d',
            '-p','exact-game-wharf','--','--test-threads=2'],cwd=game,stdout=f,stderr=subprocess.STDOUT,
            env=dict(os.environ,CARGO_TARGET_DIR=str(target)))
    results=counts(stock.read_text())
    print('Stock',results,flush=True)
    if not results['binaries']:raise SystemExit('Stock failed to build')
    extra(target,game,s/'extras/reference')
    drawn(target,game,s/'extras/reference')
    replay(target,game,s/'selected/reference')
    for profile in [False,True]:
        release_tests(game,s/'latest',s/'extra-release',profile,arms=['reference'])
    wide(game,s/'latest',s/'extra-release','reference')

if __name__=='__main__':reference(Path(os.environ['S']),Path(os.environ['RUST_TREE'])/'game')
