import subprocess,os,sys
from pathlib import Path as P
root=P(os.environ["RUST_TREE"])/'game'
out=P(os.environ['CARGO_TARGET_DIR'])/'port-sounding'
errors=[]
for path in ['web/sounding','native/sound']:
    for test in sorted((root/path/'tests').glob('*.rs')):
        print(path+'/'+test.name,flush=True)
        rc=subprocess.run([out/('check_'+test.stem),'--test-threads=1'],cwd=root/path).returncode
        if rc:errors.append(test.name)
if errors:sys.exit(str(errors))
