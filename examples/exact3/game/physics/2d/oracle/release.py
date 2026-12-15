"""Run the original allocation and timing fixtures with the release profile."""
import os,subprocess,sys
from pathlib import Path
from results import counts

def extra(game,latest,out,profile=False,arms=('reference','adapter')):
    for arm in arms:
        folder=out/arm
        folder.mkdir(parents=True,exist_ok=True)
        env=dict(os.environ)
        workspace=game
        if arm=='adapter':
            workspace=latest/'integrated/game'
            env['CARGO_TARGET_DIR']=str(latest/'integrated-target')
            env['RUSTFLAGS']=env['RUSTDOCFLAGS']=f'-Ldependency={latest} --extern p2_bridge={latest}/libp2_bridge.rlib'
        name='profile' if profile else 'release'
        tests=['--test','benchmark']
        if profile:
            env['CARGO_TARGET_DIR']=str(folder/'profile-target')
            env['RUSTFLAGS']=(env.get('RUSTFLAGS','')+' --cfg physics_profile').strip()
        else:
            tests.extend(['--test','retained_allocation'])
        path=folder/(name+'.log')
        with path.open('w') as f,(folder/(name+'-build.err')).open('w') as err:
            result=subprocess.run(['cargo','test','--offline','--locked','--release','--no-fail-fast',
                '-p','exact-game-physics-2d',*tests,
                '--','--include-ignored','--test-threads=1'],env=env,cwd=workspace,stdout=f,stderr=err)
        print(arm,result.returncode,counts(path.read_text()),flush=True)
        if not counts(path.read_text())['binaries']:
            print((folder/(name+'-build.err')).read_text()[-1400:],flush=True)
if __name__=='__main__':extra(*map(Path,sys.argv[1:4]),profile='--profile' in sys.argv[4:])
