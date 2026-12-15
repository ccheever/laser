"""Run the kept scenes including the known failures tracked by the Rust suite."""
import json,os,sys
from pathlib import Path
from extended import compare
s=Path(os.environ['S'])
env=dict(os.environ,CARGO_TARGET_DIR=str(s/'integrated-target'))
env['RUSTFLAGS']=env['RUSTDOCFLAGS']='-Ldependency='+str(s)+' --extern pc_bridge='+str(s/'libpc_bridge.rlib')
report={'source_sha256':json.load(open('evidence.json'))['source_sha256']}
status=0
for dim in ('2d','3d'):
    cmd=['cargo','test','--offline','--locked','--no-fail-fast','-p','exact-game-physics-'+dim,
         '--test','drawn','--','--include-ignored','--test-threads=1','drawn::kept::']
    row=report[dim]=compare(cmd,os.environ,env,dim+'-kept')
    print(dim,'kept',row['stock']['totals'],row['overlay']['totals'],'matched',row['matched'],flush=True)
    status|=row['stock']['exit'] or row['overlay']['exit'] or int(not row['matched'] or len(row['stock']['tests'])!=26)
Path('oracle/drawn.json').write_text(json.dumps(report,indent=2)+'\n')
sys.exit(status)
