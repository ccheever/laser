import os,subprocess,shutil,sys
from pathlib import Path
work=Path(os.environ['TMPDIR'])
dest=work/'sweep'
dest.mkdir(exist_ok=True)
env=dict(os.environ,WEB_OUTPUT_PARENT=str(Path('..').resolve()))
# Isolate mutation products from the library under test.
env['MUT_TARGET']=str(dest)
run='export CARGO_TARGET_DIR="$MUT_TARGET"; ./check.sh replay'
if env.get('LANE_ROOT'):
    run='. "$LANE_ROOT/lane-env.sh"; '+run
for name in sys.argv[1:] or ['agent_manifest','config','delivery','document','folded','local_delivery','measure','paths','publish']:
    cmd=['kmutate',name+'.lsrk','--root','.','--max','3','--run',run,'--out',str(dest/(name+'.tsv'))]
    p=subprocess.run(cmd,env=env)
    print(name,p.returncode,flush=True)
