"""Run the selected ignored solver laws and all four reduced sweep inputs."""
import json,os,sys
from pathlib import Path
from extended import compare
s=Path(os.environ['S'])
def run():
    stock=dict(os.environ,SWEEP_CASES="0,1,2,3")
    live=dict(stock,CARGO_TARGET_DIR=str(s/'integrated-target'))
    live['RUSTFLAGS']=live['RUSTDOCFLAGS']='-Ldependency='+str(s)+' --extern pc_bridge='+str(s/'libpc_bridge.rlib')
    evidence=json.loads(Path("evidence.json").read_text())
    report={'source_sha256':evidence['source_sha256'],'SWEEP_CASES':stock['SWEEP_CASES']}
    status=0
    for dim in ('2d','3d'):
        cmd=['cargo','test','--offline','--locked','--no-fail-fast','-p','exact-game-physics-'+dim,
             '--lib','--','--ignored','--test-threads=1','work_laws::laws::','support_tests::loads::',
             'support_tests::energy::','support_tests::thin::','support_tests::plate_drops::',
             'resting_stacks::transitions::','sweep_families::generated::drawn_reductions']
        row=report[dim]=compare(cmd,stock,live,dim+'-supplement')
        print(dim,'supplement',row['stock']['totals'],row['overlay']['totals'],'matched',row['matched'],flush=True)
        status|=row['stock']['exit'] or row['overlay']['exit'] or int(not row['matched'] or not row['stock']['tests'])
        Path('oracle/supplement.json').write_text(json.dumps(report,indent=2)+'\n')
    return status
if __name__=='__main__':sys.exit(run())
