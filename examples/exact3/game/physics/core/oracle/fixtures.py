"""Compare prescribed sweeps, scene recording, and retained allocation."""
import json,os,sys
from pathlib import Path
from extended import compare
s=Path(os.environ['S'])
def run():
    stock=dict(os.environ,SWEEP_CASES=','.join(map(str,range(12))))
    live=dict(stock,CARGO_TARGET_DIR=str(s/'integrated-target'))
    live['RUSTFLAGS']=live['RUSTDOCFLAGS']='-Ldependency='+str(s)+' --extern pc_bridge='+str(s/'libpc_bridge.rlib')
    evidence=json.loads(Path("evidence.json").read_text())
    report={'source_sha256':evidence['source_sha256'],'SWEEP_CASES':stock['SWEEP_CASES']}
    status=0
    for dim in ('2d','3d'):
        report[dim]={}
        for label,args in [
            ('prescribed',['--lib','--','--ignored','--test-threads=1','spinning_carries','thin_prescribed_solids']),
            ('scene',['--test','durable_save','--','--ignored','record_scene']),
            ('retained',['--release','--test','retained_allocation','--','--test-threads=1']),
            ('profile',['--test','benchmark','--','--ignored','benchmark_seeded_skipped_solver'])]:
            cmd=['cargo','test','--offline','--locked','--no-fail-fast','-p','exact-game-physics-'+dim]+args
            if label=='profile':
                a=dict(stock,RUSTFLAGS="--cfg physics_profile")
                b=dict(live,RUSTFLAGS=live["RUSTFLAGS"]+" --cfg physics_profile")
            else:a,b=stock,live
            row=report[dim][label]=compare(cmd,a,b,dim+'-'+label)
            if label=='profile':row["extra_rustflags"]="--cfg physics_profile"
            print(dim,label,row['stock']['totals'],row['overlay']['totals'],'matched',row['matched'],flush=True)
            status|=row['stock']['exit'] or row['overlay']['exit'] or int(not row['matched'] or not row['stock']['tests'])
            Path('oracle/fixtures.json').write_text(json.dumps(report,indent=2)+'\n')
    return status
if __name__=='__main__':sys.exit(run())
