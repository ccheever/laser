from pathlib import Path
import os,subprocess,shutil
lane=Path(os.environ['LANE_ROOT'])
d=Path.cwd()
root=d/'stock'
if not root.exists():shutil.copytree(lane/'rust',root,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
env=dict(os.environ,CARGO_TARGET_DIR=str(d/'adapter-target'),CARGO_NET_OFFLINE='true',CARGO_PROFILE_TEST_DEBUG='0',EXACT_SESSION_TEST_PREBUILT='1')
for args in [['build','--profile','test','-p','exact-cli','--bins'],['test','-p','exact-session-verify','--test','cli','--','seeded_lost_clear','seeded_notes_save']]:
    cmd=['cargo','--locked','--offline',*args]
    print(' '.join(cmd),flush=True)
    subprocess.run(cmd,cwd=root,env=env,check=True)
